use serde::{Deserialize, Serialize};

use crate::{
    config::vigilante::RuleConfig,
    db::models::{
        alert::Alert,
        common::Status,
        entity::Entity,
        incident::{Incident, IncidentSummary},
    },
};

#[derive(Serialize)]
pub struct IncidentsResponse {
    pub incidents: Vec<IncidentSummary>,
}

#[derive(Serialize)]
pub struct IncidentResponse {
    #[serde(flatten)]
    pub incident: Incident,
    pub alerts: Vec<Alert>,
    pub entities: Vec<Entity>,
}

#[derive(Serialize)]
pub struct RulesResponse {
    pub rules: Vec<RuleConfig>,
}

#[derive(Deserialize)]
pub struct SetOwnerRequest {
    pub new_owner: Option<String>,
}

#[derive(Deserialize)]
pub struct SetStatusRequest {
    pub new_status: Status,
}
