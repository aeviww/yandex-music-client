import { invoke, isTauri } from "@tauri-apps/api/core";

export async function networkFetch(
  url: string,
  reason: string,
  init?: RequestInit,
) {
  if (isTauri()) await invoke("network_access", { url, reason });
  return fetch(url, { ...init, redirect: "error" });
}
