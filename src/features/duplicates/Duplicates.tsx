import { errorMessage } from "../../services/errors";
import { useCallback, useState } from "react";
import { Alert, Button, EmptyState, LoadingState } from "../../components";
import { findDuplicates } from "../../services/catalog";
import type { DuplicatesResult } from "../../types/media";
import { formatFileSize } from "../gallery/format";
import "../../styles/duplicates.css";

type State =
  | { status: "idle" }
  | { status: "loading" }
  | { status: "error"; message: string }
  | { status: "ready"; result: DuplicatesResult };

export default function Duplicates() {
  const [state, setState] = useState<State>({ status: "idle" });

  const analyze = useCallback(async () => {
    setState({ status: "loading" });
    try {
      setState({ status: "ready", result: await findDuplicates() });
    } catch (error) {
      setState({
        status: "error",
        message: errorMessage(error, "Falha na análise."),
      });
    }
  }, []);

  return (
    <div className="duplicates">
      <div className="settings__header">
        <div>
          <h2>Arquivos duplicados</h2>
          <p>
            A comparação usa o SHA-256 do conteúdo: mesmo nome não significa
            duplicado, e conteúdo idêntico em pastas diferentes é agrupado. Nada
            é apagado automaticamente.
          </p>
        </div>
        <Button
          loading={state.status === "loading"}
          onClick={() => void analyze()}
        >
          Analisar duplicados
        </Button>
      </div>

      {state.status === "loading" ? (
        <LoadingState message="Calculando hashes e comparando arquivos…" />
      ) : state.status === "error" ? (
        <Alert kind="error">Não foi possível analisar: {state.message}</Alert>
      ) : state.status === "idle" ? (
        <EmptyState
          icon="⧉"
          title="Nenhuma análise ainda"
          description="Clique em Analisar duplicados para calcular o hash dos arquivos catalogados e agrupar os de conteúdo idêntico."
        />
      ) : state.result.groups.length === 0 ? (
        <>
          <EmptyState
            icon="⧉"
            title="Nenhum duplicado encontrado"
            description="Nenhum arquivo catalogado tem conteúdo idêntico a outro."
          />
          {state.result.errors.length > 0 ? (
            <Alert kind="error">
              {state.result.errors.length} arquivo(s) não puderam ser lidos.
            </Alert>
          ) : null}
        </>
      ) : (
        <>
          <p className="duplicates__summary">
            {state.result.groups.length} grupo(s) de duplicados,{" "}
            {state.result.groups.reduce(
              (total, group) => total + group.media.length,
              0,
            )}{" "}
            arquivos.
          </p>
          {state.result.errors.length > 0 ? (
            <Alert kind="error">
              {state.result.errors.length} arquivo(s) não puderam ser lidos e
              ficaram fora da comparação.
            </Alert>
          ) : null}
          <div className="duplicates__groups">
            {state.result.groups.map((group) => (
              <section key={group.hash} className="duplicate-group">
                <header>
                  <strong>
                    {group.media.length} arquivos idênticos ·{" "}
                    {formatFileSize(group.media[0]?.fileSize ?? 0)} cada
                  </strong>
                  <code title={group.hash}>
                    SHA-256 {group.hash.slice(0, 16)}…
                  </code>
                </header>
                <ul>
                  {group.media.map((media) => (
                    <li key={media.id}>
                      <span>{media.fileName}</span>
                      <small>{media.path}</small>
                    </li>
                  ))}
                </ul>
              </section>
            ))}
          </div>
        </>
      )}
    </div>
  );
}
