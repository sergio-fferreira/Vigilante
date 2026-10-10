use std::path::Path;

use anyhow::{Ok, bail};
use dirwalk::WalkBuilder;
use serde::Deserialize;
use tracing::info;

use crate::config::vigilante::{RuleConfig, VigilanteConfig};

pub struct FileConfiguration {
    pub vigilante: VigilanteConfig,
    pub rules: Vec<RuleConfig>,
}

pub fn parse_configuration(
    vigilante_config_folder: &Path,
) -> Result<FileConfiguration, anyhow::Error> {
    if !vigilante_config_folder.exists() {
        bail!("Config folder does not exist");
    }

    // Main configuration
    let vigilante_config_file = vigilante_config_folder.join("vigilante_config.json");
    let vigilante_config = parse_file_to_struct(&vigilante_config_file)?;

    // Rules configuration
    let rule_folder = vigilante_config_folder.join("rules");

    let walk_result = WalkBuilder::new(&rule_folder)
        .max_depth(0)
        .extensions(["json"])
        .build()?;

    let mut rules_config = Vec::new();

    for entry in walk_result.entries {
        let absolute_file_path = rule_folder.join(&entry.relative_path);

        let rule_config = parse_file_to_struct(&absolute_file_path)?;
        rules_config.push(rule_config);
    }

    Ok(FileConfiguration {
        vigilante: vigilante_config,
        rules: rules_config,
    })
}

fn parse_file_to_struct<T>(file_path: &Path) -> Result<T, anyhow::Error>
where
    for<'de> T: Deserialize<'de>,
{
    let file_display = file_path.display();
    info!("Reading file {}", file_display);

    let contents = std::fs::read_to_string(file_path)?;
    let contents = varsubst::substitute_from_env(&contents)?;

    let parsed_struct: T = serde_json::from_str(&contents)?;

    info!("File \"{}\" successfully parsed", file_display);

    Ok(parsed_struct)
}
