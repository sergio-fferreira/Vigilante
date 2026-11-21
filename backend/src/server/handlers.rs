use axum::{
    Extension, Json,
    extract::{Path, Query, State},
    response::{IntoResponse, Response},
};
use grafana_plugin_sdk::backend::{AppInstanceSettings, PluginContext};
use http::StatusCode;
use serde_json::Value;
use tracing::{info, warn};

type MyPluginContext = PluginContext<AppInstanceSettings<Value, Value>>;

use crate::{
    AppState,
    db::{
        database,
        models::{
            comment::{CommentDTO, NewComment},
            note::NewNote,
            user::NewUser,
        },
    },
    grafana::models::UserResponse,
    server::dto::{
        AddComment, AddNotes, IncidentFilters, IncidentResponse, IncidentsResponse, RulesResponse,
        SetOwnerRequest, SetStatusRequest,
    },
};

pub async fn get_incidents_summary(
    Query(filters): Query<IncidentFilters>,
    State(state): State<AppState>,
) -> Result<Json<IncidentsResponse>, AppError> {
    info!("Received get_incidents request");

    let mut conn = state.database.get_connection()?;

    let incidents = database::get_incidents_summary(&mut conn, filters)?;

    let response = IncidentsResponse { incidents };

    Ok(Json(response))
}

pub async fn get_incident(
    Path(incident_id): Path<i32>,
    State(state): State<AppState>,
    Extension(context): Extension<MyPluginContext>,
) -> Result<Json<IncidentResponse>, AppError> {
    info!("Received get_incident request");

    let mut conn = state.database.get_connection()?;

    let new_user = NewUser {
        login: &context.user.unwrap().login,
    };
    let user_id = database::get_or_create_user(&mut conn, new_user)?;

    let incident = database::get_incident_by_id(&mut conn, incident_id)?;
    let alerts = database::get_alerts_of_incident(&mut conn, incident_id)?;
    let entities = database::get_entities_of_incident(&mut conn, incident_id)?;
    let comments = database::get_comments_of_incident(&mut conn, incident_id)?;
    let notes = database::get_notes_of_incident(&mut conn, incident_id, user_id)?;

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

pub async fn add_comment_to_incident(
    Path(incident_id): Path<i32>,
    State(state): State<AppState>,
    Extension(context): Extension<MyPluginContext>,
    Json(payload): Json<AddComment>,
) -> Result<Json<CommentDTO>, AppError> {
    info!("Received add_comment_to_incident request");

    let mut conn = state.database.get_connection()?;

    let new_user = NewUser {
        login: &context.user.unwrap().login,
    };
    let user_id = database::get_or_create_user(&mut conn, new_user)?;

    let new_comment = NewComment {
        body: &payload.comment,
        incident_id,
        user_id: Some(user_id),
    };
    let new_comment_id = database::create_comment(&mut conn, new_comment)?;

    let comment = database::get_comment_by_id(&mut conn, new_comment_id)?;

    Ok(Json(comment))
}

pub async fn update_note_of_incident(
    Path(incident_id): Path<i32>,
    State(state): State<AppState>,
    Extension(context): Extension<MyPluginContext>,
    Json(payload): Json<AddNotes>,
) -> Result<(), AppError> {
    info!("Received update_note_of_incident request");

    let mut conn = state.database.get_connection()?;

    let new_user = NewUser {
        login: &context.user.unwrap().login,
    };
    let user_id = database::get_or_create_user(&mut conn, new_user)?;

    let new_note = NewNote {
        body: &payload.notes,
        incident_id,
        user_id,
    };
    database::create_or_update_note(&mut conn, new_note)?;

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
