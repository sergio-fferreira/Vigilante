import { useEffect, useState } from "react";
import { UserResponse } from "types";
import { getUsers } from "../services/ownerService";

export function useUsers() {
  const [users, setUsers] = useState<UserResponse[]>([]);

  useEffect(() => {
    getUsers().then(setUsers);
  }, []);

  const ownerOptions = users.map((u) => ({
    label: u.name ? `${u.name} (${u.login})` : u.login,
    value: u.login,
  }));

  return { users, ownerOptions };
}
