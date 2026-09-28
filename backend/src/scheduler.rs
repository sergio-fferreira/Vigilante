use anyhow::bail;
use dirwalk::WalkBuilder;
use std::path::{Path, PathBuf};
use tokio_cron_scheduler::{Job, JobScheduler};
use tracing::info;

use crate::config::vigilante::RuleConfig;

#[derive(Clone)]
pub struct Scheduler {
    scheduler: JobScheduler,
}

impl Scheduler {
    pub async fn new() -> Result<Self, anyhow::Error> {
        let scheduler = JobScheduler::new().await?;
        scheduler.start().await?;

        Ok(Self {
            scheduler: scheduler,
        })
    }

    pub async fn process_rules(&self, vigilante_config_folder: &Path) -> Result<(), anyhow::Error> {
        if !vigilante_config_folder.exists() {
            bail!("Config folder does not exist");
        }

        let rule_folder = vigilante_config_folder.join("rules");

        let walk_result = WalkBuilder::new(&rule_folder)
            .max_depth(0)
            .extensions(&["json"])
            .build()?;

        for entry in walk_result.entries {
            let absolute_file_path = rule_folder.join(&entry.relative_path);

            info!("Reading file {}", absolute_file_path.display());
            let contents = std::fs::read_to_string(absolute_file_path)?;
            let config: RuleConfig = serde_json::from_str(&contents)?;

            info!("Rule config \"{}\" successfully parsed", config.name);

            let job = Job::new_async(config.schedule, move |uuid, mut l| {
                let job_name = config.name.clone();

                Box::pin(async move {
                    info!("Running rule \"{}\"", job_name);
                })
            })?;

            self.scheduler.add(job).await?;
        }

        Ok(())
    }
}
