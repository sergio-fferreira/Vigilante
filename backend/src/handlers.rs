use axum::{
    Json,
    extract::{Path, State},
    response::{IntoResponse, Response},
};
use http::StatusCode;
use tracing::{info, warn};

use crate::{
    AppState,
    db::database,
    models::dto::{IncidentResponse, IncidentsResponse, RulesResponse},
};

pub async fn get_incidents_summary(
    State(state): State<AppState>,
) -> Result<Json<IncidentsResponse>, AppError> {
    info!("Received get_incidents request");

    let mut conn = state.database.get_connection()?;

    let incidents = database::get_incidents_summary(&mut conn)?;

    let response = IncidentsResponse { incidents };

    Ok(Json(response))
}

pub async fn get_incident(
    Path(incident_id): Path<i32>,
    State(state): State<AppState>,
) -> Result<Json<IncidentResponse>, AppError> {
    info!("Received get_incident request");

    let mut conn = state.database.get_connection()?;

    let incident = database::get_incident_by_id(&mut conn, incident_id)?;
    let alerts = database::get_alerts_of_incident(&mut conn, &incident)?;
    let entities = database::get_entities_of_incident(&mut conn, &incident)?;

    let response = IncidentResponse {
        incident,
        alerts,
        entities,
    };

    Ok(Json(response))
}

pub async fn get_rules(State(state): State<AppState>) -> Result<Json<RulesResponse>, AppError> {
    info!("Received get_rules request");

    let response = RulesResponse {
        rules: state
            .scheduler
            .running_rules
            .iter()
            .map(|arc_rule| (**arc_rule).clone())
            .collect(),
    };

    Ok(Json(response))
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
