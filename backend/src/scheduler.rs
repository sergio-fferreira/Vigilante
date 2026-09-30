use anyhow::bail;
use dirwalk::WalkBuilder;
use reqwest::Client;
use std::path::Path;
use std::sync::Arc;
use tokio_cron_scheduler::{Job, JobScheduler};
use tracing::{info, warn};

use crate::config::vigilante::RuleConfig;

#[derive(Clone)]
pub struct Scheduler {
    scheduler: JobScheduler,
    client: Client,
}

impl Scheduler {
    pub async fn new() -> Result<Self, anyhow::Error> {
        let scheduler = JobScheduler::new().await?;
        scheduler.start().await?;

        let client = Client::new();

        Ok(Self { scheduler, client })
    }

    pub async fn process_rules(&self, vigilante_config_folder: &Path) -> Result<(), anyhow::Error> {
        if !vigilante_config_folder.exists() {
            bail!("Config folder does not exist");
        }

        let rule_folder = vigilante_config_folder.join("rules");

        let walk_result = WalkBuilder::new(&rule_folder)
            .max_depth(0)
            .extensions(["json"])
            .build()?;

        for entry in walk_result.entries {
            let absolute_file_path = rule_folder.join(&entry.relative_path);

            info!("Reading file {}", absolute_file_path.display());
            let contents = std::fs::read_to_string(absolute_file_path)?;
            let config: RuleConfig = serde_json::from_str(&contents)?;

            info!("Rule config \"{}\" successfully parsed", config.name);

            let config = Arc::new(config);
            let schedule = config.schedule.clone();

            let client = self.client.clone();

            let job = Job::new_async(schedule, move |_, _| {
                let config = Arc::clone(&config);

                let client = client.clone();

                Box::pin(async move {
                    info!("Running rule \"{}\"", config.name);

                    let result: Result<(), anyhow::Error> = async {
                        let response = client
                            .post("http://localhost:3000/api/ds/query")
                            .json(&config.grafana_query)
                            .send()
                            .await?
                            .text()
                            .await?;

                        info!("{}", response);

                        Ok(())
                    }
                    .await;

                    match result {
                        Ok(_) => {
                            info!("Job executed successfully")
                        }
                        Err(e) => warn!("Scheduled job failed with error: {}", e),
                    }
                })
            })?;

            self.scheduler.add(job).await?;
        }

        Ok(())
    }
}
