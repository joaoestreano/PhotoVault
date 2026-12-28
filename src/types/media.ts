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
}

export interface ImportError {
  path: string;
  message: string;
}

export interface ImportSummary {
  imported: number;
  alreadyCataloged: number;
  errors: ImportError[];
}
