import React, { useEffect, useState } from "react";
import { PluginPage, getBackendSrv } from "@grafana/runtime";
import { InteractiveTable, TextLink, Combobox } from "@grafana/ui";
import { ROUTES } from "../constants";
import { prefixRoute } from "utils/routing";
import { Incident, Status, UserResponse } from "types";

const BASE_URL = "/api/plugins/sergioferreira-vigilante-app/resources";

function Incidents() {
  const [incidents, setIncidents] = useState<Incident[]>([]);
  const [users, setUsers] = useState<UserResponse[]>([]);

  useEffect(() => {
    getBackendSrv()
      .get<{ incidents: Incident[] }>(`${BASE_URL}/incidents`)
      .then((res) => setIncidents(res.incidents));

    getBackendSrv().get<UserResponse[]>(`${BASE_URL}/users`).then(setUsers);
  }, []);

  const handleOwnerChange = async (
    incidentId: number,
    newOwner: string | null,
  ) => {
    await getBackendSrv().patch(`${BASE_URL}/incidents/${incidentId}/owner`, {
      new_owner: newOwner,
    });

    setIncidents((prev) =>
      prev.map((inc) =>
        inc.id === incidentId ? { ...inc, owner: newOwner } : inc,
      ),
    );
  };

  const handleStatusChange = async (incidentId: number, newStatus: Status) => {
    await getBackendSrv().patch(`${BASE_URL}/incidents/${incidentId}/status`, {
      new_status: newStatus,
    });

    setIncidents((prev) =>
      prev.map((inc) =>
        inc.id === incidentId ? { ...inc, status: newStatus } : inc,
      ),
    );
  };

  const ownerOptions = users.map((u) => ({
    label: u.name ? `${u.name} (${u.login})` : u.login,
    value: u.login,
  }));

  const statusOptions = [
    { label: "New", value: Status.New },
    { label: "Investigating", value: Status.Investigating },
    { label: "Closed (False Positive)", value: Status.ClosedFalsePositive },
    { label: "Closed (True Positive)", value: Status.ClosedTruePositive },
  ];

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
          { id: "alert_count", header: "Alerts" },
          { id: "entity_count", header: "Entities" },
          {
            id: "created",
            header: "Created",
            cell: (info) => formatDate(info.row.original.created),
          },
          {
            id: "updated",
            header: "Updated",
            cell: (info) => formatDate(info.row.original.updated),
          },
          {
            id: "status",
            header: "Status",
            cell: (info) => (
              <Combobox
                options={statusOptions}
                value={info.row.original.status}
                onChange={(option) => {
                  if (option?.value) {
                    handleStatusChange(
                      info.row.original.id,
                      option.value as Status,
                    );
                  }
                }}
              />
            ),
          },
          {
            id: "owner",
            header: "Owner",
            cell: (info) => (
              <Combobox
                options={ownerOptions}
                value={info.row.original.owner ?? ""}
                placeholder="Unassigned"
                isClearable
                onChange={(option) =>
                  handleOwnerChange(
                    info.row.original.id,
                    option?.value ? option.value : null,
                  )
                }
              />
            ),
          },
        ]}
        data={incidents}
        getRowId={(r) => r.id.toString()}
        pageSize={0}
      />
    </PluginPage>
  );
}

const formatDate = (dateString: string) => {
  if (!dateString) return "-";
  return new Date(dateString).toLocaleString(undefined, {
    year: "numeric",
    month: "short",
    day: "numeric",
    hour: "2-digit",
    minute: "2-digit",
  });
};

export default Incidents;
