use serde::Serialize;

use crate::db::models::{
    alert::Alert,
    entity::Entity,
    incident::{Incident, IncidentSummary},
};

#[derive(Serialize)]
pub struct IncidentsResponse {
    pub incidents: Vec<IncidentSummary>,
}

#[derive(Serialize)]
pub struct IncidentResponse {
    pub incident: Incident,
    pub alerts: Vec<Alert>,
    pub entities: Vec<Entity>,
}
