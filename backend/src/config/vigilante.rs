use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

structstruck::strike! {
    #[structstruck::each[derive(Serialize, Deserialize, Clone, JsonSchema)]]

    pub struct VigilanteConfig {
        pub database_url: String,
        pub grafana_auth: #[serde(rename_all = "snake_case")] pub enum Auth {
            Basic { username: String, password: String },
            Bearer { token: String},
        }
    }
}

structstruck::strike! {
    #[structstruck::each[derive(Serialize, Deserialize, Clone, JsonSchema)]]
    #[structstruck::each[allow(dead_code)]]

    pub struct RuleConfig {
        pub name: String,
        pub schedule: String,
        pub severity: pub enum Severity {
            Informational,
            Low,
            Medium,
            High,
        },

        pub grafana_query: serde_json::Value,

        pub entities: Vec<pub struct Entity {
            pub field: String,
            pub r#type: String
        }>
    }
}
