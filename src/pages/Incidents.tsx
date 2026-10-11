import React, { useEffect, useState, useMemo } from "react";
import { PluginPage, getBackendSrv } from "@grafana/runtime";
import {
  InteractiveTable,
  Combobox,
  LinkButton,
  Badge,
  BadgeColor,
  Column,
} from "@grafana/ui";
import { ROUTES } from "../constants";
import { prefixRoute } from "utils/routing";
import { Incident, Status, UserResponse, Severity } from "types";
import { getSeverityColor } from "utils/severityColors";
import { formatDate } from "utils/dates";

const BASE_URL = "/api/plugins/sergioferreira-vigilante-app/resources";

const statusOptions = [
  { label: "New", value: Status.New },
  { label: "Investigating", value: Status.Investigating },
  { label: "Closed (False Positive)", value: Status.ClosedFalsePositive },
  { label: "Closed (True Positive)", value: Status.ClosedTruePositive },
];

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

  const columns: Array<Column<Incident>> = useMemo(
    () => [
      {
        id: "id",
        header: "ID",
        cell: (info: any) => info.row.original.id,
        sortType: "number",
      },
      { id: "title", header: "Title", sortType: "string" },
      {
        id: "severity",
        header: "Severity",
        sortType: "string",
        cell: (info: any) => {
          const severity = info.row.original.severity;
          return <Badge color={getSeverityColor(severity)} text={severity} />;
        },
      },
      { id: "alert_count", header: "Alerts", sortType: "number" },
      { id: "entity_count", header: "Entities", sortType: "number" },
      {
        id: "created",
        header: "Created",
        sortType: "string",
        cell: (info: any) => formatDate(info.row.original.created),
      },
      {
        id: "updated",
        header: "Updated",
        sortType: "string",
        cell: (info: any) => formatDate(info.row.original.updated),
      },
      {
        id: "status",
        header: "Status",
        sortType: "string",
        cell: (info: any) => (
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
        sortType: (rowA: any, rowB: any, columnId: string) => {
          const valA = rowA.values[columnId] ?? "";
          const valB = rowB.values[columnId] ?? "";
          return valA.localeCompare(valB);
        },
        cell: (info: any) => (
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
      {
        id: "actions",
        header: "",
        disableSortBy: true,
        cell: (info: any) => (
          <LinkButton
            variant="secondary"
            href={prefixRoute(`${ROUTES.Incidents}/${info.row.original.id}`)}
            icon="angle-right"
            iconPlacement="right"
          >
            View
          </LinkButton>
        ),
      },
    ],
    [users],
  );

  return (
    <PluginPage>
      <InteractiveTable
        columns={columns}
        data={incidents}
        getRowId={(r) => r.id.toString()}
        pageSize={0}
      />
    </PluginPage>
  );
}

export default Incidents;
