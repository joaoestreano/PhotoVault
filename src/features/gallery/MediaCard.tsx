import type { Media } from "../../types/media";
import { formatFileSize } from "./format";

interface MediaCardProps {
  media: Media;
  selected: boolean;
  onSelect: (media: Media, event: React.MouseEvent) => void;
  onOpen: (media: Media) => void;
}

export default function MediaCard({
  media,
  selected,
  onSelect,
  onOpen,
}: MediaCardProps) {
  const missing = media.missingAt !== null;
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
        <span>{media.mediaType === "video" ? "▶" : "▦"}</span>
        {selected ? <span className="media-card__check">✓</span> : null}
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
