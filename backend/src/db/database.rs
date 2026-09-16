use diesel::{
    pg::PgConnection,
    r2d2::{ConnectionManager, Pool, PooledConnection},
};
use diesel_migrations::{
    EmbeddedMigrations, HarnessWithOutput, MigrationHarness, embed_migrations,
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

    fn get_connection(&self) -> Result<DbConnection, anyhow::Error> {
        Ok(self.pool.get()?)
    }

    pub fn run_migrations(&self) -> Result<(), anyhow::Error> {
        let mut connection = self.get_connection()?;

        HarnessWithOutput::new(&mut connection, std::io::stdout())
            .run_pending_migrations(MIGRATIONS)
            .map_err(anyhow::Error::from_boxed)?;

        Ok(())
    }
}
