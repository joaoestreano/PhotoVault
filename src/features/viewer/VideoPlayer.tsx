import { errorMessage } from "../../services/errors";
import { useEffect, useRef, useState } from "react";
import { Alert, Button, LoadingState } from "../../components";
import { getMediaSrc } from "../../services/catalog";
import type { Media } from "../../types/media";

const MIME_BY_EXTENSION: Record<string, string> = {
  mp4: "video/mp4",
  m4v: "video/mp4",
  mov: "video/quicktime",
  webm: "video/webm",
  mkv: "video/x-matroska",
  avi: "video/x-msvideo",
};

function formatTime(seconds: number): string {
  if (!Number.isFinite(seconds) || seconds < 0) return "0:00";
  const total = Math.floor(seconds);
  const hours = Math.floor(total / 3600);
  const minutes = Math.floor((total % 3600) / 60);
  const rest = total % 60;
  const mm = hours > 0 ? String(minutes).padStart(2, "0") : String(minutes);
  return `${hours > 0 ? `${hours}:` : ""}${mm}:${String(rest).padStart(2, "0")}`;
}

/** Reprodutor de vídeo integrado (PV-025), sobre o asset protocol. */
export default function VideoPlayer({ media }: { media: Media }) {
  const videoRef = useRef<HTMLVideoElement>(null);
  const [src, setSrc] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [playing, setPlaying] = useState(false);
  const [current, setCurrent] = useState(0);
  const [duration, setDuration] = useState(0);
  const [volume, setVolume] = useState(1);
  const [muted, setMuted] = useState(false);
  const [speed, setSpeed] = useState(1);

  const extension = media.fileName.split(".").pop()?.toLowerCase() ?? "";
  const mime = MIME_BY_EXTENSION[extension];
  const probablySupported =
    mime !== undefined &&
    typeof document !== "undefined" &&
    document.createElement("video").canPlayType(mime) !== "";

  useEffect(() => {
    let cancelled = false;
    getMediaSrc(media.id)
      .then((url) => {
        if (!cancelled) setSrc(url);
      })
      .catch((loadError: unknown) => {
        if (!cancelled) {
          setError(errorMessage(loadError, "Não foi possível abrir o vídeo."));
        }
      });
    return () => {
      cancelled = true;
    };
  }, [media.id]);

  if (error) return <Alert kind="error">{error}</Alert>;
  if (!src) return <LoadingState message="Abrindo vídeo…" />;

  const video = () => videoRef.current;

  return (
    <div className="video-player">
      <video
        ref={videoRef}
        className="viewer__video"
        src={src}
        preload="metadata"
        onClick={() => {
          const element = video();
          if (!element) return;
          if (element.paused) void element.play();
          else element.pause();
        }}
        onPlay={() => setPlaying(true)}
        onPause={() => setPlaying(false)}
        onEnded={() => setPlaying(false)}
        onLoadedMetadata={(event) => setDuration(event.currentTarget.duration)}
        onTimeUpdate={(event) => setCurrent(event.currentTarget.currentTime)}
        onError={() =>
          setError(
            `Não foi possível reproduzir este arquivo (${extension.toUpperCase()}). ` +
              "O formato ou o codec pode não ser suportado pela WebView; o arquivo continua catalogado.",
          )
        }
      />
      {!probablySupported ? (
        <Alert kind="info">
          Formato {extension.toUpperCase()} pode não ser suportado pela WebView.
          Se a reprodução falhar, o arquivo segue catalogado e pode ser aberto
          no reprodutor do sistema.
        </Alert>
      ) : null}
      <div className="video-player__controls">
        <Button
          variant="secondary"
          onClick={() => {
            const element = video();
            if (!element) return;
            if (element.paused) void element.play();
            else element.pause();
          }}
        >
          {playing ? "⏸ Pausar" : "▶ Reproduzir"}
        </Button>
        <span className="video-player__time">
          {formatTime(current)} / {formatTime(duration)}
        </span>
        <input
          className="video-player__seek"
          type="range"
          min={0}
          max={duration || 0}
          step={0.1}
          value={Math.min(current, duration || 0)}
          aria-label="Posição do vídeo"
          onChange={(event) => {
            const element = video();
            const next = Number(event.target.value);
            if (element) element.currentTime = next;
            setCurrent(next);
          }}
        />
        <Button
          variant="ghost"
          onClick={() => {
            const element = video();
            if (element)
              element.currentTime = Math.max(0, element.currentTime - 10);
          }}
        >
          −10s
        </Button>
        <Button
          variant="ghost"
          onClick={() => {
            const element = video();
            if (element)
              element.currentTime = Math.min(
                duration,
                element.currentTime + 10,
              );
          }}
        >
          +10s
        </Button>
        <label className="video-player__volume">
          Volume
          <input
            type="range"
            min={0}
            max={1}
            step={0.05}
            value={muted ? 0 : volume}
            aria-label="Volume"
            onChange={(event) => {
              const next = Number(event.target.value);
              setVolume(next);
              setMuted(next === 0);
              const element = video();
              if (element) {
                element.volume = next;
                element.muted = next === 0;
              }
            }}
          />
        </label>
        <Button
          variant="ghost"
          onClick={() => {
            const next = !muted;
            setMuted(next);
            const element = video();
            if (element) element.muted = next;
          }}
        >
          {muted ? "🔇" : "🔊"}
        </Button>
        <select
          className="tag-filter"
          aria-label="Velocidade de reprodução"
          value={speed}
          onChange={(event) => {
            const next = Number(event.target.value);
            setSpeed(next);
            const element = video();
            if (element) element.playbackRate = next;
          }}
        >
          {[0.5, 0.75, 1, 1.25, 1.5, 2].map((rate) => (
            <option key={rate} value={rate}>
              {rate}×
            </option>
          ))}
        </select>
        <Button
          variant="ghost"
          onClick={() => {
            void video()?.requestFullscreen?.();
          }}
        >
          Tela cheia
        </Button>
      </div>
    </div>
  );
}
