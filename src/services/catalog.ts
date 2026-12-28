import { invoke } from "@tauri-apps/api/core";
import type { Media } from "../types/media";

/** Acesso aos comandos Tauri do catálogo. O frontend nunca acessa
 * arquivos nem banco diretamente. */
export function listMedia(): Promise<Media[]> {
  return invoke<Media[]>("list_media");
}

import { open } from "@tauri-apps/plugin-dialog";
import type { ImportSummary } from "../types/media";

export const PHOTO_EXTENSIONS = ["jpg", "jpeg", "png", "gif", "webp", "bmp"];
export const VIDEO_EXTENSIONS = ["mp4", "mov", "mkv", "webm", "avi", "m4v"];

/** Abre o seletor nativo de arquivos (PV-014). `null` = cancelado. */
export async function pickFiles(): Promise<string[] | null> {
  const selected = await open({
    multiple: true,
    title: "Importar fotos e vídeos",
    filters: [
      {
        name: "Fotos e vídeos",
        extensions: [...PHOTO_EXTENSIONS, ...VIDEO_EXTENSIONS],
      },
    ],
  });
  if (selected === null) return null;
  return Array.isArray(selected) ? selected : [selected];
}

export function importFiles(paths: string[]): Promise<ImportSummary> {
  return invoke<ImportSummary>("import_files", { paths });
}

/** Abre o seletor nativo de pasta (PV-015). `null` = cancelado. */
export async function pickDirectory(): Promise<string | null> {
  const selected = await open({
    directory: true,
    multiple: false,
    title: "Indexar pasta",
  });
  return typeof selected === "string" ? selected : null;
}

export function indexDirectory(path: string): Promise<ImportSummary> {
  return invoke<ImportSummary>("index_directory", { path });
}

import type { WatchedDirectory } from "../types/media";

export function listWatchedDirectories(): Promise<WatchedDirectory[]> {
  return invoke<WatchedDirectory[]>("list_watched_directories");
}

export function addWatchedDirectory(path: string): Promise<ImportSummary> {
  return invoke<ImportSummary>("add_watched_directory", { path });
}

export function removeWatchedDirectory(id: number): Promise<void> {
  return invoke<void>("remove_watched_directory", { id });
}

export function syncWatchedDirectories(): Promise<ImportSummary> {
  return invoke<ImportSummary>("sync_watched_directories");
}

import type { DuplicatesResult } from "../types/media";

export function findDuplicates(): Promise<DuplicatesResult> {
  return invoke<DuplicatesResult>("find_duplicates");
}

export function refreshMetadata(): Promise<ImportSummary> {
  return invoke<ImportSummary>("refresh_metadata");
}
