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
  createTag,
  deleteTag,
  listMediaByTag,
  listTags,
  renameTag,
} from "../../services/catalog";
import type { Media, Tag } from "../../types/media";
import MediaGrid from "../gallery/MediaGrid";
import "../../styles/tags.css";

/** Gerenciamento e filtro por tags (PV-021). */
export default function Tags() {
  const [tags, setTags] = useState<Tag[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [newName, setNewName] = useState("");
  const [renaming, setRenaming] = useState<Tag | null>(null);
  const [renameDraft, setRenameDraft] = useState("");
  const [deleting, setDeleting] = useState<Tag | null>(null);
  const [openTag, setOpenTag] = useState<Tag | null>(null);
  const [tagMedia, setTagMedia] = useState<Media[] | null>(null);
  const [busy, setBusy] = useState(false);
  const toast = useToast();

  const load = useCallback(async () => {
    try {
      setTags(await listTags());
      setError(null);
    } catch (loadError) {
      setError(
        loadError instanceof Error ? loadError.message : "Falha ao listar tags.",
      );
    }
  }, []);

  useEffect(() => {
    let cancelled = false;
    listTags()
      .then((items) => {
        if (!cancelled) setTags(items);
      })
      .catch((loadError: unknown) => {
        if (!cancelled) {
          setError(
            loadError instanceof Error
              ? loadError.message
              : "Falha ao listar tags.",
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

  const open = useCallback(
    async (tag: Tag) => {
      setOpenTag(tag);
      setTagMedia(null);
      try {
        setTagMedia(await listMediaByTag(tag.id));
      } catch (loadError) {
        toast(
          "error",
          loadError instanceof Error
            ? loadError.message
            : "Falha ao filtrar por tag.",
        );
        setTagMedia([]);
      }
    },
    [toast],
  );

  if (error) return <Alert kind="error">Não foi possível carregar: {error}</Alert>;
  if (tags === null) return <LoadingState message="Carregando tags…" />;

  return (
    <div className="tags">
      <div className="settings__header">
        <div>
          <h2>Tags</h2>
          <p>
            Rótulos livres para organizar e filtrar suas mídias. Clique numa
            tag para ver as mídias dela.
          </p>
        </div>
        <div className="tag-create">
          <TextField
            label="Nova tag"
            value={newName}
            maxLength={50}
            placeholder="Ex.: família"
            onChange={(event) => setNewName(event.target.value)}
          />
          <Button
            loading={busy}
            disabled={!newName.trim()}
            onClick={() =>
              void run(async () => {
                const tag = await createTag(newName);
                setNewName("");
                return `Tag “${tag.name}” pronta para uso.`;
              })
            }
          >
            Criar tag
          </Button>
        </div>
      </div>

      {openTag ? (
        <>
          <div className="settings__header">
            <div>
              <h2>Tag: {openTag.name}</h2>
              <p>Mídias filtradas por esta tag.</p>
            </div>
            <Button variant="ghost" onClick={() => setOpenTag(null)}>
              ← Todas as tags
            </Button>
          </div>
          {tagMedia === null ? (
            <LoadingState message="Filtrando por tag…" />
          ) : tagMedia.length === 0 ? (
            <EmptyState
              icon="#"
              title="Nenhuma mídia com esta tag"
              description="Associe a tag a partir dos detalhes de uma mídia na Biblioteca."
            />
          ) : (
            <MediaGrid media={tagMedia} />
          )}
        </>
      ) : tags.length === 0 ? (
        <EmptyState
          icon="#"
          title="Nenhuma tag criada"
          description="Crie tags aqui ou direto nos detalhes de uma mídia na Biblioteca."
        />
      ) : (
        <ul className="tag-list">
          {tags.map((tag) => (
            <li key={tag.id} className="tag-list__item">
              <button
                type="button"
                className="tag-list__open"
                onClick={() => void open(tag)}
              >
                <strong>#{tag.name}</strong>
                <span>
                  {tag.mediaCount} {tag.mediaCount === 1 ? "mídia" : "mídias"}
                </span>
              </button>
              <div className="album-card__actions">
                <Button
                  variant="ghost"
                  onClick={() => {
                    setRenaming(tag);
                    setRenameDraft(tag.name);
                  }}
                >
                  Renomear
                </Button>
                <Button variant="danger" onClick={() => setDeleting(tag)}>
                  Excluir
                </Button>
              </div>
            </li>
          ))}
        </ul>
      )}

      {renaming ? (
        <Modal
          title={`Renomear “${renaming.name}”`}
          onClose={() => setRenaming(null)}
          footer={
            <>
              <Button variant="secondary" onClick={() => setRenaming(null)}>
                Cancelar
              </Button>
              <Button
                loading={busy}
                disabled={!renameDraft.trim()}
                onClick={() =>
                  void run(async () => {
                    await renameTag(renaming.id, renameDraft);
                    setRenaming(null);
                    return "Tag renomeada em todas as mídias.";
                  })
                }
              >
                Salvar
              </Button>
            </>
          }
        >
          <TextField
            label="Novo nome"
            value={renameDraft}
            maxLength={50}
            onChange={(event) => setRenameDraft(event.target.value)}
          />
        </Modal>
      ) : null}

      {deleting ? (
        <Modal
          title={`Excluir a tag “${deleting.name}”?`}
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
                    await deleteTag(deleting.id);
                    setDeleting(null);
                    if (openTag?.id === deleting.id) setOpenTag(null);
                    return "Tag excluída. As mídias continuam no catálogo.";
                  })
                }
              >
                Excluir tag
              </Button>
            </>
          }
        >
          <p>
            A tag sai de {deleting.mediaCount} mídia(s). Nenhum arquivo é
            apagado.
          </p>
        </Modal>
      ) : null}
    </div>
  );
}
