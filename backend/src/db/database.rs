use diesel::{
    RunQueryDsl,
    pg::PgConnection,
    r2d2::{ConnectionManager, Pool, PooledConnection},
};
use diesel_migrations::{
    EmbeddedMigrations, HarnessWithOutput, MigrationHarness, embed_migrations,
};
use tracing::info;

use crate::db::models::{
    alert::NewAlert, alert_entity::NewAlertEntity, entity::NewEntity, incident::NewIncident,
};

type DbPool = Pool<ConnectionManager<PgConnection>>;
type DbConnection = PooledConnection<ConnectionManager<PgConnection>>;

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

        HarnessWithOutput::new(&mut conn, std::io::stdout())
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

    info!("Created incident with ID #{}", incident_id);

    Ok(incident_id)
}

pub fn create_alert(conn: &mut DbConnection, new_alert: NewAlert) -> Result<i32, anyhow::Error> {
    use crate::db::schema::alerts;

    let alert_id: i32 = diesel::insert_into(alerts::table)
        .values(new_alert)
        .returning(alerts::id)
        .get_result(conn)?;

    info!("Created alert with ID #{}", alert_id);

    Ok(alert_id)
}

pub fn create_entity(conn: &mut DbConnection, new_entity: NewEntity) -> Result<i32, anyhow::Error> {
    use crate::db::schema::entities;

    let entity_id: i32 = diesel::insert_into(entities::table)
        .values(new_entity)
        .returning(entities::id)
        .get_result(conn)?;

    info!("Created entity with ID #{}", entity_id);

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

    info!("Created alert_entity with ID #{:?}", alert_entity_ids);

    Ok(alert_entity_ids)
}
