use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use serde_with::StringWithSeparator;
use serde_with::formats::CommaSeparator;
use serde_with::serde_as;

use crate::utils::owner_filter::OwnerFilter;
use crate::{
    config::vigilante::RuleConfig,
    db::models::{
        alert::Alert,
        comment::CommentDTO,
        common::{Severity, Status},
        entity::Entity,
        incident::{IncidentDTO, IncidentSummaryDTO},
    },
};

#[serde_as]
#[derive(Deserialize, Debug)]
pub struct IncidentFilters {
    #[serde_as(as = "Option<StringWithSeparator<CommaSeparator, String>>")]
    pub title: Option<HashSet<String>>,
    #[serde_as(as = "Option<StringWithSeparator<CommaSeparator, Severity>>")]
    pub severity: Option<HashSet<Severity>>,
    #[serde_as(as = "Option<StringWithSeparator<CommaSeparator, Status>>")]
    pub status: Option<HashSet<Status>>,
    #[serde_as(as = "Option<StringWithSeparator<CommaSeparator, OwnerFilter>>")]
    pub owner: Option<HashSet<OwnerFilter>>,
}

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
