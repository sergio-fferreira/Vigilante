export interface IncidentInfo {
  id: number;
  severity: Severity;
  title: string;
}

export enum Severity {
  Low,
  Medium,
  High,
}
