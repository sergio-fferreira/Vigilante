use serde::Serialize;

use crate::{
    config::vigilante::RuleConfig,
    db::models::{
        alert::Alert,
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
