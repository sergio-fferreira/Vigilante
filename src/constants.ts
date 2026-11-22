import pluginJson from "./plugin.json";
import { Severity, Status } from "types";

export const PLUGIN_ID = pluginJson.id;
export const PLUGIN_BASE_URL = `/a/${pluginJson.id}`;

export enum ROUTES {
  Incidents = "incidents",
  Rules = "rules",
}

export const BASE_URL = "/api/plugins/sergioferreira-vigilante-app/resources";

export const SEVERITY_OPTIONS = [
  { label: "High", value: Severity.High },
  { label: "Medium", value: Severity.Medium },
  { label: "Low", value: Severity.Low },
  { label: "Informational", value: Severity.Informational },
];

export const STATUS_OPTIONS = [
  { label: "New", value: Status.New },
  { label: "Investigating", value: Status.Investigating },
  { label: "Closed (False Positive)", value: Status.ClosedFalsePositive },
  { label: "Closed (True Positive)", value: Status.ClosedTruePositive },
];
