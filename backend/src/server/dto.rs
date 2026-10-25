use serde::{Deserialize, Serialize};

use crate::{
    config::vigilante::RuleConfig,
    db::models::{
        alert::Alert,
        comment::CommentDTO,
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
    pub comments: Vec<CommentDTO>,
    pub notes: Option<String>,
}

#[derive(Serialize)]
pub struct RulesResponse {
    pub rules: Vec<RuleConfig>,
}

#[derive(Deserialize)]
pub struct SetOwnerRequest {
    pub new_owner_id: Option<i32>,
}

#[derive(Deserialize)]
pub struct SetStatusRequest {
    pub new_status: Status,
}
