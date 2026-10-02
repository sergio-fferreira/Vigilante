use schemars::JsonSchema;
use serde::Deserialize;

structstruck::strike! {
    #[structstruck::each[derive(Deserialize, Clone, JsonSchema)]]
    #[structstruck::each[allow(dead_code)]]

    pub struct RuleConfig {
        pub name: String,
        pub schedule: String,

        pub grafana_query: serde_json::Value,

        pub entities: Vec<pub struct Entity {
            pub field: String,
            pub r#type: String
        }>
    }
}
