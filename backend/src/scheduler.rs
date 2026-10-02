use std::str::FromStr;
use std::sync::Arc;
use std::{collections::HashSet, path::Path};

use anyhow::bail;
use diesel::Connection;
use dirwalk::WalkBuilder;
use reqwest::Client;
use tokio_cron_scheduler::{Job, JobScheduler};
use tracing::{info, warn};

use crate::db::database::{self, get_compatible_incidents_for_entities};
use crate::db::models::alert::NewAlert;
use crate::db::models::alert_entity::NewAlertEntity;
use crate::db::models::common::Severity;
use crate::db::models::entity::{EntityType, NewEntity};
use crate::db::models::incident::NewIncident;
use crate::value_table::ValueTable;
use crate::{
    config::vigilante::RuleConfig,
    db::database::{Database, DbConnection},
    models::QueryResponse,
};

#[derive(Clone)]
pub struct Scheduler {
    database: Database,

    scheduler: JobScheduler,
    client: Client,
}

impl Scheduler {
    pub async fn new(database: Database) -> Result<Self, anyhow::Error> {
        let scheduler = JobScheduler::new().await?;
        scheduler.start().await?;

        let client = Client::new();

        Ok(Self {
            database,
            scheduler,
            client,
        })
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
            let database = self.database.clone();
            let client = self.client.clone();

            let job = Job::new_async(schedule, move |_, _| {
                let rule_config = Arc::clone(&config);
                let client = client.clone();
                let database = database.clone();

                Box::pin(async move {
                    info!("Running rule \"{}\"", rule_config.name);

                    let result: Result<(), anyhow::Error> = async {
                        let response: QueryResponse = client
                            .post("http://localhost:3000/api/ds/query")
                            .json(&rule_config.grafana_query)
                            .send()
                            .await?
                            .json()
                            .await?;

                        info!("{:#?}", response);

                        for (_, mut result) in response.results {
                            let frame = result.frames.remove(0);

                            let schema = frame.schema.fields;
                            let data = frame.data.values;

                            let value_table = ValueTable::new(schema, data)?;

                            process_rows(database.get_connection()?, &rule_config, &value_table)?;
                        }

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

fn process_rows(
    mut conn: DbConnection,
    rule_config: &RuleConfig,
    value_table: &ValueTable,
) -> Result<(), anyhow::Error> {
    let alert_title = &rule_config.name;
    let num_rows = value_table.num_rows();

    conn.transaction::<_, anyhow::Error, _>(|conn| {
        for i in 0..num_rows {
            let mut entities = HashSet::new();

            for entity in &rule_config.entities {
                let field_value = &value_table.get_value(i, &entity.field)?;
                let field_value_str = match field_value.as_str() {
                    Some(x) => x,
                    None => &field_value.to_string(),
                };
                let entity_type = &entity.r#type;

                let new_entity = NewEntity {
                    name: field_value_str,
                    type_: EntityType::from_str(entity_type)?,
                };
                let entity_id = database::create_entity(conn, new_entity)?;

                entities.insert(entity_id);
            }

            // Check if a compatible incident already exists
            // If not, create one
            let possible_compatible_incident_id =
                get_compatible_incidents_for_entities(conn, &entities)?;

            let incident_id = match possible_compatible_incident_id {
                Some(id) => id,
                None => {
                    let new_incident = NewIncident {
                        title: alert_title,
                        severity: Severity::High,
                    };

                    database::create_incident(conn, new_incident)?
                }
            };

            // Create alert associated to the incident
            let new_alert = NewAlert {
                incident_id,
                title: alert_title,
                severity: Severity::High,
            };

            let alert_id = database::create_alert(conn, new_alert)?;

            // Associate entities to the alert
            for entity_id in entities {
                let new_alert_entity = NewAlertEntity {
                    alert_id,
                    entity_id,
                };
                database::create_alert_entity(conn, new_alert_entity)?;
            }
        }

        Ok(())
    })?;

    Ok(())
}
