import React, { useEffect, useState, useMemo, useCallback } from "react";
import { PluginPage } from "@grafana/runtime";
import {
  InteractiveTable,
  Combobox,
  MultiCombobox,
  LinkButton,
  Badge,
  Column,
  Input,
  Button,
  useStyles2,
} from "@grafana/ui";
import { css } from "@emotion/css";
import { GrafanaTheme2 } from "@grafana/data";

import { ROUTES } from "../constants";
import { prefixRoute } from "utils/routing";
import { Incident, IncidentFilters, Status } from "types";
import { getSeverityColor } from "utils/severityColors";
import { formatDate } from "utils/dates";

import {
  getIncidents,
  updateIncidentStatus,
  updateIncidentOwner,
} from "../services/incidentService";

import { useUsers } from "../hooks/useUsers";

const SEVERITY_OPTIONS = [
  { label: "High", value: "High" },
  { label: "Medium", value: "Medium" },
  { label: "Low", value: "Low" },
  { label: "Informational", value: "Informational" },
];

const STATUS_OPTIONS: Array<{ label: string; value: Status }> = [
  { label: "New", value: Status.New },
  { label: "Investigating", value: Status.Investigating },
  {
    label: "Closed False Positive",
    value: Status.ClosedFalsePositive,
  },
  {
    label: "Closed True Positive",
    value: Status.ClosedTruePositive,
  },
];

const EMPTY_FILTERS: IncidentFilters = {
  title: [],
  severity: [],
  status: [],
  owner: [],
};

function Incidents() {
  const [incidents, setIncidents] = useState<Incident[]>([]);
  const { ownerOptions = [] } = useUsers();
  const styles = useStyles2(getStyles);

  const [filters, setFilters] = useState<IncidentFilters>({
    ...EMPTY_FILTERS,
  });

  const [appliedFilters, setAppliedFilters] = useState<IncidentFilters>({
    ...EMPTY_FILTERS,
  });

  const [titleInput, setTitleInput] = useState("");

  const stableOwnerOptions = useMemo(() => {
    return ownerOptions;
  }, [JSON.stringify(ownerOptions)]);

  useEffect(() => {
    let cancelled = false;

    getIncidents(appliedFilters).then((data) => {
      if (!cancelled) {
        setIncidents(data);
      }
    });

    return () => {
      cancelled = true;
    };
  }, [appliedFilters]);

  const updateFilter = useCallback(
    (key: keyof IncidentFilters, value: string[]) => {
      setFilters((prev) => ({
        ...prev,
        [key]: value,
      }));
    },
    [],
  );

  const handleTitleChange = useCallback(
    (value: string) => {
      setTitleInput(value);
      updateFilter("title", value.trim() ? [value.trim()] : []);
    },
    [updateFilter],
  );

  const handleApplyFilters = useCallback(() => {
    setAppliedFilters({ ...filters });
  }, [filters]);

  const clearFilters = useCallback(() => {
    setTitleInput("");
    setFilters({ ...EMPTY_FILTERS });
    setAppliedFilters({ ...EMPTY_FILTERS });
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

  const ownerFilterOptions = useMemo(
    () => [...stableOwnerOptions, { label: "Unassigned", value: "" }],
    [stableOwnerOptions],
  );

  const columns: Array<Column<Incident>> = useMemo(
    () => [
      {
        id: "id",
        header: "ID",
        cell: (info: any) => info.row.original.id,
        sortType: "number",
      },
      {
        id: "title",
        header: "Title",
        sortType: "string",
      },
      {
        id: "severity",
        header: "Severity",
        sortType: "string",
        cell: (info: any) => {
          const severity = info.row.original.severity;

          return <Badge color={getSeverityColor(severity)} text={severity} />;
        },
      },
      {
        id: "alert_count",
        header: "Alerts",
        sortType: "number",
      },
      {
        id: "entity_count",
        header: "Entities",
        sortType: "number",
      },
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
                handleStatusChange(info.row.original.id, option.value);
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

  const pageNav = {
    text: "Incidents",
  };

  const actions = (
    <div className={styles.headerActions}>
      <Button variant="primary" fill="text" onClick={clearFilters}>
        Clear filters
      </Button>

      <Input
        placeholder="Filter by title"
        value={titleInput}
        onChange={(e) => handleTitleChange(e.currentTarget.value)}
        onKeyDown={(e) => {
          if (e.key === "Enter") {
            handleApplyFilters();
          }
        }}
        width={22}
      />

      <MultiCombobox
        placeholder="Severity"
        options={SEVERITY_OPTIONS}
        value={SEVERITY_OPTIONS.filter((option) =>
          filters.severity?.includes(option.value),
        )}
        onChange={(options) =>
          updateFilter(
            "severity",
            options
              .map((option) => option.value)
              .filter((value): value is string => value !== undefined),
          )
        }
        width={18}
      />

      <MultiCombobox
        placeholder="Status"
        options={STATUS_OPTIONS}
        value={STATUS_OPTIONS.filter((option) =>
          filters.status?.includes(option.value),
        )}
        onChange={(options) =>
          updateFilter(
            "status",
            options
              .map((option) => option.value)
              .filter((value): value is Status => value !== undefined),
          )
        }
        width={18}
      />

      <MultiCombobox
        placeholder="Owner"
        options={ownerFilterOptions}
        value={ownerFilterOptions.filter((option) =>
          filters.owner?.includes(option.value),
        )}
        onChange={(options) =>
          updateFilter(
            "owner",
            options.map((option) => option.value ?? ""),
          )
        }
        width={18}
      />

      <Button
        variant="primary"
        onClick={handleApplyFilters}
        icon="sync"
        iconPlacement="right"
      >
        Update
      </Button>
    </div>
  );

  return (
    <PluginPage pageNav={pageNav} actions={actions}>
      <div className={styles.tableWrapper}>
        <InteractiveTable
          columns={columns}
          data={incidents}
          getRowId={(r) => r.id.toString()}
          pageSize={0}
        />
      </div>
    </PluginPage>
  );
}

export default Incidents;

const getStyles = (theme: GrafanaTheme2) => ({
  headerActions: css({
    display: "flex",
    alignItems: "center",
    justifyContent: "flex-end",
    gap: theme.spacing(1),
    flexWrap: "wrap",
  }),

  tableWrapper: css({
    marginTop: theme.spacing(2),
    width: "100%",
  }),
});
