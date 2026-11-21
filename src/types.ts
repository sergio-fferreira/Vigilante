export enum Severity {
  Informational = "Informational",
  Low = "Low",
  Medium = "Medium",
  High = "High",
}

export enum Status {
  New = "New",
  Investigating = "Investigating",
  ClosedFalsePositive = "ClosedFalsePositive",
  ClosedTruePositive = "ClosedTruePositive",
}

export enum EntityType {
  User = "User",
  Email = "Email",
  IP = "IP",
  Hostname = "Hostname",
  URL = "URL",
  Hash = "Hash",
}

// Incidents page

export interface IncidentFilters {
  title?: string[];
  severity?: string[];
  status?: string[];
  owner?: string[];
}

export interface Incident {
  id: number;
  created: string;
  updated: string;
  title: string;
  severity: Severity;
  status: Status;
  owner: string | null;
  alert_count: number;
  entity_count: number;
}

export interface UserResponse {
  login: string;
  name: string;
}

// Incident page

export interface IncidentResponse {
  id: number;
  created: string;
  updated: string;
  title: string;
  severity: Severity;
  status: Status;
  owner: string | null;

  alerts: AlertItem[];
  entities: EntityItem[];

  comments: CommentItem[];
  notes: string | null;
}

export interface AlertItem {
  id: number;
  incident_id: number;
  timestamp: string;
  title: string;
  severity: Severity;
}

export interface EntityItem {
  id: number;
  name: string;
  type: EntityType;
}

export interface CommentItem {
  created: string;
  body: string;
  user: string | null;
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
  type: EntityType;
}
