# Vigilante

Vigilante is a small SIEM in the form of a Grafana plugin.

> [!WARNING]
> Vigilante was developed as a hobby project, and _probably_ should not be used in production settings currently.

![Incidents Overview](images/incidents_overview.png)
![Incident View](images/incident_view.png)

## Quickstart

To try a fully functional demo, run:

```sh
docker compose up --build
```

- URL: <http://localhost:3000/a/sergioferreira-vigilante-app/incidents>
- Username: `admin1234`
- Password: `admin1234`

After one minute, incidents should begin to populate the Incidents Overview.

For further explanation of how the demo works, see [Demo](#demo).

## Motivation

**Why a Grafana plugin instead of a standalone SIEM?**

- Grafana and SIEMs have multiple aspects in common: log visualization/querying, dashboards, and alerting. Why not add incident management on top and get a small but functional SIEM?
- Grafana is agnostic regarding its data sources. This means you could store logs on any storage you want (or multiple storages at the same time) and run Vigilante on top of it, as long as there is a Grafana data source for the storage backend.
  - Due to this, you also won't need to store logs in two locations - one for regular observability (for the SRE team) and another for the SIEM (for the SOC team). Everything can stay in the same place.

## Features

Vigilante provides the following on top of Grafana:

- Incident management
- Entity mapping
- Custom alerting interface

Grafana already provides:

- Data sources for many storage backends
- Log visualization and querying
- Dashboards

## Demo

The demo runs on the following components:

- **Grafana with the Vigilante plugin (mandatory)**
- **PostgreSQL (mandatory):** used by the Vigilante plugin
- **VictoriaLogs:** used for log storage
- **Vector:** used for the log pipeline
- **Log Generator:** used to generate fake/synthetic logs to feed Vigilante with incidents

```mermaid
flowchart LR
    subgraph Optional components
        log_gen[Log Generator] --> vector
        vector[Vector] --> victoria_logs
        victoria_logs[VictoriaLogs]
    end

    subgraph Mandatory components
        victoria_logs <--> grafana_vigilante[Grafana + Vigilante]
        grafana_vigilante <--> postgresql
        postgresql[PostgreSQL]
    end
```

## Configuration

All of this configuration is exemplified by the demo.

Prerequisites:

- Install the Vigilante plugin on Grafana
- Set up a PostgreSQL database

Initial steps:

- Since this plugin is unsigned (for now), and also forwards received configuration via environment variables, we need to inform Grafana as such. Add this section in `grafana.ini`, or use the equivalent environment variables:
  ```ini
  [plugins]
  allow_loading_unsigned_plugins = sergioferreira-vigilante-app
  forward_host_env_vars = sergioferreira-vigilante-app
  ```
- Set the `$VIGILANTE_CONFIG_FOLDER` environment variable to tell Vigilante where to look for its configuration files.

From now on, every other configuration can be put inside the `$VIGILANTE_CONFIG_FOLDER` folder.
The folder has the main configuration and the rules configuration files. Every configuration file can expand environment variables.

The main configuration file must be put at `$VIGILANTE_CONFIG_FOLDER/vigilante_config.json`. An example can be seen at [vigilante_config.json](vigilante_config/vigilante_config.json):

```jsonc
{
  "$schema": "../backend/json_schemas/vigilante_schema.json",

  "database_url": "${DATABASE_URL}",

  // Vigilante supports Basic and Bearer authentication (but not both) for authenticating Grafana API calls
  "grafana_auth": {
    "basic": {
      "username": "${GRAFANA_API_USER}",
      "password": "${GRAFANA_API_PASS}"
    }
  },
  // OR
  "grafana_auth": {
    "bearer": {
      "token": "${GRAFANA_API_TOKEN}"
    }
  }
}
```

Configuration files for each alerting rule can be put at `$VIGILANTE_CONFIG_FOLDER/rules/<rule_file>.json`. An example can be seen at [brute_force_by_ip_and_user.json](vigilante_config/rules/brute_force_by_ip_and_user.json):

```jsonc
{
  "$schema": "../../backend/json_schemas/rule_schema.json",

  // Alert name
  "name": "Brute Force Attempt",

  // Cron expression (6-field format) used by the scheduler to check alerts
  // In this case, the scheduler will check for the alert every minute
  "schedule": "0 * * * * *",

  // Severity of the alert
  // Can be of types: Informational, Low, Medium, High
  "severity": "Medium",

  // This query will be directly sent to Grafana API
  "grafana_query": {
    "from": "now-5m",
    "to": "now",
    "queries": [
      {
        "datasourceId": 1,
        "expr": "source.name:=\"auth-service\" AND level:=\"WARN\" | extract \"Failed login attempt for <username> from <client_ip> - Attempts: <attempt_count>/5 - Reason: <failure_reason>\"| fields timestamp, source.name, username, client_ip, attempt_count, failure_reason| filter NOT *:\"\" | sort by (_time) desc"
      }
    ]
  },

  // Entity mapping
  // Can be of types: User, Email, IP, Hostname, URL, Hash
  "entities": [
    {
      "field": "username",
      "type": "User"
    },
    {
      "field": "client_ip",
      "type": "IP"
    }
  ]
}
```
