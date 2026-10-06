use std::collections::HashSet;
use std::io::LineWriter;

use anyhow::Ok;
use diesel::dsl::{count, sql};
use diesel::prelude::*;
use diesel::sql_types::{Array, Bool, Integer};
use diesel::{
    OptionalExtension, RunQueryDsl,
    pg::PgConnection,
    r2d2::{ConnectionManager, Pool, PooledConnection},
    upsert::on_constraint,
};
use diesel_migrations::{
    EmbeddedMigrations, HarnessWithOutput, MigrationHarness, embed_migrations,
};
use tracing::info;

use crate::db::models::alert::Alert;
use crate::db::models::entity::Entity;
use crate::db::models::incident::{Incident, IncidentSummary};
use crate::db::models::{
    alert::NewAlert, alert_entity::NewAlertEntity, entity::NewEntity, incident::NewIncident,
};
use crate::logging::TracingWriter;

pub type DbPool = Pool<ConnectionManager<PgConnection>>;
pub type DbConnection = PooledConnection<ConnectionManager<PgConnection>>;

pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!();

#[derive(Clone)]
pub struct Database {
    pool: DbPool,
}

impl Database {
    pub fn new(database_url: &str) -> Result<Self, anyhow::Error> {
        let manager = ConnectionManager::<PgConnection>::new(database_url);

        let pool = Pool::builder().max_size(10).build(manager)?;

        Ok(Self { pool })
    }

    pub fn get_connection(&self) -> Result<DbConnection, anyhow::Error> {
        Ok(self.pool.get()?)
    }

    pub fn run_migrations(&self) -> Result<(), anyhow::Error> {
        let mut conn = self.get_connection()?;

        HarnessWithOutput::new(&mut conn, LineWriter::new(TracingWriter))
            .run_pending_migrations(MIGRATIONS)
            .map_err(anyhow::Error::from_boxed)?;

        Ok(())
    }
}

pub fn create_incident(
    conn: &mut DbConnection,
    new_incident: NewIncident,
) -> Result<i32, anyhow::Error> {
    use crate::db::schema::incidents;

    let incident_id: i32 = diesel::insert_into(incidents::table)
        .values(new_incident)
        .returning(incidents::id)
        .get_result(conn)?;

    info!("Created incident with ID #{incident_id}");

    Ok(incident_id)
}

pub fn create_alert(conn: &mut DbConnection, new_alert: NewAlert) -> Result<i32, anyhow::Error> {
    use crate::db::schema::alerts;

    let alert_id: i32 = diesel::insert_into(alerts::table)
        .values(new_alert)
        .returning(alerts::id)
        .get_result(conn)?;

    info!("Created alert with ID #{alert_id}");

    Ok(alert_id)
}

pub fn create_entity(conn: &mut DbConnection, new_entity: NewEntity) -> Result<i32, anyhow::Error> {
    use crate::db::schema::entities;

    let maybe_id = diesel::insert_into(entities::table)
        .values(&new_entity)
        .on_conflict(on_constraint("entities_name_type_unique"))
        .do_nothing()
        .returning(entities::id)
        .get_result(conn)
        .optional()?;

    let entity_id = match maybe_id {
        Some(id) => {
            info!("Created entity with ID #{id}");
            id
        }
        None => {
            let id = entities::table
                .filter(entities::name.eq(&new_entity.name))
                .filter(entities::type_.eq(&new_entity.type_))
                .select(entities::id)
                .first(conn)?;

            info!("Retrieved existing entity with ID #{id}");
            id
        }
    };

    Ok(entity_id)
}

pub fn create_alert_entity(
    conn: &mut DbConnection,
    new_alert_entity: NewAlertEntity,
) -> Result<(i32, i32), anyhow::Error> {
    use crate::db::schema::alerts_entities;

    let alert_entity_ids: (i32, i32) = diesel::insert_into(alerts_entities::table)
        .values(new_alert_entity)
        .returning((alerts_entities::alert_id, alerts_entities::entity_id))
        .get_result(conn)?;

    info!("Created alert_entity with ID #{alert_entity_ids:?}");

    Ok(alert_entity_ids)
}

pub fn get_compatible_incidents_for_entities(
    conn: &mut PgConnection,
    target_entities: &HashSet<i32>,
) -> Result<Option<i32>, anyhow::Error> {
    use crate::db::schema::{alerts, alerts_entities, incidents};

    let mut target_entities: Vec<_> = target_entities.iter().collect();
    target_entities.sort();

    let compatible_incident = incidents::table
        .select(incidents::id)
        .inner_join(alerts::table.on(alerts::incident_id.eq(incidents::id)))
        .inner_join(alerts_entities::table.on(alerts_entities::alert_id.eq(alerts::id)))
        .group_by(incidents::id)
        .having(
            sql::<Bool>(
                "ARRAY_AGG(DISTINCT alerts_entities.entity_id ORDER BY alerts_entities.entity_id) = ",
            )
            .bind::<Array<Integer>, _>(&target_entities),
        )
        .order(incidents::updated.desc())
        .first::<i32>(conn).optional()?;

    info!(
        "Entities {target_entities:?} are compatible with the incident ID #{compatible_incident:?}"
    );

    Ok(compatible_incident)
}

pub fn get_incidents_summary(
    conn: &mut PgConnection,
) -> Result<Vec<IncidentSummary>, anyhow::Error> {
    use crate::db::schema::{alerts, alerts_entities, incidents};

    let incidents_summary = incidents::table
        .left_join(alerts::table.left_join(alerts_entities::table))
        .group_by(incidents::id)
        .order_by(incidents::id.asc())
        .select((
            incidents::id,
            incidents::created,
            incidents::updated,
            incidents::title,
            incidents::severity,
            incidents::status,
            count(alerts::id.nullable()).aggregate_distinct(),
            count(alerts_entities::entity_id.nullable()).aggregate_distinct(),
        ))
        .get_results(conn)?;

    Ok(incidents_summary)
}

pub fn get_incident_by_id(
    conn: &mut PgConnection,
    incident_id: i32,
) -> Result<Incident, anyhow::Error> {
    use crate::db::schema::incidents;

    let incident = incidents::table.find(incident_id).first(conn)?;

    Ok(incident)
}

pub fn get_alerts_of_incident(
    conn: &mut PgConnection,
    incident: &Incident,
) -> Result<Vec<Alert>, anyhow::Error> {
    use crate::db::schema::alerts;

    let alerts = Alert::belonging_to(incident).get_results(conn)?;

    Ok(alerts)
}

pub fn get_entities_of_incident(
    conn: &mut PgConnection,
    incident: &Incident,
) -> Result<Vec<Entity>, anyhow::Error> {
    use crate::db::schema::{alerts, alerts_entities, entities, incidents};

    let entities = entities::table
        .inner_join(alerts_entities::table.inner_join(alerts::table))
        .filter(alerts::incident_id.eq(incident.id))
        .distinct()
        .select(Entity::as_select())
        .get_results(conn)?;

    Ok(entities)
}

// pub fn fetch_incident_by_id(
//     conn: &mut PgConnection,
//     incident_id: i32,
// ) -> QueryResult<Option<IncidentDetailResponse>> {
//     use crate::db::schema::{alerts, alerts_entities, entities, incidents};
//
//     // 1. Fetch incident base data
//     let incident = match incidents::table
//         .find(incident_id)
//         .select(Incident::as_select())
//         .first::<Incident>(conn)
//         .optional()?
//     {
//         Some(inc) => inc,
//         None => return Ok(None),
//     };
//
//     // 2. Fetch associated alerts
//     let incident_alerts = Alert::belonging_to(&incident)
//         .select(Alert::as_select())
//         .load::<Alert>(conn)?;
//
//     // 3. Fetch unique entities across all alerts for this incident
//     let alert_ids: Vec<i32> = incident_alerts.iter().map(|a| a.id).collect();
//
//     let incident_entities = if !alert_ids.is_empty() {
//         entities::table
//             .inner_join(alerts_entities::table)
//             .filter(alerts_entities::alert_id.eq_any(&alert_ids))
//             .select(Entity::as_select())
//             .distinct()
//             .load::<Entity>(conn)?
//     } else {
//         Vec::new()
//     };

//     Ok(Some(IncidentDetailResponse {
//         incident,
//         alerts: incident_alerts,
//         entities: incident_entities,
//     }))
// }
