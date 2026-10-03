import React, { useEffect, useState } from "react";
import { PluginPage, getBackendSrv } from "@grafana/runtime";
import { InteractiveTable, TextLink } from "@grafana/ui";
import { ROUTES } from "../constants";
import { prefixRoute } from "utils/routing";
import { Incident } from "types";

function Incidents() {
  const [incidents, setIncidents] = useState<Incident[]>([]);

  useEffect(() => {
    getBackendSrv()
      .get<{ incidents: Incident[] }>(
        "/api/plugins/sergioferreira-vigilante-app/resources/incidents",
      )
      .then((response) => setIncidents(response.incidents || []))
      .catch(console.error);
  }, []);

  return (
    <PluginPage>
      <InteractiveTable
        columns={[
          {
            id: "id",
            header: "ID",
            cell: (info) => (
              <TextLink
                href={prefixRoute(
                  `${ROUTES.Incidents}/${info.row.original.id}`,
                )}
              >
                {info.row.original.id}
              </TextLink>
            ),
          },
          { id: "title", header: "Title" },
          { id: "severity", header: "Severity" },
          { id: "status", header: "Status" },
          { id: "alert_count", header: "Alerts" },
          { id: "entity_count", header: "Entities" },
          { id: "created", header: "Created" },
          { id: "updated", header: "Updated" },
        ]}
        data={incidents}
        getRowId={(r) => r.id.toString()}
        pageSize={0}
      />
    </PluginPage>
  );
}

export default Incidents;
