import { errorMessage } from "../../services/errors";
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
  addMediaToAlbum,
  importFiles,
  indexDirectory,
  listAlbums,
  listTags,
  pickDirectory,
  pickFiles,
  refreshMetadata,
  searchMediaPage,
} from "../../services/catalog";
import type {
  Album,
  ImportSummary,
  Media,
  MediaFilter,
} from "../../types/media";
import MediaGrid from "./MediaGrid";
import { useDebouncedValue } from "../../hooks/useDebouncedValue";
import TagEditor from "../tags/TagEditor";
import "../../styles/tags.css";
import "../../styles/gallery.css";

type LoadState =
  | { status: "loading" }
  | { status: "error"; message: string }
  | { status: "ready"; media: Media[]; total: number };

const PAGE_SIZE = 120;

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
  const [filter, setFilter] = useState<MediaFilter>({
    query: null,
    mediaType: null,
    dateFrom: null,
    dateTo: null,
    tag: null,
    camera: null,
    favoritesOnly: false,
    missingOnly: false,
  });
  const debouncedFilter = useDebouncedValue(filter, 250);
  const [allTags, setAllTags] = useState<string[]>([]);
  const [loadingMore, setLoadingMore] = useState(false);
  const filtersActive =
    Boolean(
      filter.query ||
      filter.mediaType ||
      filter.dateFrom ||
      filter.dateTo ||
      filter.tag ||
      filter.camera,
    ) ||
    filter.favoritesOnly ||
    filter.missingOnly;
  const toast = useToast();
  // Guarda de sequência: resposta lenta de um filtro antigo nunca
  // sobrescreve o resultado do filtro atual.
  const loadSequence = useRef(0);

  const load = useCallback(async () => {
    const sequence = ++loadSequence.current;
    try {
      // PV-028: primeira página + lista de tags, sem baixar o catálogo todo.
      const [page, tags] = await Promise.all([
        searchMediaPage(debouncedFilter, PAGE_SIZE, 0),
        listTags(),
      ]);
      if (sequence !== loadSequence.current) return;
      setAllTags(tags.map((tag) => tag.name).sort());
      setState({ status: "ready", media: page.items, total: page.total });
    } catch (error) {
      if (sequence !== loadSequence.current) return;
      setState({
        status: "error",
        message: errorMessage(error, "Falha ao listar mídias."),
      });
    }
  }, [debouncedFilter]);

  const loadMore = useCallback(async () => {
    if (state.status !== "ready" || loadingMore) return;
    const sequence = loadSequence.current;
    try {
      setLoadingMore(true);
      const page = await searchMediaPage(
        debouncedFilter,
        PAGE_SIZE,
        state.media.length,
      );
      if (sequence !== loadSequence.current) return;
      setState((current) => {
        if (current.status !== "ready") return current;
        const known = new Set(current.media.map((item) => item.id));
        return {
          status: "ready",
          total: page.total,
          media: [
            ...current.media,
            ...page.items.filter((item) => !known.has(item.id)),
          ],
        };
      });
    } catch (error) {
      toast("error", errorMessage(error, "Falha ao carregar mais mídias."));
    } finally {
      setLoadingMore(false);
    }
  }, [debouncedFilter, loadingMore, state, toast]);

  useEffect(() => {
    const timer = window.setTimeout(() => void load(), 0);
    return () => window.clearTimeout(timer);
  }, [load, refreshToken]);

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
          `Falha na importação: ${errorMessage(error, "tente novamente.")}`,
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
        toast("error", errorMessage(error, "Falha ao listar álbuns."));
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
                        errorMessage(error, "Falha ao adicionar ao álbum."),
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

  if (state.media.length === 0 && !filtersActive) {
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
      <div className="filter-bar" role="search">
        <input
          className="pv-input filter-bar__query"
          type="search"
          placeholder="Pesquisar por nome ou caminho…"
          aria-label="Pesquisar por nome"
          value={filter.query ?? ""}
          onChange={(event) =>
            setFilter((current) => ({
              ...current,
              query: event.target.value || null,
            }))
          }
        />
        <select
          className="tag-filter"
          aria-label="Tipo de mídia"
          value={filter.mediaType ?? ""}
          onChange={(event) =>
            setFilter((current) => ({
              ...current,
              mediaType:
                event.target.value === "photo" || event.target.value === "video"
                  ? event.target.value
                  : null,
            }))
          }
        >
          <option value="">Fotos e vídeos</option>
          <option value="photo">Só fotos</option>
          <option value="video">Só vídeos</option>
        </select>
        <label className="filter-bar__date">
          De
          <input
            className="pv-input"
            type="date"
            value={filter.dateFrom ?? ""}
            onChange={(event) =>
              setFilter((current) => ({
                ...current,
                dateFrom: event.target.value || null,
              }))
            }
          />
        </label>
        <label className="filter-bar__date">
          Até
          <input
            className="pv-input"
            type="date"
            value={filter.dateTo ?? ""}
            onChange={(event) =>
              setFilter((current) => ({
                ...current,
                dateTo: event.target.value || null,
              }))
            }
          />
        </label>
        <select
          className="tag-filter"
          aria-label="Filtrar por tag"
          value={filter.tag ?? ""}
          onChange={(event) =>
            setFilter((current) => ({
              ...current,
              tag: event.target.value || null,
            }))
          }
        >
          <option value="">Todas as tags</option>
          {allTags.map((tag) => (
            <option key={tag} value={tag}>
              #{tag}
            </option>
          ))}
        </select>
        <input
          className="pv-input"
          type="search"
          placeholder="Câmera (ex.: Canon)"
          aria-label="Filtrar por câmera"
          value={filter.camera ?? ""}
          onChange={(event) =>
            setFilter((current) => ({
              ...current,
              camera: event.target.value || null,
            }))
          }
        />
        <label className="filter-bar__check">
          <input
            type="checkbox"
            checked={filter.favoritesOnly}
            onChange={(event) =>
              setFilter((current) => ({
                ...current,
                favoritesOnly: event.target.checked,
              }))
            }
          />
          Favoritos
        </label>
        <label className="filter-bar__check">
          <input
            type="checkbox"
            checked={filter.missingOnly}
            onChange={(event) =>
              setFilter((current) => ({
                ...current,
                missingOnly: event.target.checked,
              }))
            }
          />
          Ausentes
        </label>
        {filtersActive ? (
          <Button
            variant="ghost"
            onClick={() =>
              setFilter({
                query: null,
                mediaType: null,
                dateFrom: null,
                dateTo: null,
                tag: null,
                camera: null,
                favoritesOnly: false,
                missingOnly: false,
              })
            }
          >
            Limpar filtros
          </Button>
        ) : null}
      </div>
      {state.media.length === 0 ? (
        <EmptyState
          icon="⌕"
          title="Nenhum resultado para esses filtros"
          description="Ajuste ou limpe os filtros para ver mais mídias."
        />
      ) : (
        <MediaGrid
          media={state.media}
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
      )}
      {state.media.length < state.total ? (
        <div className="gallery__load-more">
          <span>
            Mostrando {state.media.length} de {state.total} itens
          </span>
          <Button
            variant="secondary"
            loading={loadingMore}
            onClick={() => void loadMore()}
          >
            Carregar mais
          </Button>
        </div>
      ) : null}
    </div>
  );
}
