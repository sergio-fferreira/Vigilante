import React, { useEffect, useState } from "react";
import { PluginPage, getBackendSrv } from "@grafana/runtime";
import { InteractiveTable } from "@grafana/ui";
import { RuleConfig } from "types";

function Rules() {
  const [rules, setRules] = useState<RuleConfig[]>([]);

  useEffect(() => {
    getBackendSrv()
      .get<{ rules: RuleConfig[] }>(
        "/api/plugins/sergioferreira-vigilante-app/resources/rules",
      )
      .then((response) => setRules(response.rules || []))
      .catch(console.error);
  }, []);

  return (
    <PluginPage>
      <InteractiveTable
        columns={[
          { id: "name", header: "Name" },
          { id: "schedule", header: "Schedule" },
          {
            id: "entities",
            header: "Entities Count",
            cell: (info) =>
              (info.row.original.entities?.length || 0).toString(),
          },
        ]}
        data={rules}
        getRowId={(r) => r.name}
        pageSize={0}
      />
    </PluginPage>
  );
}

export default Rules;
