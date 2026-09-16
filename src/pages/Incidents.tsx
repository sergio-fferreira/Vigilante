import React from "react";
import { PluginPage } from "@grafana/runtime";
import { InteractiveTable, TextLink } from "@grafana/ui";
import { IncidentInfo, Severity } from "types";
import { ROUTES } from "../constants";
import { prefixRoute } from "utils/routing";

function Incidents() {
  const incidents: IncidentInfo[] = [
    {
      id: 0,
      severity: Severity.High,
      title: "Brute Force",
    },
    {
      id: 1,
      severity: Severity.Low,
      title: "Port Scanning",
    },
  ];

  return (
    <PluginPage>
      <InteractiveTable
        columns={[
          {
            id: "id",
            header: "ID",
            cell: (info) => {
              const id = info.row.original.id;

              return (
                <TextLink href={prefixRoute(`${ROUTES.Incidents}/${id}`)}>
                  {id}
                </TextLink>
              );
            },
          },
          {
            id: "severity",
            header: "Severity",
          },
          {
            id: "title",
            header: "Title",
          },
        ]}
        data={incidents}
        getRowId={(r) => r.id.toString()}
        pageSize={0}
      />
    </PluginPage>
  );
}

export default Incidents;
