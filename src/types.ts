export interface Incident {
  id: number;
  created: string;
  updated: string;
  title: string;
  severity: string;
  status: string;
  alert_count: number;
  entity_count: number;
}
