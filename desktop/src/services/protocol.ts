import { invoke } from "@tauri-apps/api/core";

export async function getProtocolVersion(): Promise<number> {
  return invoke<number>("get_protocol_version");
}
