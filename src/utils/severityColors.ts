import { BadgeColor } from "@grafana/ui";
import { Severity } from "types";

export function getSeverityColor(severity: Severity): BadgeColor {
  switch (severity) {
    case Severity.Low:
      return "green";
    case Severity.Medium:
      return "orange";
    case Severity.High:
      return "red";
    case Severity.Informational:
    default:
      return "darkgrey";
  }
}
