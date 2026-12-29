/** Contrato de mídia com os comandos Tauri (espelha MediaDto no Rust). */
export interface Media {
  id: number;
  path: string;
  fileName: string;
  mediaType: "photo" | "video";
  fileSize: number;
  width: number | null;
  height: number | null;
  durationMs: number | null;
  takenAt: string | null;
  importedAt: string;
  hash: string | null;
  missingAt: string | null;
  cameraMake?: string | null;
  cameraModel?: string | null;
  tags: string[];
  isFavorite: boolean;
}

export interface ImportError {
  path: string;
  message: string;
}

export interface ImportSummary {
  imported: number;
  alreadyCataloged: number;
  markedMissing: number;
  errors: ImportError[];
}

export interface WatchedDirectory {
  id: number;
  path: string;
  createdAt: string;
  lastScannedAt: string | null;
}

export interface DuplicateGroup {
  hash: string;
  media: Media[];
}

export interface DuplicatesResult {
  groups: DuplicateGroup[];
  errors: ImportError[];
}

export interface Album {
  id: number;
  name: string;
  description: string | null;
  coverMediaId: number | null;
  createdAt: string;
  updatedAt: string;
  mediaCount: number;
}

export interface Tag {
  id: number;
  name: string;
  createdAt: string;
  mediaCount: number;
}

export interface MediaFilter {
  query: string | null;
  mediaType: "photo" | "video" | null;
  dateFrom: string | null;
  dateTo: string | null;
  tag: string | null;
  camera: string | null;
  favoritesOnly: boolean;
  missingOnly: boolean;
}

export interface MediaPage {
  items: Media[];
  total: number;
  limit: number;
  offset: number;
}

export interface BackupInfo {
  path: string;
  createdAt: string;
  schemaVersion: number;
  databaseBytes: number;
  sha256: string;
}

export interface RestoreInfo {
  backup: BackupInfo;
  safetyBackupPath: string;
}
