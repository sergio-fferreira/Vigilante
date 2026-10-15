import React, { useEffect, useState } from "react";
import { PluginPage } from "@grafana/runtime";
import { useParams } from "react-router-dom";
import { useStyles2, TextArea, Card, Badge, Combobox } from "@grafana/ui";
import { css } from "@emotion/css";
import { GrafanaTheme2 } from "@grafana/data";
import { IncidentResponse, Status } from "types";
import { getSeverityColor } from "utils/severityColors";
import { STATUS_OPTIONS } from "../constants";
import {
  getIncidentById,
  updateIncidentStatus,
  updateIncidentOwner,
} from "../services/incidentService";
import { useUsers } from "../hooks/useUsers";

function Incident() {
  const { id } = useParams<{ id: string }>();
  const [incident, setIncidentRes] = useState<IncidentResponse | null>(null);
  const [notes, setNotes] = useState<string>("");
  const { ownerOptions } = useUsers();
  const styles = useStyles2(getStyles);

  useEffect(() => {
    if (!id) return;

    getIncidentById(id).then((data) => {
      setIncidentRes(data);
      setNotes(data.notes || "");
    });
  }, [id]);

  if (!incident) {
    return null;
  }

  const handleStatusChange = async (newStatus: Status) => {
    await updateIncidentStatus(incident.id, newStatus);
    setIncidentRes((prev) => (prev ? { ...prev, status: newStatus } : prev));
  };

  const handleOwnerChange = async (newOwner: string | null) => {
    await updateIncidentOwner(incident.id, newOwner);
    setIncidentRes((prev) => (prev ? { ...prev, owner: newOwner } : prev));
  };

  const pageNav = {
    text: incident.title || "Incident",
  };

  const subTitle = (
    <div className={styles.subTitleWrapper}>
      <span>#{incident.id}</span>
      <span>•</span>
      <Badge
        color={getSeverityColor(incident.severity)}
        text={incident.severity}
      />
    </div>
  );

  const actions = (
    <div className={styles.headerActions}>
      <div className={styles.actionItem}>
        <span>Status:</span>
        <div className={styles.comboboxWrapper}>
          <Combobox
            options={STATUS_OPTIONS}
            value={incident.status}
            onChange={(option) => {
              if (option?.value) {
                handleStatusChange(option.value as Status);
              }
            }}
          />
        </div>
      </div>
      <div className={styles.actionItem}>
        <span>Owner:</span>
        <div className={styles.comboboxWrapper}>
          <Combobox
            options={ownerOptions}
            value={incident.owner ?? ""}
            placeholder="Unassigned"
            isClearable
            onChange={(option) =>
              handleOwnerChange(option?.value ? option.value : null)
            }
          />
        </div>
      </div>
    </div>
  );

  return (
    <PluginPage pageNav={pageNav} subTitle={subTitle} actions={actions}>
      <div className={styles.wrapper}>
        <div className={styles.container}>
          {/* Column 1 - Alerts Section */}
          <div className={styles.columnSpan3}>
            <h3>Alerts ({incident.alerts.length})</h3>
            <ul className={styles.cardList}>
              {incident.alerts.map((alert) => (
                <li key={alert.id}>
                  <Card noMargin>
                    <Card.Heading>{alert.title}</Card.Heading>
                    <Card.Meta>
                      <span>#{alert.id}</span>
                      <span>{new Date(alert.timestamp).toLocaleString()}</span>
                    </Card.Meta>
                    <Card.Tags>
                      <Badge
                        color={getSeverityColor(alert.severity)}
                        text={alert.severity}
                      />
                    </Card.Tags>
                  </Card>
                </li>
              ))}
            </ul>
          </div>

          {/* Column 2 - Entities Section */}
          <div className={styles.columnSpan3}>
            <h3>Entities ({incident.entities.length})</h3>
            <ul className={styles.cardList}>
              {incident.entities.map((entity) => (
                <li key={entity.id}>
                  <Card noMargin>
                    <Card.Heading>{entity.name}</Card.Heading>
                    <Card.Meta>
                      <span>{entity.type}</span>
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
  subTitleWrapper: css({
    display: "inline-flex",
    alignItems: "center",
    gap: theme.spacing(1),
  }),
  headerActions: css({
    display: "flex",
    flexDirection: "column",
    alignItems: "flex-end",
    gap: theme.spacing(1),
  }),
  actionItem: css({
    display: "flex",
    alignItems: "center",
    gap: theme.spacing(1.5),
    color: theme.colors.text.secondary,
  }),
  comboboxWrapper: css({
    width: "220px",
  }),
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
