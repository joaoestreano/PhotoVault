import { invoke } from "@tauri-apps/api/core";
import type { Media } from "../types/media";

/** Acesso aos comandos Tauri do catálogo. O frontend nunca acessa
 * arquivos nem banco diretamente. */
export function listMedia(): Promise<Media[]> {
  return invoke<Media[]>("list_media");
}
