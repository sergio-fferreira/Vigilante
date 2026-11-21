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
use crate::db::models::comment::{CommentDTO, NewComment};
use crate::db::models::common::Status;
use crate::db::models::entity::Entity;
use crate::db::models::incident::{IncidentDTO, IncidentSummaryDTO};
use crate::db::models::note::NewNote;
use crate::db::models::user::NewUser;
use crate::db::models::{
    alert::NewAlert, alert_entity::NewAlertEntity, entity::NewEntity, incident::NewIncident,
};
use crate::logging::TracingWriter;
use crate::server::dto::IncidentFilters;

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

pub fn get_or_create_user(
    conn: &mut DbConnection,
    new_user: NewUser,
) -> Result<i32, anyhow::Error> {
    use crate::db::schema::users;

    let maybe_id: Option<i32> = diesel::insert_into(users::table)
        .values(&new_user)
        .on_conflict(users::login)
        .do_nothing()
        .returning(users::id)
        .get_result(conn)
        .optional()?;

    let user_id = match maybe_id {
        Some(id) => {
            info!("Created user with ID #{id}");
            id
        }
        None => {
            let id: i32 = users::table
                .filter(users::login.eq(&new_user.login))
                .select(users::id)
                .first(conn)?;

            info!("Retrieved existing user with ID #{id}");
            id
        }
    };

    Ok(user_id)
}

pub fn create_incident_with_comment(
    conn: &mut DbConnection,
    new_incident: NewIncident,
) -> Result<i32, anyhow::Error> {
    use crate::db::schema::incidents;

    let incident_id: i32 = diesel::insert_into(incidents::table)
        .values(new_incident)
        .returning(incidents::id)
        .get_result(conn)?;

    info!("Created incident with ID #{incident_id}");

    create_comment(
        conn,
        NewComment {
            body: &format!("Incident with ID #{incident_id} created"),
            incident_id,
            user_id: None,
        },
    )?;

    Ok(incident_id)
}

pub fn create_alert_with_comment(
    conn: &mut DbConnection,
    new_alert: NewAlert,
) -> Result<i32, anyhow::Error> {
    use crate::db::schema::alerts;

    let alert_id: i32 = diesel::insert_into(alerts::table)
        .values(&new_alert)
        .returning(alerts::id)
        .get_result(conn)?;

    info!("Created alert with ID #{alert_id}");

    create_comment(
        conn,
        NewComment {
            body: &format!(
                "Alert with ID #{} created and associated to incident with ID #{}",
                alert_id, new_alert.incident_id
            ),
            incident_id: new_alert.incident_id,
            user_id: None,
        },
    )?;

    Ok(alert_id)
}

pub fn create_comment(
    conn: &mut DbConnection,
    new_comment: NewComment,
) -> Result<i32, anyhow::Error> {
    use crate::db::schema::comments;

    let comment_id = diesel::insert_into(comments::table)
        .values(new_comment)
        .returning(comments::id)
        .get_result::<i32>(conn)?;

    info!("Created comment with ID #{comment_id}");

    Ok(comment_id)
}

pub fn get_or_create_entity(
    conn: &mut DbConnection,
    new_entity: NewEntity,
) -> Result<i32, anyhow::Error> {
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
    filters: IncidentFilters,
) -> Result<Vec<IncidentSummaryDTO>, anyhow::Error> {
    use crate::db::schema::{alerts, alerts_entities, incidents, users};

    let mut query = incidents::table
        .left_join(users::table)
        .left_join(alerts::table.left_join(alerts_entities::table))
        .group_by((incidents::id, users::login))
        .order_by(incidents::id.asc())
        .select((
            incidents::id,
            incidents::created,
            incidents::updated,
            incidents::title,
            incidents::severity,
            incidents::status,
            users::login.nullable(),
            count(alerts::id.nullable()).aggregate_distinct(),
            count(alerts_entities::entity_id.nullable()).aggregate_distinct(),
        ))
        .into_boxed();

    if let Some(titles) = filters.title {
        //TODO filter for multiple titles
        let first = titles.iter().next().cloned().unwrap();
        query = query.filter(incidents::title.ilike(format!("%{}%", first)));
    }

    if let Some(severities) = filters.severity {
        query = query.filter(incidents::severity.eq_any(severities));
    }

    if let Some(statuses) = filters.status {
        query = query.filter(incidents::status.eq_any(statuses));
    }

    if let Some(owners) = filters.owner {
        let mut values = Vec::new();
        let mut include_unassigned = false;

        for owner in owners {
            match owner.into_value() {
                Some(value) => values.push(value),
                None => include_unassigned = true,
            }
        }

        match (values.is_empty(), include_unassigned) {
            (false, true) => {
                query = query.filter(users::login.eq_any(values).or(users::login.is_null()));
            }
            (false, false) => {
                query = query.filter(users::login.eq_any(values));
            }
            (true, true) => {
                query = query.filter(users::login.is_null());
            }
            (true, false) => {
                query = query.filter(diesel::dsl::sql::<diesel::sql_types::Bool>("FALSE"));
            }
        }
    }

    let incidents_summary = query.get_results(conn)?;

    Ok(incidents_summary)
}

pub fn get_incident_by_id(
    conn: &mut PgConnection,
    incident_id: i32,
) -> Result<IncidentDTO, anyhow::Error> {
    use crate::db::schema::{incidents, users};

    let incident = incidents::table
        .filter(incidents::id.eq(incident_id))
        .left_join(users::table)
        .order_by(incidents::id.asc())
        .select((
            incidents::id,
            incidents::created,
            incidents::updated,
            incidents::title,
            incidents::severity,
            incidents::status,
            users::login.nullable(),
        ))
        .first(conn)?;

    Ok(incident)
}

pub fn get_alerts_of_incident(
    conn: &mut PgConnection,
    incident_id: i32,
) -> Result<Vec<Alert>, anyhow::Error> {
    use crate::db::schema::{alerts, incidents};

    let alerts = alerts::table
        .left_join(incidents::table)
        .filter(incidents::id.eq(incident_id))
        .order_by(alerts::timestamp.asc())
        .select(Alert::as_select())
        .get_results(conn)?;

    Ok(alerts)
}

pub fn get_entities_of_incident(
    conn: &mut PgConnection,
    incident_id: i32,
) -> Result<Vec<Entity>, anyhow::Error> {
    use crate::db::schema::{alerts, alerts_entities, entities};

    let entities = entities::table
        .filter(alerts::incident_id.eq(incident_id))
        .inner_join(alerts_entities::table.inner_join(alerts::table))
        .distinct()
        .select(Entity::as_select())
        .get_results(conn)?;

    Ok(entities)
}

pub fn get_comment_by_id(
    conn: &mut PgConnection,
    comment_id: i32,
) -> Result<CommentDTO, anyhow::Error> {
    use crate::db::schema::{comments, users};

    let comment = comments::table
        .filter(comments::id.eq(comment_id))
        .left_join(users::table)
        .order_by(comments::created.asc())
        .select((comments::created, comments::body, users::login.nullable()))
        .get_result(conn)?;

    Ok(comment)
}

pub fn get_comments_of_incident(
    conn: &mut PgConnection,
    incident_id: i32,
) -> Result<Vec<CommentDTO>, anyhow::Error> {
    use crate::db::schema::{comments, users};

    let comments = comments::table
        .filter(comments::incident_id.eq(incident_id))
        .left_join(users::table)
        .order_by(comments::created.asc())
        .select((comments::created, comments::body, users::login.nullable()))
        .get_results(conn)?;

    Ok(comments)
}

pub fn get_notes_of_incident(
    conn: &mut PgConnection,
    incident_id: i32,
    user_id: i32,
) -> Result<Option<String>, anyhow::Error> {
    use crate::db::schema::notes;

    let notes = notes::table
        .filter(notes::incident_id.eq(incident_id))
        .filter(notes::user_id.eq(user_id))
        .select(notes::body)
        .get_result(conn)
        .optional()?;

    Ok(notes)
}

pub fn create_or_update_note(
    conn: &mut DbConnection,
    new_note: NewNote,
) -> Result<i32, anyhow::Error> {
    use crate::db::schema::notes;

    let maybe_id: Option<i32> = diesel::insert_into(notes::table)
        .values(&new_note)
        .on_conflict(on_constraint("notes_incidentid_userid_unique"))
        .do_nothing()
        .returning(notes::id)
        .get_result(conn)
        .optional()?;

    let note_id = match maybe_id {
        Some(id) => {
            info!("Created note with ID #{id}");
            id
        }
        None => {
            let id = diesel::update(
                notes::table
                    .filter(notes::incident_id.eq(new_note.incident_id))
                    .filter(notes::user_id.eq(new_note.user_id)),
            )
            .set(notes::body.eq(new_note.body))
            .returning(notes::id)
            .get_result(conn)?;

            info!("Retrieved existing note with ID #{id}");
            id
        }
    };

    Ok(note_id)
}

pub fn update_incident_owner(
    conn: &mut PgConnection,
    incident_id: i32,
    new_owner_id: Option<i32>,
) -> Result<(), anyhow::Error> {
    use crate::db::schema::incidents;

    diesel::update(incidents::table.find(incident_id))
        .set(incidents::owner_id.eq(new_owner_id))
        .execute(conn)?;

    Ok(())
}

pub fn update_incident_status(
    conn: &mut PgConnection,
    incident_id: i32,
    new_status: Status,
) -> Result<(), anyhow::Error> {
    use crate::db::schema::incidents;

    diesel::update(incidents::table.find(incident_id))
        .set(incidents::status.eq(new_status))
        .execute(conn)?;

    Ok(())
}
