import { useCallback, useEffect, useState } from "react";
import {
  Alert,
  Button,
  EmptyState,
  LoadingState,
  Modal,
  TextField,
  useToast,
} from "../../components";
import {
  addMediaToAlbum,
  createAlbum,
  deleteAlbum,
  listAlbumMedia,
  listAlbums,
  listMedia,
  removeMediaFromAlbum,
  updateAlbum,
} from "../../services/catalog";
import type { Album, Media } from "../../types/media";
import MediaGrid from "../gallery/MediaGrid";
import "../../styles/albums.css";

/** Gerenciamento de álbuns manuais (PV-020). */
export default function Albums() {
  const [albums, setAlbums] = useState<Album[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [openAlbum, setOpenAlbum] = useState<Album | null>(null);
  const [albumMedia, setAlbumMedia] = useState<Media[] | null>(null);
  const [editing, setEditing] = useState<Album | "new" | null>(null);
  const [deleting, setDeleting] = useState<Album | null>(null);
  const [adding, setAdding] = useState(false);
  const [catalog, setCatalog] = useState<Media[]>([]);
  const [picked, setPicked] = useState<Set<number>>(new Set());
  const [busy, setBusy] = useState(false);
  const toast = useToast();

  const loadAlbums = useCallback(async () => {
    try {
      setAlbums(await listAlbums());
      setError(null);
    } catch (loadError) {
      setError(
        loadError instanceof Error
          ? loadError.message
          : "Falha ao listar álbuns.",
      );
    }
  }, []);

  const loadAlbumMedia = useCallback(async (album: Album) => {
    setAlbumMedia(null);
    try {
      setAlbumMedia(await listAlbumMedia(album.id));
    } catch (loadError) {
      toast(
        "error",
        loadError instanceof Error
          ? loadError.message
          : "Falha ao abrir o álbum.",
      );
      setAlbumMedia([]);
    }
  }, [toast]);

  useEffect(() => {
    let cancelled = false;
    listAlbums()
      .then((items) => {
        if (!cancelled) setAlbums(items);
      })
      .catch((loadError: unknown) => {
        if (!cancelled) {
          setError(
            loadError instanceof Error
              ? loadError.message
              : "Falha ao listar álbuns.",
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
        await loadAlbums();
        if (openAlbum) await loadAlbumMedia(openAlbum);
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
    [loadAlbums, loadAlbumMedia, openAlbum, toast],
  );

  if (error) {
    return <Alert kind="error">Não foi possível carregar: {error}</Alert>;
  }
  if (albums === null) {
    return <LoadingState message="Carregando álbuns…" />;
  }

  const editor =
    editing !== null ? (
      <AlbumEditor
        album={editing === "new" ? null : editing}
        busy={busy}
        onClose={() => setEditing(null)}
        onSave={(name, description) =>
          run(async () => {
            if (editing === "new") {
              await createAlbum(name, description);
              setEditing(null);
              return `Álbum “${name}” criado.`;
            }
            await updateAlbum(editing.id, name, description);
            setEditing(null);
            return `Álbum “${name}” atualizado.`;
          })
        }
      />
    ) : null;

  const deleteModal = deleting ? (
    <Modal
      title={`Excluir “${deleting.name}”?`}
      onClose={() => setDeleting(null)}
      footer={
        <>
          <Button variant="secondary" onClick={() => setDeleting(null)}>
            Cancelar
          </Button>
          <Button
            variant="danger"
            loading={busy}
            onClick={() =>
              void run(async () => {
                await deleteAlbum(deleting.id);
                setDeleting(null);
                if (openAlbum?.id === deleting.id) setOpenAlbum(null);
                return "Álbum excluído. As mídias continuam no catálogo.";
              })
            }
          >
            Excluir álbum
          </Button>
        </>
      }
    >
      <p>
        O álbum e seus vínculos são removidos. Nenhuma foto ou vídeo é apagado
        do catálogo nem do disco.
      </p>
    </Modal>
  ) : null;

  if (openAlbum) {
    const inAlbum = new Set((albumMedia ?? []).map((item) => item.id));
    const candidates = catalog.filter((item) => !inAlbum.has(item.id));
    return (
      <div className="albums">
        {editor}
        {deleteModal}
        <div className="settings__header">
          <div>
            <h2>{openAlbum.name}</h2>
            <p>{openAlbum.description ?? "Álbum manual."}</p>
          </div>
          <div className="gallery__actions">
            <Button variant="ghost" onClick={() => setOpenAlbum(null)}>
              ← Todos os álbuns
            </Button>
            <Button
              loading={busy}
              onClick={() => {
                void listMedia().then((items) => {
                  setCatalog(items);
                  setPicked(new Set());
                  setAdding(true);
                });
              }}
            >
              Adicionar mídias
            </Button>
            <Button variant="secondary" onClick={() => setEditing(openAlbum)}>
              Editar
            </Button>
            <Button variant="danger" onClick={() => setDeleting(openAlbum)}>
              Excluir
            </Button>
          </div>
        </div>

        {albumMedia === null ? (
          <LoadingState message="Abrindo álbum…" />
        ) : albumMedia.length === 0 ? (
          <EmptyState
            icon="▤"
            title="Álbum vazio"
            description="Adicione mídias do catálogo ou selecione itens na Biblioteca e use “Adicionar a álbum”."
          />
        ) : (
          <MediaGrid
            media={albumMedia}
            toolbar={(selected, clearSelection) => (
              <Button
                variant="danger"
                disabled={selected.length === 0 || busy}
                onClick={() =>
                  void run(async () => {
                    await removeMediaFromAlbum(
                      openAlbum.id,
                      selected.map((item) => item.id),
                    );
                    clearSelection();
                    return `${selected.length} mídia(s) removida(s) do álbum.`;
                  })
                }
              >
                Remover do álbum
              </Button>
            )}
          />
        )}

        {adding ? (
          <Modal
            title="Adicionar mídias ao álbum"
            onClose={() => setAdding(false)}
            footer={
              <>
                <Button variant="secondary" onClick={() => setAdding(false)}>
                  Cancelar
                </Button>
                <Button
                  loading={busy}
                  disabled={picked.size === 0}
                  onClick={() =>
                    void run(async () => {
                      await addMediaToAlbum(openAlbum.id, [...picked]);
                      setAdding(false);
                      return `${picked.size} mídia(s) adicionada(s) ao álbum.`;
                    })
                  }
                >
                  Adicionar selecionadas
                </Button>
              </>
            }
          >
            {candidates.length === 0 ? (
              <p>Todas as mídias catalogadas já estão neste álbum.</p>
            ) : (
              <ul className="media-picker">
                {candidates.map((item) => (
                  <li key={item.id}>
                    <label>
                      <input
                        type="checkbox"
                        checked={picked.has(item.id)}
                        onChange={() =>
                          setPicked((current) => {
                            const next = new Set(current);
                            if (next.has(item.id)) next.delete(item.id);
                            else next.add(item.id);
                            return next;
                          })
                        }
                      />
                      <span>{item.fileName}</span>
                      <small>{item.mediaType === "video" ? "Vídeo" : "Foto"}</small>
                    </label>
                  </li>
                ))}
              </ul>
            )}
          </Modal>
        ) : null}
      </div>
    );
  }

  return (
    <div className="albums">
      {editor}
      {deleteModal}
      <div className="settings__header">
        <div>
          <h2>Álbuns manuais</h2>
          <p>
            Agrupamentos montados por você, sem mover os arquivos originais.
          </p>
        </div>
        <Button onClick={() => setEditing("new")}>Novo álbum</Button>
      </div>

      {albums.length === 0 ? (
        <EmptyState
          icon="▤"
          title="Nenhum álbum criado"
          description="Crie um álbum para organizar suas mídias manualmente."
          action={
            <Button onClick={() => setEditing("new")}>Criar álbum</Button>
          }
        />
      ) : (
        <div className="album-grid">
          {albums.map((album) => (
            <article key={album.id} className="album-card">
              <button
                type="button"
                className="album-card__open"
                onClick={() => {
                  setOpenAlbum(album);
                  void loadAlbumMedia(album);
                }}
              >
                <span className="album-card__icon" aria-hidden="true">
                  ▤
                </span>
                <strong>{album.name}</strong>
                <span>
                  {album.mediaCount}{" "}
                  {album.mediaCount === 1 ? "mídia" : "mídias"}
                </span>
                {album.description ? <small>{album.description}</small> : null}
              </button>
              <div className="album-card__actions">
                <Button variant="ghost" onClick={() => setEditing(album)}>
                  Editar
                </Button>
                <Button variant="danger" onClick={() => setDeleting(album)}>
                  Excluir
                </Button>
              </div>
            </article>
          ))}
        </div>
      )}
    </div>
  );
}

function AlbumEditor({
  album,
  busy,
  onClose,
  onSave,
}: {
  album: Album | null;
  busy: boolean;
  onClose: () => void;
  onSave: (name: string, description: string | null) => Promise<void>;
}) {
  const [name, setName] = useState(album?.name ?? "");
  const [description, setDescription] = useState(album?.description ?? "");
  return (
    <Modal
      title={album ? "Editar álbum" : "Novo álbum"}
      onClose={onClose}
      footer={
        <>
          <Button variant="secondary" onClick={onClose}>
            Cancelar
          </Button>
          <Button
            loading={busy}
            disabled={name.trim().length === 0}
            onClick={() =>
              void onSave(name.trim(), description.trim() || null)
            }
          >
            Salvar
          </Button>
        </>
      }
    >
      <div className="album-form">
        <TextField
          label="Nome"
          value={name}
          maxLength={120}
          onChange={(event) => setName(event.target.value)}
          placeholder="Ex.: Viagem 2026"
        />
        <TextField
          label="Descrição (opcional)"
          value={description}
          maxLength={500}
          onChange={(event) => setDescription(event.target.value)}
          placeholder="Sobre o que é este álbum?"
        />
      </div>
    </Modal>
  );
}
