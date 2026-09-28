use std::fs;

use schemars::schema_for;

#[path = "src/config/vigilante.rs"]
mod vigilante_config;

fn main() {
    let schema = schema_for!(vigilante_config::RuleConfig);
    let schema_string = serde_json::to_string_pretty(&schema).unwrap();

    fs::write("rule_schema.json", schema_string).unwrap();
}
