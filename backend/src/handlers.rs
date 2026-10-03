use axum::{
    Json,
    extract::State,
    response::{IntoResponse, Response},
};
use http::StatusCode;
use tracing::{info, warn};

use crate::{AppState, db::database::get_incidents_and_summary, models::dto::IncidentsResponse};

pub async fn get_incidents_summary(
    State(state): State<AppState>,
) -> Result<Json<IncidentsResponse>, AppError> {
    info!("Received get_incidents request");

    let mut conn = state.database.get_connection()?;

    let incidents = get_incidents_and_summary(&mut conn)?;

    let response = IncidentsResponse { incidents };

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
