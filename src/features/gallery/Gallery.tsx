import { useCallback, useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import {
  Alert,
  Button,
  EmptyState,
  Modal,
  Skeleton,
  useToast,
} from "../../components";
import {
  addMediaToAlbum,
  importFiles,
  indexDirectory,
  listAlbums,
  listMedia,
  pickDirectory,
  pickFiles,
  refreshMetadata,
} from "../../services/catalog";
import type { Album, ImportSummary, Media } from "../../types/media";
import MediaGrid from "./MediaGrid";
import TagEditor from "../tags/TagEditor";
import "../../styles/tags.css";
import "../../styles/gallery.css";

type LoadState =
  | { status: "loading" }
  | { status: "error"; message: string }
  | { status: "ready"; media: Media[] };

export default function Gallery({
  refreshToken = 0,
}: {
  refreshToken?: number;
}) {
  const [state, setState] = useState<LoadState>({ status: "loading" });
  const [importing, setImporting] = useState(false);
  const [importResult, setImportResult] = useState<ImportSummary | null>(null);
  const [albumPicker, setAlbumPicker] = useState<Media[] | null>(null);
  const [albums, setAlbums] = useState<Album[]>([]);
  const [tagFilter, setTagFilter] = useState("");
  const toast = useToast();

  const load = useCallback(async () => {
    try {
      setState({ status: "ready", media: await listMedia() });
    } catch (error) {
      setState({
        status: "error",
        message:
          error instanceof Error ? error.message : "Falha ao listar mídias.",
      });
    }
  }, []);

  const runImport = useCallback(
    async (action: () => Promise<ImportSummary | null>) => {
      try {
        setImporting(true);
        const summary = await action();
        if (!summary) return;
        await load();
        if (summary.errors.length > 0) {
          setImportResult(summary);
        } else {
          toast(
            "success",
            summary.imported > 0
              ? `${summary.imported} arquivo(s) catalogado(s).`
              : "Nenhum arquivo novo: tudo já estava catalogado.",
          );
        }
      } catch (error) {
        toast(
          "error",
          error instanceof Error
            ? `Falha na importação: ${error.message}`
            : "Falha na importação.",
        );
      } finally {
        setImporting(false);
      }
    },
    [load, toast],
  );

  const handleImport = useCallback(
    () =>
      runImport(async () => {
        const paths = await pickFiles();
        if (!paths || paths.length === 0) return null;
        return importFiles(paths);
      }),
    [runImport],
  );

  const handleIndex = useCallback(
    () =>
      runImport(async () => {
        const directory = await pickDirectory();
        if (!directory) return null;
        return indexDirectory(directory);
      }),
    [runImport],
  );

  useEffect(() => {
    let cancelled = false;
    listMedia()
      .then((media) => {
        if (!cancelled) setState({ status: "ready", media });
      })
      .catch((error: unknown) => {
        if (!cancelled) {
          setState({
            status: "error",
            message:
              error instanceof Error
                ? error.message
                : "Falha ao listar mídias.",
          });
        }
      });
    return () => {
      cancelled = true;
    };
  }, [refreshToken]);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    listen("catalog-changed", () => {
      void load();
    })
      .then((stop) => {
        unlisten = stop;
      })
      .catch(() => undefined);
    return () => unlisten?.();
  }, [load]);

  const openAlbumPicker = useCallback(
    async (selected: Media[]) => {
      try {
        setAlbums(await listAlbums());
        setAlbumPicker(selected);
      } catch (error) {
        toast(
          "error",
          error instanceof Error ? error.message : "Falha ao listar álbuns.",
        );
      }
    },
    [toast],
  );

  const importModal = importResult ? (
    <Modal
      title="Resultado da importação"
      onClose={() => setImportResult(null)}
    >
      <p>
        {importResult.imported} importado(s), {importResult.alreadyCataloged}{" "}
        já catalogado(s), {importResult.errors.length} com erro:
      </p>
      <ul className="import-errors">
        {importResult.errors.map((error) => (
          <li key={error.path}>
            <strong>{error.path}</strong> — {error.message}
          </li>
        ))}
      </ul>
    </Modal>
  ) : null;

  const albumModal = albumPicker ? (
    <Modal title="Adicionar a álbum" onClose={() => setAlbumPicker(null)}>
      {albums.length === 0 ? (
        <p>Nenhum álbum criado ainda. Crie um na seção Álbuns.</p>
      ) : (
        <ul className="album-picker">
          {albums.map((album) => (
            <li key={album.id}>
              <button
                type="button"
                className="album-picker__item"
                onClick={() => {
                  void addMediaToAlbum(
                    album.id,
                    albumPicker.map((item) => item.id),
                  )
                    .then(() => {
                      toast(
                        "success",
                        `${albumPicker.length} mídia(s) adicionada(s) a “${album.name}”.`,
                      );
                      setAlbumPicker(null);
                    })
                    .catch((error: unknown) =>
                      toast(
                        "error",
                        error instanceof Error
                          ? error.message
                          : "Falha ao adicionar ao álbum.",
                      ),
                    );
                }}
              >
                <strong>{album.name}</strong>
                <span>{album.mediaCount} mídia(s)</span>
              </button>
            </li>
          ))}
        </ul>
      )}
    </Modal>
  ) : null;

  if (state.status === "loading") {
    return (
      <div className="gallery" aria-busy="true" aria-label="Carregando galeria">
        <div className="gallery__grid">
          {Array.from({ length: 12 }, (_, index) => (
            <div key={index} className="media-card media-card--skeleton">
              <Skeleton height={120} />
              <Skeleton height={14} />
              <Skeleton height={12} />
            </div>
          ))}
        </div>
      </div>
    );
  }

  if (state.status === "error") {
    return (
      <div className="gallery">
        <Alert kind="error">
          Não foi possível carregar a biblioteca: {state.message}
        </Alert>
        <div className="gallery__actions">
          <Button variant="secondary" onClick={() => void load()}>
            Tentar de novo
          </Button>
        </div>
      </div>
    );
  }

  if (state.media.length === 0) {
    return (
      <>
        {importModal}
        <EmptyState
          icon="▦"
          title="Nenhuma mídia catalogada ainda"
          description="Importe arquivos ou indexe uma pasta para começar a montar sua biblioteca. Os originais não são movidos nem alterados."
          action={
            <Button loading={importing} onClick={() => void handleImport()}>
              Importar arquivos
            </Button>
          }
        />
      </>
    );
  }

  return (
    <div className="gallery">
      {importModal}
      {albumModal}
      <MediaGrid
        media={
          tagFilter
            ? state.media.filter((item) => (item.tags ?? []).includes(tagFilter))
            : state.media
        }
        detailActions={(media) => (
          <TagEditor media={media} onChanged={() => void load()} />
        )}
        toolbar={(selected, clearSelection) => (
          <>
            <Button loading={importing} onClick={() => void handleImport()}>
              Importar arquivos
            </Button>
            <Button
              variant="secondary"
              loading={importing}
              onClick={() => void handleIndex()}
            >
              Indexar pasta
            </Button>
            <Button
              variant="ghost"
              disabled={selected.length === 0}
              onClick={() => void openAlbumPicker(selected)}
            >
              Adicionar a álbum
            </Button>
            <select
              className="tag-filter"
              aria-label="Filtrar por tag"
              value={tagFilter}
              onChange={(event) => setTagFilter(event.target.value)}
            >
              <option value="">Todas as tags</option>
              {[...new Set(state.media.flatMap((item) => item.tags ?? []))]
                .sort()
                .map((tag) => (
                  <option key={tag} value={tag}>
                    #{tag}
                  </option>
                ))}
            </select>
            <Button
              variant="ghost"
              loading={importing}
              onClick={() =>
                void runImport(async () => {
                  const summary = await refreshMetadata();
                  await load();
                  toast(
                    "success",
                    `Metadados atualizados em ${summary.imported} arquivo(s).`,
                  );
                  return null;
                })
              }
            >
              Atualizar metadados
            </Button>
            <Button
              variant="ghost"
              disabled={selected.length === 0}
              onClick={clearSelection}
            >
              Limpar seleção
            </Button>
          </>
        )}
      />
    </div>
  );
}
