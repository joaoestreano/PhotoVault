import { useCallback, useRef, useState, type ReactNode } from "react";
import type { Media } from "../../types/media";
import MediaCard from "./MediaCard";
import MediaDetail from "./MediaDetail";
import MediaViewer from "../viewer/MediaViewer";

/** Grade de mídias com seleção (clique/Ctrl/Shift) e detalhes.
 * A barra de ações de cada tela entra por `toolbar`. */
export default function MediaGrid({
  media,
  toolbar,
  detailActions,
  onFavoriteChange,
}: {
  media: Media[];
  toolbar?: (selected: Media[], clearSelection: () => void) => ReactNode;
  detailActions?: (media: Media, close: () => void) => ReactNode;
  onFavoriteChange?: (media: Media, favorite: boolean) => void;
}) {
  const [selected, setSelected] = useState<Set<number>>(new Set());
  const [detail, setDetail] = useState<Media | null>(null);
  const [viewerIndex, setViewerIndex] = useState<number | null>(null);
  const photos = media.filter(
    (item) => item.mediaType === "photo" && item.missingAt === null,
  );
  const openMedia = (item: Media) => {
    if (item.mediaType === "photo" && item.missingAt === null) {
      setViewerIndex(photos.findIndex((photo) => photo.id === item.id));
    } else {
      setDetail(item);
    }
  };
  const lastClicked = useRef<number | null>(null);

  const handleSelect = useCallback(
    (item: Media, event: React.MouseEvent) => {
      setSelected((current) => {
        const next = new Set(current);
        if (event.shiftKey && lastClicked.current !== null) {
          const ids = media.map((entry) => entry.id);
          const from = ids.indexOf(lastClicked.current);
          const to = ids.indexOf(item.id);
          if (from >= 0 && to >= 0) {
            const [start, end] = from < to ? [from, to] : [to, from];
            ids.slice(start, end + 1).forEach((id) => next.add(id));
            return next;
          }
        }
        if (event.ctrlKey || event.metaKey) {
          if (next.has(item.id)) next.delete(item.id);
          else next.add(item.id);
        } else if (next.size === 1 && next.has(item.id)) {
          next.clear();
        } else {
          next.clear();
          next.add(item.id);
        }
        return next;
      });
      lastClicked.current = item.id;
    },
    [media],
  );

  const selectedMedia = media.filter((item) => selected.has(item.id));

  return (
    <>
      <div className="gallery__toolbar">
        <span>
          {media.length} {media.length === 1 ? "item" : "itens"}
          {selected.size > 0
            ? ` · ${selected.size} selecionado${selected.size === 1 ? "" : "s"}`
            : ""}
        </span>
        {toolbar ? (
          <div className="gallery__actions">
            {toolbar(selectedMedia, () => setSelected(new Set()))}
          </div>
        ) : null}
      </div>
      <div className="gallery__grid" role="listbox" aria-multiselectable="true">
        {media.map((item) => (
          <MediaCard
            key={item.id}
            media={item}
            selected={selected.has(item.id)}
            onSelect={handleSelect}
            onOpen={openMedia}
            onFavoriteChange={onFavoriteChange}
          />
        ))}
      </div>
      {viewerIndex !== null && viewerIndex >= 0 ? (
        <MediaViewer
          items={photos}
          startIndex={viewerIndex}
          onClose={() => setViewerIndex(null)}
          onDetail={(item) => setDetail(item)}
        />
      ) : null}
      {detail ? (
        <MediaDetail
          media={detail}
          onClose={() => setDetail(null)}
          actions={
            detailActions
              ? detailActions(detail, () => setDetail(null))
              : undefined
          }
        />
      ) : null}
    </>
  );
}
