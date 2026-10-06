import React, { useEffect, useState } from "react";
import { PluginPage, getBackendSrv } from "@grafana/runtime";
import { useParams } from "react-router-dom";
import { useStyles2, TextArea, Card, Badge } from "@grafana/ui";
import { css } from "@emotion/css";
import { GrafanaTheme2 } from "@grafana/data";
import { IncidentResponse } from "types";

function Incident() {
  const { id } = useParams<{ id: string }>();
  const [incidentRes, setIncidentRes] = useState<IncidentResponse | null>(null);
  const [notes, setNotes] = useState<string>("");
  const styles = useStyles2(getStyles);

  useEffect(() => {
    if (!id) return;

    getBackendSrv()
      .get<IncidentResponse>(
        `/api/plugins/sergioferreira-vigilante-app/resources/incidents/${id}`,
      )
      .then((data) => {
        setIncidentRes(data);
        setNotes(data.incident.notes || "");
      });
  }, [id]);

  if (!incidentRes) {
    return null;
  }

  const { incident, alerts, entities } = incidentRes;

  const pageNav = {
    text: incident.title || "Incident",
    subTitle: `#${incident.id} • ${incident.severity} • ${incident.status}`,
  };

  return (
    <PluginPage pageNav={pageNav}>
      <div className={styles.wrapper}>
        <div className={styles.container}>
          {/* Column 1 - Alerts Section */}
          <div className={styles.columnSpan3}>
            <h3>Alerts ({alerts.length})</h3>
            <ul className={styles.cardList}>
              {alerts.map((alert) => (
                <li key={alert.id}>
                  <Card noMargin>
                    <Card.Heading>{alert.title}</Card.Heading>
                    <Card.Meta>
                      <span>ID: #{alert.id}</span>
                      <span>{new Date(alert.timestamp).toLocaleString()}</span>
                    </Card.Meta>
                    <Card.Tags>
                      <Badge text={alert.severity} color="blue" />
                    </Card.Tags>
                  </Card>
                </li>
              ))}
            </ul>
          </div>

          {/* Column 2 - Entities Section */}
          <div className={styles.columnSpan3}>
            <h3>Entities ({entities.length})</h3>
            <ul className={styles.cardList}>
              {entities.map((entity) => (
                <li key={entity.id}>
                  <Card noMargin>
                    <Card.Heading>{entity.name}</Card.Heading>
                    <Card.Meta>
                      <span>Type: {entity.type}</span>
                    </Card.Meta>
                  </Card>
                </li>
              ))}
            </ul>
          </div>

          {/* Column 3 (Top) - Comments Section */}
          <div className={styles.comments}>
            <h3>Comments</h3>
          </div>

          {/* Column 3 (Bottom) - Notes Section */}
          <div className={styles.notes}>
            <h3>Notes</h3>
            <TextArea
              className={styles.textArea}
              value={notes}
              onChange={(e) => setNotes(e.currentTarget.value)}
              placeholder="Add investigation notes..."
            />
          </div>
        </div>
      </div>
    </PluginPage>
  );
}

export default Incident;

const getStyles = (theme: GrafanaTheme2) => ({
  wrapper: css({
    position: "relative",
    height: "100%",
    width: "100%",
  }),
  container: css({
    position: "absolute",
    top: 0,
    bottom: 0,
    left: 0,
    right: 0,
    display: "grid",
    gridTemplateColumns: "repeat(3, 1fr)",
    gridTemplateRows: "repeat(3, 1fr)",
    gap: theme.spacing(2),
  }),
  columnSpan3: css({
    gridRow: "span 3",
    display: "flex",
    flexDirection: "column",
    gap: theme.spacing(1),
  }),
  cardList: css({
    display: "flex",
    flexDirection: "column",
    gap: theme.spacing(1),
    overflowY: "auto",
    listStyle: "none",
  }),
  comments: css({
    gridRow: "span 2",
  }),
  notes: css({
    gridRowStart: 3,
    gridColumnStart: 3,
    display: "flex",
    flexDirection: "column",
    gap: theme.spacing(1),
  }),
  textArea: css({
    flexGrow: 1,
    resize: "none",
  }),
});
