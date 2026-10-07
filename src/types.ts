// Incidents page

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

// Incident page

export interface IncidentResponse {
  id: number;
  created: string;
  updated: string;
  title: string;
  severity: string;
  status: string;
  notes?: string | null;

  alerts: AlertItem[];
  entities: EntityItem[];
}

export interface AlertItem {
  id: number;
  incident_id: number;
  timestamp: string;
  title: string;
  severity: "Informational" | "Low" | "Medium" | "High";
}

export interface EntityItem {
  id: number;
  name: string;
  type: "User" | "Email" | "IP" | "Hostname" | "URL" | "Hash";
}

// Rules page

export interface RuleConfig {
  name: string;
  schedule: string;
  grafana_query: any;
  entities: RuleEntity[];
}

export interface RuleEntity {
  field: string;
  type: string;
}
