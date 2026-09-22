use anyhow::Context;
use axum::{
    Json,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
};

use crate::{
    AppState,
    db::models::{alert::NewAlert, common::Severity, incident::NewIncident},
    models::GrafanaNotification,
};

pub async fn receive_alert(
    State(state): State<AppState>,
    Json(body): Json<GrafanaNotification>,
) -> Result<StatusCode, AppError> {
    let incident_title = body
        .common_labels
        .get("alertname")
        .context("Incident title not present")?;

    let new_incident = NewIncident {
        title: incident_title,
        severity: Severity::High,
    };

    let incident_id = state.database.create_incident(new_incident)?;

    for alert in body.alerts {
        let alert_title = alert
            .labels
            .get("alertname")
            .context("Alert name not present")?;

        let new_alert = NewAlert {
            incident_id,
            timestamp: alert.starts_at,
            title: alert_title,
            severity: Severity::High,
        };

        state.database.create_alert(new_alert)?;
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
