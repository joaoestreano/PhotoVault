import { memo, useEffect, useState } from "react";
import { getThumbnail, setFavorite } from "../../services/catalog";
import type { Media } from "../../types/media";
import { formatFileSize } from "./format";

interface MediaCardProps {
  media: Media;
  selected: boolean;
  onSelect: (media: Media, event: React.MouseEvent) => void;
  onOpen: (media: Media) => void;
  onFavoriteChange?: (media: Media, favorite: boolean) => void;
}

function MediaCard({
  media,
  selected,
  onSelect,
  onOpen,
  onFavoriteChange,
}: MediaCardProps) {
  const missing = media.missingAt !== null;
  const [thumbnail, setThumbnail] = useState<string | null>(null);
  const [favorite, setFavoriteState] = useState(media.isFavorite ?? false);

  const toggleFavorite = async (event: React.MouseEvent) => {
    event.stopPropagation();
    const next = !favorite;
    setFavoriteState(next);
    try {
      await setFavorite(media.id, next);
      onFavoriteChange?.(media, next);
    } catch {
      setFavoriteState(!next);
    }
  };

  useEffect(() => {
    let cancelled = false;
    if (media.mediaType === "photo" && !missing) {
      getThumbnail(media.id).then((src) => {
        if (!cancelled) setThumbnail(src);
      });
    }
    return () => {
      cancelled = true;
    };
  }, [media.id, media.mediaType, missing]);
  return (
    <article
      className={`media-card${selected ? " media-card--selected" : ""}${
        missing ? " media-card--missing" : ""
      }`}
      onClick={(event) => onSelect(media, event)}
      onDoubleClick={() => onOpen(media)}
      aria-selected={selected}
      role="option"
      tabIndex={0}
      onKeyDown={(event) => {
        if (event.key === "Enter") onOpen(media);
        if (event.key === " ") {
          event.preventDefault();
          onSelect(media, event as unknown as React.MouseEvent);
        }
      }}
    >
      <div className="media-card__thumb" aria-hidden="true">
        {thumbnail ? (
          <img
            className="media-card__image"
            src={thumbnail}
            alt=""
            loading="lazy"
            onError={() => setThumbnail(null)}
          />
        ) : (
          <span>{media.mediaType === "video" ? "▶" : "▦"}</span>
        )}
        {selected ? <span className="media-card__check">✓</span> : null}
        <button
          type="button"
          className={`media-card__favorite${favorite ? " media-card__favorite--active" : ""}`}
          aria-label={
            favorite ? "Remover dos favoritos" : "Marcar como favorita"
          }
          aria-pressed={favorite}
          onClick={(event) => void toggleFavorite(event)}
          onDoubleClick={(event) => event.stopPropagation()}
        >
          {favorite ? "★" : "☆"}
        </button>
        {missing ? <span className="media-card__badge">Ausente</span> : null}
      </div>
      <div className="media-card__info">
        <strong title={media.path}>{media.fileName}</strong>
        <span>
          {media.mediaType === "video" ? "Vídeo" : "Foto"} ·{" "}
          {formatFileSize(media.fileSize)}
          {media.width && media.height
            ? ` · ${media.width}×${media.height}`
            : ""}
        </span>
      </div>
    </article>
  );
}

export default memo(MediaCard);
