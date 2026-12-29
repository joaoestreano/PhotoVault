/** Mensagem compreensível de um erro do backend (PV-027).
 * O backend devolve `{ code, message }`; aqui só a mensagem vai para a
 * tela — código e detalhes ficam no log local do aplicativo. */
export function errorMessage(error: unknown, fallback: string): string {
  if (typeof error === "string" && error.trim()) return error;
  if (error instanceof Error && error.message.trim()) return error.message;
  if (
    typeof error === "object" &&
    error !== null &&
    "message" in error &&
    typeof (error as { message: unknown }).message === "string" &&
    (error as { message: string }).message.trim()
  ) {
    return (error as { message: string }).message;
  }
  return fallback;
}
