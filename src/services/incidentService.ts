import { getBackendSrv } from "@grafana/runtime";
import { BASE_URL } from "../constants";
import {
  CommentItem,
  Incident,
  IncidentFilters,
  IncidentResponse,
  Status,
} from "types";

export async function getIncidents(filters?: IncidentFilters) {
  const params: Record<string, string> = {};

  if (filters?.title?.length) {
    params.title = filters.title.join(",");
  }

  if (filters?.severity?.length) {
    params.severity = filters.severity.join(",");
  }

  if (filters?.status?.length) {
    params.status = filters.status.join(",");
  }

  if (filters?.owner?.length) {
    const owners = filters.owner;

    params.owner = owners.includes("")
      ? owners.filter((owner) => owner !== "").join(",") + ","
      : owners.join(",");
  }

  const res = await getBackendSrv().get<{ incidents: Incident[] }>(
    `${BASE_URL}/incidents`,
    params,
  );

  return res.incidents;
}

export async function getIncidentById(id: string): Promise<IncidentResponse> {
  return getBackendSrv().get<IncidentResponse>(`${BASE_URL}/incidents/${id}`);
}

export async function updateIncidentStatus(
  incidentId: number,
  newStatus: Status,
) {
  return getBackendSrv().patch(`${BASE_URL}/incidents/${incidentId}/status`, {
    new_status: newStatus,
  });
}

export async function updateIncidentOwner(
  incidentId: number,
  newOwner: string | null,
) {
  return getBackendSrv().patch(`${BASE_URL}/incidents/${incidentId}/owner`, {
    new_owner: newOwner,
  });
}

export async function addComment(incidentId: number, comment: string) {
  return getBackendSrv().post<CommentItem>(
    `${BASE_URL}/incidents/${incidentId}/comment`,
    {
      comment: comment,
    },
  );
}

export async function addNote(incidentId: number, notes: string) {
  getBackendSrv().patch(`${BASE_URL}/incidents/${incidentId}/notes`, {
    notes: notes,
  });
}
