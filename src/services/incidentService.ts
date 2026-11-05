import { getBackendSrv } from "@grafana/runtime";
import { BASE_URL } from "../constants";
import { CommentItem, Incident, IncidentResponse, Status } from "types";

export async function getIncidents(): Promise<Incident[]> {
  const res = await getBackendSrv().get<{ incidents: Incident[] }>(
    `${BASE_URL}/incidents`,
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
