import { getBackendSrv } from "@grafana/runtime";
import { BASE_URL } from "../constants";
import { UserResponse } from "types";

export async function getUsers(): Promise<UserResponse[]> {
  return getBackendSrv().get<UserResponse[]>(`${BASE_URL}/users`);
}
