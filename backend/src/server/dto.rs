use serde::{Deserialize, Serialize};

use crate::{
    config::vigilante::RuleConfig,
    db::models::{
        alert::Alert,
        comment::CommentDTO,
        common::Status,
        entity::Entity,
        incident::{IncidentDTO, IncidentSummaryDTO},
    },
};

#[derive(Serialize)]
pub struct IncidentsResponse {
    pub incidents: Vec<IncidentSummaryDTO>,
}

#[derive(Serialize)]
pub struct IncidentResponse {
    #[serde(flatten)]
    pub incident: IncidentDTO,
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
    pub new_owner: Option<String>,
}

#[derive(Deserialize)]
pub struct SetStatusRequest {
    pub new_status: Status,
}

#[derive(Deserialize)]
pub struct AddComment {
    pub comment: String,
}

#[derive(Deserialize)]
pub struct AddNotes {
    pub notes: String,
}
