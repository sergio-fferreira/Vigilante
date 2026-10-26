use axum::{
    Json,
    extract::{Path, State},
    response::{IntoResponse, Response},
};
use http::StatusCode;
use tracing::{info, warn};

//type MyPluginContext = PluginContext<AppInstanceSettings<Value, Value>>;

use crate::{
    AppState,
    db::{database, models::user::NewUser},
    grafana::models::UserResponse,
    server::dto::{
        IncidentResponse, IncidentsResponse, RulesResponse, SetOwnerRequest, SetStatusRequest,
    },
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
    let alerts = database::get_alerts_of_incident(&mut conn, incident_id)?;
    let entities = database::get_entities_of_incident(&mut conn, incident_id)?;
    let comments = database::get_comments_of_incident(&mut conn, incident_id)?;
    let notes = database::get_notes_of_incident(&mut conn, incident_id)?;

    let response = IncidentResponse {
        incident,
        alerts,
        entities,
        comments,
        notes,
    };

    Ok(Json(response))
}

pub async fn get_rules(State(state): State<AppState>) -> Result<Json<RulesResponse>, AppError> {
    info!("Received get_rules request");

    let response = RulesResponse {
        rules: state.scheduler.running_rules.to_vec(),
    };

    Ok(Json(response))
}

pub async fn set_incident_owner(
    Path(incident_id): Path<i32>,
    State(state): State<AppState>,
    Json(payload): Json<SetOwnerRequest>,
) -> Result<(), AppError> {
    info!("Received set_incident_owner request");

    // TODO check if the owner is valid

    let mut conn = state.database.get_connection()?;

    let user_id = match payload.new_owner {
        Some(new_owner) => {
            let new_user = NewUser { login: &new_owner };
            let new_user_id = database::get_or_create_user(&mut conn, new_user)?;

            Some(new_user_id)
        }
        None => None,
    };

    database::update_incident_owner(&mut conn, incident_id, user_id)?;

    Ok(())
}

pub async fn get_possible_users(
    State(state): State<AppState>,
) -> Result<Json<Vec<UserResponse>>, AppError> {
    info!("Received get_possible_users request");

    Ok(Json(state.grafana_client.users().await?))
}

pub async fn set_incident_status(
    Path(incident_id): Path<i32>,
    State(state): State<AppState>,
    Json(payload): Json<SetStatusRequest>,
) -> Result<(), AppError> {
    info!("Received set_incident_status request");

    let mut conn = state.database.get_connection()?;

    database::update_incident_status(&mut conn, incident_id, payload.new_status)?;

    Ok(())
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
