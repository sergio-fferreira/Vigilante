import React, { useEffect, useState } from "react";
import { PluginPage } from "@grafana/runtime";
import { useParams } from "react-router-dom";
import {
  useStyles2,
  TextArea,
  Card,
  Badge,
  Combobox,
  UserIcon,
  Button,
  Divider,
} from "@grafana/ui";
import { css } from "@emotion/css";
import { GrafanaTheme2 } from "@grafana/data";
import { IncidentResponse, Status } from "types";
import { getSeverityColor } from "utils/severityColors";
import { STATUS_OPTIONS } from "../constants";
import {
  getIncidentById,
  updateIncidentStatus,
  updateIncidentOwner,
  addComment,
  addNote,
} from "../services/incidentService";
import { useUsers } from "../hooks/useUsers";
import { formatDate } from "utils/dates";

function Incident() {
  const { id } = useParams<{ id: string }>();
  const [incident, setIncidentRes] = useState<IncidentResponse | null>(null);
  const [notes, setNotes] = useState<string>("");
  const [newComment, setNewComment] = useState<string>("");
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

  const handleAddComment = async () => {
    if (!newComment.trim()) return;

    const addedComment = await addComment(incident.id, newComment);

    setIncidentRes((prev) =>
      prev
        ? { ...prev, comments: [...(prev.comments || []), addedComment] }
        : prev,
    );

    setNewComment("");
  };

  const handleSaveNotes = async () => {
    await addNote(incident.id, notes);
    setIncidentRes((prev) => (prev ? { ...prev, notes } : prev));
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
            <h3>Comments ({incident.comments.length})</h3>
            <ul className={styles.commentList}>
              {incident.comments.map((comment, index) => (
                <li key={index} className={styles.commentItem}>
                  <div className={styles.commentAvatar}>
                    <UserIcon
                      userView={{
                        user: {
                          name: comment.user || "System",
                        },
                      }}
                    />
                  </div>
                  <div className={styles.commentContent}>
                    <div className={styles.commentHeader}>
                      <span>{comment.user || "System"}</span>
                      <span>{formatDate(comment.created)}</span>
                    </div>
                    <div className={styles.commentBody}>{comment.body}</div>
                  </div>
                </li>
              ))}
            </ul>

            {/* New Comment Input Field & Send Button */}
            <div className={styles.commentInputContainer}>
              <TextArea
                className={styles.commentTextArea}
                value={newComment}
                onChange={(e) => setNewComment(e.currentTarget.value)}
                placeholder="Write a comment..."
                rows={1}
              />
              <Button onClick={handleAddComment} variant="primary">
                Send
              </Button>
            </div>
          </div>

          {/* Column 3 (Bottom) - Notes Section */}
          <div className={styles.notes}>
            <Divider />
            <h3>Notes</h3>
            <div className={styles.notesInputContainer}>
              <TextArea
                className={styles.textArea}
                value={notes}
                onChange={(e) => setNotes(e.currentTarget.value)}
                placeholder="Add investigation notes..."
              />
              <Button onClick={handleSaveNotes} variant="primary">
                Send
              </Button>
            </div>
          </div>
        </div>
      </div>
    </PluginPage>
  );
}

export default Incident;

const getStyles = (theme: GrafanaTheme2) => {
  const flexColumn = (gap = 1) => ({
    display: "flex",
    flexDirection: "column" as const,
    gap: theme.spacing(gap),
  });

  return {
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
      inset: 0,
      display: "grid",
      gridTemplateColumns: "repeat(3, 1fr)",
      gridTemplateRows: "repeat(3, 1fr)",
      gap: theme.spacing(2),
    }),
    columnSpan3: css({
      gridRow: "span 3",
      ...flexColumn(1),
    }),
    cardList: css({
      ...flexColumn(1),
      overflowY: "auto",
      listStyle: "none",
    }),
    comments: css({
      gridRow: "span 2",
      ...flexColumn(1),
      overflow: "hidden",
    }),
    commentList: css({
      ...flexColumn(1),
      overflowY: "auto",
      listStyle: "none",
      paddingRight: theme.spacing(0.5),
      flexGrow: 1,
    }),
    commentItem: css({
      display: "flex",
      alignItems: "flex-start",
      gap: theme.spacing(1.5),
      padding: theme.spacing(1.5),
      background: theme.colors.background.secondary,
      borderRadius: theme.shape.borderRadius(1),
    }),
    commentAvatar: css({
      flexShrink: 0,
      marginTop: theme.spacing(0.25),
    }),
    commentContent: css({
      ...flexColumn(0.5),
      flexGrow: 1,
      minWidth: 0,
    }),
    commentHeader: css({
      display: "flex",
      justifyContent: "space-between",
      alignItems: "center",
      fontSize: theme.typography.size.sm,
      color: theme.colors.text.secondary,
    }),
    commentBody: css({
      color: theme.colors.text.primary,
      wordBreak: "break-word",
    }),
    commentInputContainer: css({
      display: "flex",
      gap: theme.spacing(1),
      margin: `${theme.spacing(1)} ${theme.spacing(0.5)}`,
    }),
    commentTextArea: css({
      flexGrow: 1,
      resize: "none",
    }),
    notes: css({
      gridRowStart: 3,
      gridColumnStart: 3,
      ...flexColumn(1),
    }),
    notesInputContainer: css({
      display: "flex",
      gap: theme.spacing(1),
      flexGrow: 1,
    }),
    textArea: css({
      flexGrow: 1,
      resize: "none",
    }),
  };
};
