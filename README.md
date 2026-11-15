# Vigilante

Vigilante is a small SIEM in the form of a Grafana plugin.

|     Incidents Overview      |     Incident View      |
| :-------------------------: | :--------------------: |
| ![](incidents_overview.png) | ![](incident_view.png) |

## Quickstart

To try a fully functional demo, run:

```sh
docker compose up --build
```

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
