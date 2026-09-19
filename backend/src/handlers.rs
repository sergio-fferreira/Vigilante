use anyhow::Context;
use axum::{
    Json,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use tracing::info;

use crate::{AppState, models::GrafanaNotification};

pub async fn receive_alert(
    State(state): State<AppState>,
    Json(body): Json<GrafanaNotification>,
) -> Result<StatusCode, AppError> {
    for alert in body.alerts {
        let title = alert
            .labels
            .get("alertname")
            .context("Alert name not present")?;
        let vigilante_config = alert.annotations.vigilante_config;

        info!("Received alert \"{}\"", title);
        info!("Received configuration \"{:?}\"", vigilante_config);
    }

    Ok(StatusCode::OK)
}

// Error handling

pub struct AppError(pub anyhow::Error);

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        (StatusCode::INTERNAL_SERVER_ERROR, format!("{}", self.0)).into_response()
    }
}

impl<E> From<E> for AppError
where
    E: Into<anyhow::Error>,
{
    fn from(err: E) -> Self {
        Self(err.into())
    }
}
