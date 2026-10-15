import React, { useEffect, useState, useMemo, useCallback } from "react";
import { PluginPage } from "@grafana/runtime";
import {
  InteractiveTable,
  Combobox,
  LinkButton,
  Badge,
  Column,
} from "@grafana/ui";
import { ROUTES } from "../constants";
import { prefixRoute } from "utils/routing";
import { Incident, Status } from "types";
import { getSeverityColor } from "utils/severityColors";
import { formatDate } from "utils/dates";
import { STATUS_OPTIONS } from "../constants";
import {
  getIncidents,
  updateIncidentStatus,
  updateIncidentOwner,
} from "../services/incidentService";
import { useUsers } from "../hooks/useUsers";

function Incidents() {
  const [incidents, setIncidents] = useState<Incident[]>([]);
  const { ownerOptions = [] } = useUsers();

  // Stabilize ownerOptions reference to prevent breaking columns useMemo
  const stableOwnerOptions = useMemo(() => {
    return ownerOptions;
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [JSON.stringify(ownerOptions)]);

  useEffect(() => {
    getIncidents().then(setIncidents);
  }, []);

  const handleOwnerChange = useCallback(
    async (incidentId: number, newOwner: string | null) => {
      await updateIncidentOwner(incidentId, newOwner);
      setIncidents((prev) =>
        prev.map((inc) =>
          inc.id === incidentId ? { ...inc, owner: newOwner } : inc,
        ),
      );
    },
    [],
  );

  const handleStatusChange = useCallback(
    async (incidentId: number, newStatus: Status) => {
      await updateIncidentStatus(incidentId, newStatus);
      setIncidents((prev) =>
        prev.map((inc) =>
          inc.id === incidentId ? { ...inc, status: newStatus } : inc,
        ),
      );
    },
    [],
  );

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
            options={STATUS_OPTIONS}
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
            options={stableOwnerOptions}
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
    [stableOwnerOptions, handleOwnerChange, handleStatusChange],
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
