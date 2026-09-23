use std::str::FromStr;

use anyhow::Context;
use axum::{
    Json,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use diesel::Connection;
use tracing::warn;

use crate::{
    AppState,
    db::{
        database,
        models::{
            alert::NewAlert,
            alert_entity::NewAlertEntity,
            common::Severity,
            entity::{EntityType, NewEntity},
            incident::NewIncident,
        },
    },
    models::GrafanaNotification,
};

pub async fn receive_alert(
    State(state): State<AppState>,
    Json(body): Json<GrafanaNotification>,
) -> Result<StatusCode, AppError> {
    let mut conn = state.database.get_connection()?;

    conn.transaction::<_, anyhow::Error, _>(|conn| {
        let incident_title = body
            .common_labels
            .get("alertname")
            .context("Incident title not present")?;

        let new_incident = NewIncident {
            title: incident_title,
            severity: Severity::High,
        };

        let incident_id = database::create_incident(conn, new_incident)?;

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

            let alert_id = database::create_alert(conn, new_alert)?;

            for entity in alert.annotations.vigilante_config.entities {
                let field_value = alert.labels.get(&entity.field).context("context")?;
                let entity_type = entity.entity_type;

                let new_entity = NewEntity {
                    name: field_value,
                    type_: EntityType::from_str(&entity_type)?,
                };
                let entity_id = database::create_entity(conn, new_entity)?;

                let new_alert_entity = NewAlertEntity {
                    alert_id,
                    entity_id,
                };
                database::create_alert_entity(conn, new_alert_entity)?;
            }
        }

        Ok(())
    })?;

    Ok(StatusCode::OK)
}

// Error handling

pub struct AppError(pub anyhow::Error);

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        warn!("Error: {}", self.0);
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
