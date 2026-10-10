use std::fs;

use schemars::schema_for;

#[path = "src/config/vigilante.rs"]
mod vigilante_config;

fn main() {
    std::fs::create_dir_all("json_schemas").unwrap();

    let vigilante_schema = schema_for!(vigilante_config::VigilanteConfig);
    let vigilante_schema_string = serde_json::to_string_pretty(&vigilante_schema).unwrap();

    fs::write(
        "json_schemas/vigilante_schema.json",
        vigilante_schema_string,
    )
    .unwrap();

    let rule_schema = schema_for!(vigilante_config::RuleConfig);
    let rule_schema_string = serde_json::to_string_pretty(&rule_schema).unwrap();

    fs::write("json_schemas/rule_schema.json", rule_schema_string).unwrap();
}
