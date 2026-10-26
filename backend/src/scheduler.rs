use std::collections::HashSet;
use std::str::FromStr;
use std::sync::Arc;

use anyhow::Context;
use diesel::Connection;
use tokio_cron_scheduler::{Job, JobScheduler};
use tracing::{info, warn};

use crate::config::parse_config::FileConfiguration;
use crate::db::database::{self, get_compatible_incidents_for_entities};
use crate::db::models::alert::NewAlert;
use crate::db::models::alert_entity::NewAlertEntity;
use crate::db::models::entity::{EntityType, NewEntity};
use crate::db::models::incident::NewIncident;
use crate::grafana::client::GrafanaClient;
use crate::utils::value_table::ValueTable;
use crate::{
    config::vigilante::RuleConfig,
    db::database::{Database, DbConnection},
};

#[derive(Clone)]
pub struct Scheduler {
    database: Database,
    client: GrafanaClient,

    scheduler: JobScheduler,

    pub running_rules: Vec<RuleConfig>,
}

impl Scheduler {
    pub async fn new(database: Database, client: GrafanaClient) -> Result<Self, anyhow::Error> {
        let scheduler = JobScheduler::new().await?;
        scheduler.start().await?;

        let running_rules = Vec::new();

        Ok(Self {
            database,
            client,
            scheduler,
            running_rules,
        })
    }

    pub async fn setup_jobs(
        &mut self,
        file_configuration: Arc<FileConfiguration>,
    ) -> Result<(), anyhow::Error> {
        for rule_config in &file_configuration.rules {
            let schedule = rule_config.schedule.clone();
            let database = self.database.clone();
            let client = self.client.clone();

            let rule_config_for_job = Arc::new(rule_config.clone());

            let job = Job::new_async(schedule.as_str(), move |_, _| {
                let client_run = client.clone();
                let database_run = database.clone();
                let rule_config_run = Arc::clone(&rule_config_for_job);

                Box::pin(async move {
                    match run_rule(&rule_config_run, &client_run, &database_run).await {
                        Ok(_) => info!("Job executed successfully"),
                        Err(e) => warn!("Scheduled job failed with error: {}", e),
                    }
                })
            })?;

            self.scheduler.add(job).await?;

            // TODO do not clone
            self.running_rules.push(rule_config.clone());
        }

        Ok(())
    }
}

async fn run_rule(
    rule_config: &RuleConfig,
    client: &GrafanaClient,
    database: &Database,
) -> Result<(), anyhow::Error> {
    info!("Running rule \"{}\"", rule_config.name);

    let response = client.query(&rule_config.grafana_query).await?;

    for (_, mut result) in response.results {
        let frame = result.frames.remove(0);

        let schema = frame.schema.fields;
        let data = frame.data.values;

        let value_table = ValueTable::new(schema, data)?;

        process_rows(database.get_connection()?, rule_config, &value_table)?;
    }

    Ok(())
}

fn process_rows(
    mut conn: DbConnection,
    rule_config: &RuleConfig,
    value_table: &ValueTable,
) -> Result<(), anyhow::Error> {
    let alert_title = &rule_config.name;

    conn.transaction::<_, anyhow::Error, _>(|conn| {
        for row in &value_table.rows {
            let mut entities = HashSet::new();

            for entity in &rule_config.entities {
                let field_value = row.get(&entity.field).context("Could not get value")?;
                let field_value_str = match field_value.as_str() {
                    Some(x) => x,
                    None => &field_value.to_string(),
                };
                let entity_type = &entity.r#type;

                let new_entity = NewEntity {
                    name: field_value_str,
                    type_: EntityType::from_str(entity_type)?,
                };
                let entity_id = database::get_or_create_entity(conn, new_entity)?;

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
                        severity: rule_config.severity.clone().into(),
                    };

                    database::create_incident_with_comment(conn, new_incident)?
                }
            };

            // Create alert associated to the incident
            let new_alert = NewAlert {
                incident_id,
                title: alert_title,
                severity: rule_config.severity.clone().into(),
            };

            let alert_id = database::create_alert_with_comment(conn, new_alert)?;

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
