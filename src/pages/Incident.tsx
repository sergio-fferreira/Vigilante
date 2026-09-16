import React from "react";
import { PluginPage } from "@grafana/runtime";
import { useParams } from "react-router-dom";
import { useStyles2, TextArea, Card } from "@grafana/ui";
import { css } from "@emotion/css";
import { GrafanaTheme2 } from "@grafana/data";

function Incident() {
  const { id } = useParams();

  const styles = useStyles2(getStyles);

  const pageNav = {
    text: "Brute Force",
    subTitle: `#${id}`,
  };

  return (
    <PluginPage pageNav={pageNav}>
      <div className={styles.container}>
        <div className={styles.alerts}>
          <h3>Alerts</h3>
          <ul className={styles.card_list}>
            <li>
              <Card noMargin>
                <Card.Heading>Brute Force</Card.Heading>
                <Card.Figure>
                  <img
                    alt="Grafana Logo"
                    height="40"
                    src="https://grafana.com/static/assets/img/apple-touch-icon.png"
                    width="40"
                  />
                </Card.Figure>
                <Card.Meta>Grafana</Card.Meta>
              </Card>
            </li>
          </ul>
        </div>

        <div className={styles.entities}>
          <h3>Entities</h3>
          <ul className={styles.card_list}>
            <li>
              <Card noMargin>
                <Card.Heading>Brute Force</Card.Heading>
                <Card.Figure>
                  <img
                    alt="Grafana Logo"
                    height="40"
                    src="https://grafana.com/static/assets/img/apple-touch-icon.png"
                    width="40"
                  />
                </Card.Figure>
                <Card.Meta>Grafana</Card.Meta>
              </Card>
            </li>
          </ul>
        </div>

        <div className={styles.comments}>
          <h3>Comments</h3>
        </div>

        <div className={styles.notes}>
          <h3>Notes</h3>
          <TextArea className={styles.text_area}></TextArea>
        </div>
      </div>
    </PluginPage>
  );
}

const getStyles = (theme: GrafanaTheme2) => ({
  container: css({
    display: "grid",
    gridTemplateColumns: "repeat(3, 1fr)",
    gridTemplateRows: "repeat(3, 1fr)",
    gap: theme.spacing(2),
    height: "100%",
    "> *": {
      borderRadius: theme.shape.radius.default,
    },
  }),

  card_list: css({
    display: "grid",
    gap: "8px",
    listStyle: "none",
  }),

  alerts: css({
    gridRow: "span 3",
  }),

  entities: css({
    gridRow: "span 3",
  }),

  comments: css({
    gridRow: "span 2",
  }),

  notes: css({
    gridRowStart: 3,
    gridColumnStart: 3,
    display: "flex",
    flexDirection: "column",
  }),

  text_area: css({
    flexGrow: 1,
  }),
});

export default Incident;
