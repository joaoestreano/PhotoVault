import type { ReactNode } from "react";
import { Modal } from "../../components";
import type { Media } from "../../types/media";
import { formatFileSize } from "./format";

/** Detalhes de uma mídia (PV-013), reutilizado por álbuns/favoritos. */
export default function MediaDetail({
  media,
  onClose,
  actions,
}: {
  media: Media;
  onClose: () => void;
  actions?: ReactNode;
}) {
  return (
    <Modal title={media.fileName} onClose={onClose}>
      <dl className="media-detail">
        <div>
          <dt>Caminho</dt>
          <dd>{media.path}</dd>
        </div>
        <div>
          <dt>Tipo</dt>
          <dd>{media.mediaType === "video" ? "Vídeo" : "Foto"}</dd>
        </div>
        <div>
          <dt>Tamanho</dt>
          <dd>{formatFileSize(media.fileSize)}</dd>
        </div>
        {media.width && media.height ? (
          <div>
            <dt>Dimensões</dt>
            <dd>
              {media.width}×{media.height}
            </dd>
          </div>
        ) : null}
        {media.takenAt ? (
          <div>
            <dt>Capturada em</dt>
            <dd>{media.takenAt}</dd>
          </div>
        ) : null}
        {media.cameraMake || media.cameraModel ? (
          <div>
            <dt>Câmera</dt>
            <dd>
              {[media.cameraMake, media.cameraModel].filter(Boolean).join(" ")}
            </dd>
          </div>
        ) : null}
        <div>
          <dt>Importada em</dt>
          <dd>{media.importedAt}</dd>
        </div>
        {media.missingAt ? (
          <div>
            <dt>Ausente desde</dt>
            <dd>{media.missingAt}</dd>
          </div>
        ) : null}
      </dl>
      {actions ? <div className="media-detail__actions">{actions}</div> : null}
    </Modal>
  );
}
