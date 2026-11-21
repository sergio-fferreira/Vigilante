mod config {
    pub mod parse_config;
    pub mod vigilante;
}
mod db {
    pub mod database;
    pub mod models {
        pub mod alert;
        pub mod alert_entity;
        pub mod comment;
        pub mod common;
        pub mod entity;
        pub mod incident;
        pub mod note;
        pub mod user;
    }
    pub mod schema;
}
mod server {
    pub mod dto;
    pub mod handlers;
}
mod grafana {
    pub mod client;
    pub mod models;
}
mod logging;
mod scheduler;
mod utils {
    pub mod owner_filter;
    pub mod value_table;
}

use std::{path::Path, sync::Arc};

use axum::{
    Router,
    body::{Body, to_bytes},
    http::Response,
    routing::{get, patch, post},
};
use bytes::Bytes;
use grafana_plugin_sdk::{backend, prelude::*};
use tower::Service;
use tracing::info;

use crate::{
    config::parse_config::parse_configuration,
    db::database::Database,
    grafana::client::GrafanaClient,
    logging::init_logging,
    scheduler::Scheduler,
    server::handlers::{
        add_comment_to_incident, get_incident, get_incidents_summary, get_possible_users,
        get_rules, set_incident_owner, set_incident_status, update_note_of_incident,
    },
};

#[derive(Clone, GrafanaPlugin)]
#[grafana_plugin(plugin_type = "app")]
struct Plugin {
    router: Router,
}

#[derive(Clone)]
struct AppState {
    database: Database,
    grafana_client: GrafanaClient,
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

        let plugin_context = r.plugin_context;
        let mut request = r.request.map(Body::from);
        request.extensions_mut().insert(plugin_context);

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

    init_logging();

    info!("Reading config...");
    let vigilante_config_folder_env = std::env::var("VIGILANTE_CONFIG_FOLDER")?;
    let vigilante_config_folder = Path::new(&vigilante_config_folder_env);
    let file_configuration = Arc::new(parse_configuration(vigilante_config_folder)?);

    info!("Connecting to database and running migrations...");
    let database = Database::new(&file_configuration.vigilante.database_url)?;
    database.run_migrations()?;

    let grafana_client = GrafanaClient::new(&file_configuration.vigilante.grafana_auth)?;

    let mut scheduler = Scheduler::new(database.clone(), grafana_client.clone()).await?;
    scheduler.setup_jobs(file_configuration).await?;

    let app_state = AppState {
        database,
        grafana_client,
        scheduler,
    };

    let router: Router<()> = Router::new()
        .route("/incidents", get(get_incidents_summary))
        .route("/incidents/{id}", get(get_incident))
        .route("/incidents/{id}/owner", patch(set_incident_owner))
        .route("/incidents/{id}/status", patch(set_incident_status))
        .route("/incidents/{id}/comment", post(add_comment_to_incident))
        .route("/incidents/{id}/notes", patch(update_note_of_incident))
        .route("/rules", get(get_rules))
        .route("/users", get(get_possible_users))
        .with_state(app_state);

    Plugin { router }
}
