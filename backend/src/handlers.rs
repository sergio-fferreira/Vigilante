use std::{collections::HashSet, str::FromStr};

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
        database::{self, get_compatible_incidents_for_entities},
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
        for alert in body.alerts {
            let alert_title = alert
                .labels
                .get("alertname")
                .context("Alert name not present")?;

            // Create entities first
            let mut entities = HashSet::new();

            for entity in alert.annotations.vigilante_config.entities {
                let field_value = alert.labels.get(&entity.field).context("context")?;
                let entity_type = entity.entity_type;

                let new_entity = NewEntity {
                    name: field_value,
                    type_: EntityType::from_str(&entity_type)?,
                };
                let entity_id = database::create_entity(conn, new_entity)?;

                entities.insert(entity_id);
            }

            // Check if a compatible incident already exists
            // If not, create one
            let possible_compatible_incident_id =
                get_compatible_incidents_for_entities(conn, &entities)?;

            let incident_id = match possible_compatible_incident_id {
                Some(id) => id,
                None => {
                    let new_incident = NewIncident {
                        title: alert_title,
                        severity: Severity::High,
                    };

                    database::create_incident(conn, new_incident)?
                }
            };

            // Create alert associated to the incident
            let new_alert = NewAlert {
                incident_id,
                timestamp: alert.starts_at,
                title: alert_title,
                severity: Severity::High,
            };

            let alert_id = database::create_alert(conn, new_alert)?;

            // Associate entities to the alert
            for entity_id in entities {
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
