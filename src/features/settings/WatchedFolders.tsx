import { useCallback, useEffect, useState } from "react";
import {
  Alert,
  Button,
  EmptyState,
  LoadingState,
  useToast,
} from "../../components";
import {
  addWatchedDirectory,
  listWatchedDirectories,
  pickDirectory,
  removeWatchedDirectory,
  syncWatchedDirectories,
} from "../../services/catalog";
import type { WatchedDirectory } from "../../types/media";
import "../../styles/settings.css";

export default function WatchedFolders() {
  const [directories, setDirectories] = useState<WatchedDirectory[] | null>(
    null,
  );
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const toast = useToast();

  const load = useCallback(async () => {
    try {
      setDirectories(await listWatchedDirectories());
      setError(null);
    } catch (loadError) {
      setError(
        loadError instanceof Error
          ? loadError.message
          : "Falha ao listar pastas monitoradas.",
      );
    }
  }, []);

  useEffect(() => {
    let cancelled = false;
    listWatchedDirectories()
      .then((items) => {
        if (!cancelled) setDirectories(items);
      })
      .catch((loadError: unknown) => {
        if (!cancelled) {
          setError(
            loadError instanceof Error
              ? loadError.message
              : "Falha ao listar pastas monitoradas.",
          );
        }
      });
    return () => {
      cancelled = true;
    };
  }, []);

  const run = useCallback(
    async (action: () => Promise<string>) => {
      setBusy(true);
      try {
        toast("success", await action());
        await load();
      } catch (actionError) {
        toast(
          "error",
          actionError instanceof Error
            ? actionError.message
            : "Operação falhou.",
        );
      } finally {
        setBusy(false);
      }
    },
    [load, toast],
  );

  const handleAdd = () =>
    run(async () => {
      const directory = await pickDirectory();
      if (!directory) return "Nenhuma pasta selecionada.";
      const summary = await addWatchedDirectory(directory);
      return `Pasta monitorada: ${summary.imported} arquivo(s) catalogado(s), ${summary.markedMissing} ausente(s).`;
    });

  const handleSync = () =>
    run(async () => {
      const summary = await syncWatchedDirectories();
      return `Sincronização concluída: ${summary.imported} novo(s), ${summary.markedMissing} ausente(s), ${summary.errors.length} erro(s).`;
    });

  if (error) {
    return (
      <Alert kind="error">
        Não foi possível carregar as pastas monitoradas: {error}
      </Alert>
    );
  }
  if (directories === null) {
    return <LoadingState message="Carregando pastas monitoradas…" />;
  }

  return (
    <div className="settings">
      <div className="settings__header">
        <div>
          <h2>Pastas monitoradas</h2>
          <p>
            Arquivos novos entram no catálogo automaticamente; removidos são
            marcados como ausentes, sem apagar o registro.
          </p>
        </div>
        <div className="gallery__actions">
          <Button loading={busy} onClick={() => void handleAdd()}>
            Adicionar pasta
          </Button>
          <Button
            variant="secondary"
            loading={busy}
            disabled={directories.length === 0}
            onClick={() => void handleSync()}
          >
            Sincronizar agora
          </Button>
        </div>
      </div>

      {directories.length === 0 ? (
        <EmptyState
          icon="⚙"
          title="Nenhuma pasta monitorada"
          description="Adicione uma pasta para o PhotoVault acompanhar fotos e vídeos novos automaticamente."
        />
      ) : (
        <ul className="watched-list">
          {directories.map((directory) => (
            <li key={directory.id} className="watched-list__item">
              <div>
                <strong>{directory.path}</strong>
                <span>
                  {directory.lastScannedAt
                    ? `Última sincronização: ${directory.lastScannedAt}`
                    : "Ainda não sincronizada"}
                </span>
              </div>
              <Button
                variant="danger"
                disabled={busy}
                onClick={() =>
                  void run(async () => {
                    await removeWatchedDirectory(directory.id);
                    return "Pasta removida do monitoramento. O catálogo foi mantido.";
                  })
                }
              >
                Remover
              </Button>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
