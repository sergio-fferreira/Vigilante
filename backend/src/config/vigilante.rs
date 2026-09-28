use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Deserialize, JsonSchema)]
pub struct RuleConfig {
    pub name: String,
    pub schedule: String,
}
