import { errorMessage } from "../../services/errors";
import { useState } from "react";
import { Button, TextField, useToast } from "../../components";
import { tagMedia, untagMedia } from "../../services/catalog";
import type { Media } from "../../types/media";

/** Editor de tags de uma mídia (PV-021), usado nos detalhes. */
export default function TagEditor({
  media,
  onChanged,
}: {
  media: Media;
  onChanged: () => void;
}) {
  const [tags, setTags] = useState<string[]>(media.tags ?? []);
  const [draft, setDraft] = useState("");
  const [busy, setBusy] = useState(false);
  const toast = useToast();

  const add = async () => {
    const name = draft.trim().toLowerCase();
    if (!name || tags.includes(name)) return;
    setBusy(true);
    try {
      const tag = await tagMedia([media.id], name);
      setTags((current) => [...current, tag.name].sort());
      setDraft("");
      onChanged();
    } catch (error) {
      toast(
        "error",
        errorMessage(error, "Falha ao adicionar tag."),
      );
    } finally {
      setBusy(false);
    }
  };

  const remove = async (name: string) => {
    setBusy(true);
    try {
      await untagMedia(media.id, name);
      setTags((current) => current.filter((tag) => tag !== name));
      onChanged();
    } catch (error) {
      toast(
        "error",
        errorMessage(error, "Falha ao remover tag."),
      );
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="tag-editor">
      <strong>Tags</strong>
      {tags.length > 0 ? (
        <ul className="tag-chips">
          {tags.map((tag) => (
            <li key={tag} className="tag-chip">
              <span>{tag}</span>
              <button
                type="button"
                aria-label={`Remover tag ${tag}`}
                disabled={busy}
                onClick={() => void remove(tag)}
              >
                ×
              </button>
            </li>
          ))}
        </ul>
      ) : (
        <p className="tag-editor__empty">Nenhuma tag nesta mídia.</p>
      )}
      <div className="tag-editor__add">
        <TextField
          label="Nova tag"
          value={draft}
          maxLength={50}
          placeholder="Ex.: viagem"
          onChange={(event) => setDraft(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === "Enter") void add();
          }}
        />
        <Button loading={busy} disabled={!draft.trim()} onClick={() => void add()}>
          Adicionar
        </Button>
      </div>
    </div>
  );
}
