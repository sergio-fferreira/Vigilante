use jiff::Timestamp;
use serde::Deserialize;
use serde_with::json::JsonString;
use serde_with::serde_as;
use std::collections::HashMap;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrafanaNotification {
    pub common_labels: HashMap<String, String>,
    pub alerts: Vec<Alert>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Alert {
    pub labels: HashMap<String, String>,
    pub annotations: Annotations,
    pub starts_at: Timestamp,
}

#[serde_as]
#[derive(Debug, Deserialize)]
pub struct Annotations {
    #[serde_as(as = "JsonString")]
    pub vigilante_config: VigilanteConfig,
}

#[derive(Debug, Deserialize)]
pub struct VigilanteConfig {
    pub entities: Vec<Entity>,
}

#[derive(Debug, Deserialize)]
pub struct Entity {
    pub field: String,
    #[serde(rename = "type")]
    pub entity_type: String,
}
