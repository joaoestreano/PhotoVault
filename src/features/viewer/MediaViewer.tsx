import { errorMessage } from "../../services/errors";
import { useCallback, useEffect, useRef, useState } from "react";
import { Alert, Button, LoadingState } from "../../components";
import { getMediaSrc } from "../../services/catalog";
import type { Media } from "../../types/media";
import VideoPlayer from "./VideoPlayer";
import "../../styles/viewer.css";

const MIN_ZOOM = 0.25;
const MAX_ZOOM = 8;

/** Visualizador de imagens (PV-024): navegar, zoom e ajuste à tela. */
export default function MediaViewer({
  items,
  startIndex,
  onClose,
  onDetail,
}: {
  items: Media[];
  startIndex: number;
  onClose: () => void;
  onDetail: (media: Media) => void;
}) {
  const [index, setIndex] = useState(startIndex);
  const media = items[index];

  const go = useCallback(
    (delta: number) => {
      setIndex((current) =>
        Math.min(items.length - 1, Math.max(0, current + delta)),
      );
    },
    [items.length],
  );

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") onClose();
      if (event.key === "ArrowLeft") go(-1);
      if (event.key === "ArrowRight") go(1);
    };
    document.addEventListener("keydown", onKeyDown);
    return () => document.removeEventListener("keydown", onKeyDown);
  }, [go, onClose]);

  if (!media) return null;

  return (
    <ViewerStage
      key={media.id}
      media={media}
      index={index}
      total={items.length}
      onNavigate={go}
      onClose={onClose}
      onDetail={onDetail}
    />
  );
}

function ViewerStage({
  media,
  index,
  total,
  onNavigate,
  onClose,
  onDetail,
}: {
  media: Media;
  index: number;
  total: number;
  onNavigate: (delta: number) => void;
  onClose: () => void;
  onDetail: (media: Media) => void;
}) {
  const [src, setSrc] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [zoom, setZoom] = useState(1);
  const [fit, setFit] = useState(true);
  const [offset, setOffset] = useState({ x: 0, y: 0 });
  const drag = useRef<{ x: number; y: number } | null>(null);

  useEffect(() => {
    let cancelled = false;
    getMediaSrc(media.id)
      .then((url) => {
        if (!cancelled) setSrc(url);
      })
      .catch((loadError: unknown) => {
        if (!cancelled) {
          setError(errorMessage(loadError, "Não foi possível abrir a imagem."));
        }
      });
    return () => {
      cancelled = true;
    };
  }, [media.id]);

  const applyZoom = useCallback((next: number) => {
    setFit(false);
    setZoom(Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, next)));
  }, []);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "+" || event.key === "=") {
        setFit(false);
        setZoom((current) => Math.min(MAX_ZOOM, current * 1.25));
      }
      if (event.key === "-") {
        setFit(false);
        setZoom((current) => Math.max(MIN_ZOOM, current / 1.25));
      }
      if (event.key === "0") {
        setFit(true);
        setZoom(1);
        setOffset({ x: 0, y: 0 });
      }
    };
    document.addEventListener("keydown", onKeyDown);
    return () => document.removeEventListener("keydown", onKeyDown);
  }, []);

  return (
    <div
      className="viewer"
      role="dialog"
      aria-modal="true"
      aria-label={`Visualizando ${media.fileName}`}
    >
      <header className="viewer__toolbar">
        <div className="viewer__title">
          <strong>{media.fileName}</strong>
          <span>
            {index + 1} de {total}
            {media.width && media.height
              ? ` · ${media.width}×${media.height}`
              : ""}
          </span>
        </div>
        <div className="viewer__actions">
          <Button
            variant="ghost"
            disabled={index === 0}
            onClick={() => onNavigate(-1)}
          >
            ← Anterior
          </Button>
          <Button
            variant="ghost"
            disabled={index >= total - 1}
            onClick={() => onNavigate(1)}
          >
            Próxima →
          </Button>
          {media.mediaType === "photo" ? (
            <>
              <Button variant="ghost" onClick={() => applyZoom(zoom / 1.25)}>
                − Zoom
              </Button>
              <span className="viewer__zoom">
                {fit ? "Ajustada" : `${Math.round(zoom * 100)}%`}
              </span>
              <Button variant="ghost" onClick={() => applyZoom(zoom * 1.25)}>
                + Zoom
              </Button>
              <Button
                variant="secondary"
                onClick={() => {
                  setFit(true);
                  setZoom(1);
                  setOffset({ x: 0, y: 0 });
                }}
              >
                Ajustar à tela
              </Button>
            </>
          ) : null}
          <Button variant="ghost" onClick={() => onDetail(media)}>
            Detalhes
          </Button>
          <Button variant="ghost" onClick={onClose}>
            Fechar ×
          </Button>
        </div>
      </header>

      <div
        className="viewer__stage"
        onWheel={(event) => {
          if (event.ctrlKey) {
            applyZoom(zoom * (event.deltaY < 0 ? 1.1 : 0.9));
          }
        }}
        onPointerDown={(event) => {
          if (!fit && zoom > 1) {
            drag.current = {
              x: event.clientX - offset.x,
              y: event.clientY - offset.y,
            };
          }
        }}
        onPointerMove={(event) => {
          if (drag.current) {
            setOffset({
              x: event.clientX - drag.current.x,
              y: event.clientY - drag.current.y,
            });
          }
        }}
        onPointerUp={() => {
          drag.current = null;
        }}
        onDoubleClick={() => {
          if (fit) applyZoom(2);
          else {
            setFit(true);
            setZoom(1);
            setOffset({ x: 0, y: 0 });
          }
        }}
      >
        {media.mediaType === "video" ? (
          <VideoPlayer key={media.id} media={media} />
        ) : error ? (
          <Alert kind="error">{error}</Alert>
        ) : src ? (
          <img
            className={
              fit ? "viewer__image viewer__image--fit" : "viewer__image"
            }
            src={src}
            alt={media.fileName}
            draggable={false}
            style={
              fit
                ? undefined
                : {
                    transform: `translate(${offset.x}px, ${offset.y}px) scale(${zoom})`,
                  }
            }
            onError={() =>
              setError(
                "A WebView não conseguiu exibir esta imagem. O formato pode não ser suportado.",
              )
            }
          />
        ) : (
          <LoadingState message="Abrindo imagem…" />
        )}
      </div>
      <p className="viewer__hint">
        Setas navegam · +/− zoom · 0 ajusta à tela · duplo clique alterna ·
        arraste para mover com zoom · Esc fecha
      </p>
    </div>
  );
}
