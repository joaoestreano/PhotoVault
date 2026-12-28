import { useCallback, useEffect, useRef, useState } from "react";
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
  importFiles,
  indexDirectory,
  listMedia,
  pickDirectory,
  pickFiles,
  refreshMetadata,
} from "../../services/catalog";
import type { ImportSummary } from "../../types/media";
import type { Media } from "../../types/media";
import MediaCard from "./MediaCard";
import { formatFileSize } from "./format";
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
  const [selected, setSelected] = useState<Set<number>>(new Set());
  const [detail, setDetail] = useState<Media | null>(null);
  const lastClicked = useRef<number | null>(null);
  const [importing, setImporting] = useState(false);
  const [importResult, setImportResult] = useState<ImportSummary | null>(null);
  const toast = useToast();

  const applyMedia = useCallback((media: Media[]) => {
    setState({ status: "ready", media });
    setSelected(
      (current) =>
        new Set([...current].filter((id) => media.some((m) => m.id === id))),
    );
  }, []);

  const load = useCallback(async () => {
    setState({ status: "loading" });
    try {
      applyMedia(await listMedia());
    } catch (error) {
      setState({
        status: "error",
        message:
          error instanceof Error ? error.message : "Falha ao listar mídias.",
      });
    }
  }, [applyMedia]);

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
        if (!cancelled) applyMedia(media);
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
  }, [applyMedia, refreshToken]);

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

  const handleSelect = useCallback(
    (media: Media, event: React.MouseEvent) => {
      setSelected((current) => {
        const next = new Set(current);
        if (
          event.shiftKey &&
          lastClicked.current !== null &&
          state.status === "ready"
        ) {
          const ids = state.media.map((item) => item.id);
          const from = ids.indexOf(lastClicked.current);
          const to = ids.indexOf(media.id);
          if (from >= 0 && to >= 0) {
            const [start, end] = from < to ? [from, to] : [to, from];
            ids.slice(start, end + 1).forEach((id) => next.add(id));
            return next;
          }
        }
        if (event.ctrlKey || event.metaKey) {
          if (next.has(media.id)) next.delete(media.id);
          else next.add(media.id);
        } else if (next.size === 1 && next.has(media.id)) {
          next.clear();
        } else {
          next.clear();
          next.add(media.id);
        }
        return next;
      });
      lastClicked.current = media.id;
    },
    [state],
  );

  const importModal = importResult ? (
    <Modal
      title="Resultado da importação"
      onClose={() => setImportResult(null)}
    >
      <p>
        {importResult.imported} importado(s), {importResult.alreadyCataloged} já
        catalogado(s), {importResult.errors.length} com erro:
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
      <div className="gallery__toolbar">
        <span>
          {state.media.length} {state.media.length === 1 ? "item" : "itens"}
          {selected.size > 0
            ? ` · ${selected.size} selecionado${selected.size === 1 ? "" : "s"}`
            : ""}
        </span>
        <div className="gallery__actions">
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
            onClick={() =>
              setSelected(new Set(state.media.map((item) => item.id)))
            }
          >
            Selecionar tudo
          </Button>
          <Button
            variant="ghost"
            disabled={selected.size === 0}
            onClick={() => setSelected(new Set())}
          >
            Limpar seleção
          </Button>
        </div>
      </div>

      <div className="gallery__grid" role="listbox" aria-multiselectable="true">
        {state.media.map((media) => (
          <MediaCard
            key={media.id}
            media={media}
            selected={selected.has(media.id)}
            onSelect={handleSelect}
            onOpen={setDetail}
          />
        ))}
      </div>

      {detail ? (
        <Modal title={detail.fileName} onClose={() => setDetail(null)}>
          <dl className="media-detail">
            <div>
              <dt>Caminho</dt>
              <dd>{detail.path}</dd>
            </div>
            <div>
              <dt>Tipo</dt>
              <dd>{detail.mediaType === "video" ? "Vídeo" : "Foto"}</dd>
            </div>
            <div>
              <dt>Tamanho</dt>
              <dd>{formatFileSize(detail.fileSize)}</dd>
            </div>
            {detail.width && detail.height ? (
              <div>
                <dt>Dimensões</dt>
                <dd>
                  {detail.width}×{detail.height}
                </dd>
              </div>
            ) : null}
            {detail.takenAt ? (
              <div>
                <dt>Capturada em</dt>
                <dd>{detail.takenAt}</dd>
              </div>
            ) : null}
            {detail.cameraMake || detail.cameraModel ? (
              <div>
                <dt>Câmera</dt>
                <dd>
                  {[detail.cameraMake, detail.cameraModel]
                    .filter(Boolean)
                    .join(" ")}
                </dd>
              </div>
            ) : null}
            <div>
              <dt>Importada em</dt>
              <dd>{detail.importedAt}</dd>
            </div>
            {detail.missingAt ? (
              <div>
                <dt>Ausente desde</dt>
                <dd>{detail.missingAt}</dd>
              </div>
            ) : null}
          </dl>
        </Modal>
      ) : null}
    </div>
  );
}
