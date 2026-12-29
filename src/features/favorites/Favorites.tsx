import { errorMessage } from "../../services/errors";
import { useEffect, useState } from "react";
import { Alert, EmptyState, LoadingState } from "../../components";
import { listFavorites } from "../../services/catalog";
import type { Media } from "../../types/media";
import MediaGrid from "../gallery/MediaGrid";

/** Coleção de favoritos (PV-022), mais recentes primeiro. */
export default function Favorites() {
  const [media, setMedia] = useState<Media[] | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    listFavorites()
      .then((items) => {
        if (!cancelled) setMedia(items);
      })
      .catch((loadError: unknown) => {
        if (!cancelled) {
          setError(
            errorMessage(loadError, "Falha ao listar favoritos."),
          );
        }
      });
    return () => {
      cancelled = true;
    };
  }, []);

  if (error) return <Alert kind="error">Não foi possível carregar: {error}</Alert>;
  if (media === null) return <LoadingState message="Carregando favoritos…" />;
  if (media.length === 0) {
    return (
      <EmptyState
        icon="★"
        title="Nenhum favorito ainda"
        description="Marque mídias com a estrela na Biblioteca para encontrá-las rápido aqui."
      />
    );
  }

  return (
    <MediaGrid
      media={media}
      onFavoriteChange={(item, favorite) => {
        if (!favorite) {
          setMedia((current) =>
            (current ?? []).filter((entry) => entry.id !== item.id),
          );
        }
      }}
    />
  );
}
