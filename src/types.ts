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
  incident: IncidentData;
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

export interface IncidentData {
  id: number;
  created: string;
  updated: string;
  title: string;
  severity: string;
  status: string;
  notes?: string | null;
}
