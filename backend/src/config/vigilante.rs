use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Deserialize, Clone, JsonSchema)]
pub struct RuleConfig {
    pub name: String,
    pub schedule: String,

    pub grafana_query: serde_json::Value,
}
