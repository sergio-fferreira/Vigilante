use serde::Serialize;

use crate::db::models::incident::IncidentSummary;

#[derive(Serialize)]
pub struct IncidentsResponse {
    pub incidents: Vec<IncidentSummary>,
}
