mod config {
    pub mod env;
    pub mod vigilante;
}
mod db {
    pub mod database;
    pub mod models {
        pub mod alert;
        pub mod alert_entity;
        pub mod common;
        pub mod entity;
        pub mod incident;
    }
    pub mod schema;
}
mod models {
    pub mod dto;
    pub mod grafana;
}
mod handlers;
mod logging;
mod scheduler;
mod utils {
    pub mod value_table;
}

use std::path::Path;

use axum::{
    Router,
    body::{Body, to_bytes},
    http::Response,
    routing::get,
};
use bytes::Bytes;
use grafana_plugin_sdk::{backend, prelude::*};
use tower::Service;
use tracing::info;

use crate::{
    config::env::Env,
    db::database::Database,
    handlers::{get_incident, get_incidents_summary, get_rules},
    logging::init_logging,
    scheduler::Scheduler,
};

#[derive(Clone, GrafanaPlugin)]
#[grafana_plugin(plugin_type = "app")]
struct Plugin {
    router: Router,
}

#[derive(Clone)]
struct AppState {
    database: Database,
    scheduler: Scheduler,
}

#[derive(Debug)]
struct ResourceError(anyhow::Error);

impl std::fmt::Display for ResourceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for ResourceError {}

impl From<anyhow::Error> for ResourceError {
    fn from(error: anyhow::Error) -> Self {
        Self(error)
    }
}

impl backend::ErrIntoHttpResponse for ResourceError {
    fn into_http_response(self) -> Result<Response<Bytes>, Box<dyn std::error::Error>> {
        Ok(Response::builder()
            .status(http::StatusCode::INTERNAL_SERVER_ERROR)
            .header(http::header::CONTENT_TYPE, "text/plain")
            .body(Bytes::from(self.to_string()))?)
    }
}

#[backend::async_trait]
impl backend::ResourceService for Plugin {
    type Error = ResourceError;
    type InitialResponse = Response<Bytes>;
    type Stream = backend::BoxResourceStream<Self::Error>;

    async fn call_resource(
        &self,
        r: backend::CallResourceRequest<Self>,
    ) -> Result<(Self::InitialResponse, Self::Stream), Self::Error> {
        let mut router = self.router.clone();

        let request = r.request.map(Body::from);
        let response = router.call(request).await.map_err(anyhow::Error::from)?;

        let (parts, body) = response.into_parts();

        let body = to_bytes(body, usize::MAX)
            .await
            .map_err(anyhow::Error::from)?;

        Ok((
            Response::from_parts(parts, body),
            Box::pin(futures::stream::empty()) as Self::Stream,
        ))
    }
}

#[grafana_plugin_sdk::main(
    services(resource),
    init_subscriber = false,
    shutdown_handler = "0.0.0.0:10002"
)]
async fn plugin() -> Plugin {
    dotenvy::dotenv().ok();
    let env = envy::from_env::<Env>()?;

    init_logging();

    info!("Connecting to database and running migrations...");
    let database = Database::new(&env.database_url).expect("failed to create database");
    database.run_migrations()?;

    let mut scheduler = Scheduler::new(database.clone()).await?;

    info!("Reading Vigilante config...");
    let vigilante_config_folder = Path::new(&env.vigilante_config_folder);
    scheduler.process_rules(vigilante_config_folder).await?;

    let app_state = AppState {
        database,
        scheduler,
    };

    let router: Router<()> = Router::new()
        .route("/incidents", get(get_incidents_summary))
        .route("/incidents/{id}", get(get_incident))
        .route("/rules", get(get_rules))
        .with_state(app_state);

    Plugin { router }
}
