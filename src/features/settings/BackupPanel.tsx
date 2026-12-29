import { useState } from "react";
import { Button, Modal, useToast } from "../../components";
import {
  exportBackup,
  pickBackupDestination,
  pickBackupFile,
  restoreBackup,
} from "../../services/catalog";
import { errorMessage } from "../../services/errors";
import { formatFileSize } from "../gallery/format";

/** Backup e restauração do catálogo (PV-029). */
export default function BackupPanel() {
  const [busy, setBusy] = useState(false);
  const [restorePath, setRestorePath] = useState<string | null>(null);
  const toast = useToast();

  const handleExport = async () => {
    try {
      const destination = await pickBackupDestination();
      if (!destination) return;
      setBusy(true);
      const info = await exportBackup(destination);
      toast(
        "success",
        `Backup criado (${formatFileSize(info.databaseBytes)} de catálogo). Guarde o arquivo .pvbackup em local seguro.`,
      );
    } catch (error) {
      toast("error", errorMessage(error, "Falha ao criar o backup."));
    } finally {
      setBusy(false);
    }
  };

  const handlePickRestore = async () => {
    try {
      const path = await pickBackupFile();
      if (path) setRestorePath(path);
    } catch (error) {
      toast("error", errorMessage(error, "Falha ao escolher o backup."));
    }
  };

  const handleRestore = async () => {
    if (!restorePath) return;
    try {
      setBusy(true);
      const info = await restoreBackup(restorePath);
      setRestorePath(null);
      toast(
        "success",
        `Catálogo restaurado do backup de ${info.backup.createdAt}. Um backup de segurança do estado anterior foi mantido no aplicativo.`,
      );
    } catch (error) {
      toast("error", errorMessage(error, "Falha ao restaurar o backup."));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="settings backup-panel">
      <div className="settings__header">
        <div>
          <h2>Backup do catálogo</h2>
          <p>
            O arquivo <strong>.pvbackup</strong> guarda o catálogo completo —
            registros, álbuns, tags, favoritos e pastas monitoradas — com
            verificação de integridade (SHA-256). Ele <strong>não</strong>{" "}
            copia suas fotos e vídeos: ao restaurar em outro computador, os
            arquivos precisam existir nos mesmos caminhos, senão aparecem
            como ausentes.
          </p>
        </div>
        <div className="gallery__actions">
          <Button loading={busy} onClick={() => void handleExport()}>
            Criar backup
          </Button>
          <Button
            variant="secondary"
            loading={busy}
            onClick={() => void handlePickRestore()}
          >
            Restaurar backup
          </Button>
        </div>
      </div>

      {restorePath ? (
        <Modal
          title="Restaurar este backup?"
          onClose={() => setRestorePath(null)}
        >
          <p>
            O catálogo atual será <strong>substituído</strong> pelo conteúdo
            de:
          </p>
          <p>
            <strong>{restorePath}</strong>
          </p>
          <p>
            Antes da troca, o PhotoVault grava automaticamente um backup de
            segurança do estado atual. Suas fotos e vídeos originais não são
            alterados.
          </p>
          <div className="gallery__actions">
            <Button variant="ghost" onClick={() => setRestorePath(null)}>
              Cancelar
            </Button>
            <Button
              variant="danger"
              loading={busy}
              onClick={() => void handleRestore()}
            >
              Substituir catálogo
            </Button>
          </div>
        </Modal>
      ) : null}
    </div>
  );
}
