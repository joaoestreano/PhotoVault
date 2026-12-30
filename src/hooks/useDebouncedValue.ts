import { useEffect, useState } from "react";

/** Devolve o valor só depois de `delayMs` sem mudanças (PV-030).
 * Usado na galeria para não consultar o catálogo a cada tecla. */
export function useDebouncedValue<T>(value: T, delayMs: number): T {
  const [debounced, setDebounced] = useState(value);
  useEffect(() => {
    const timer = window.setTimeout(() => setDebounced(value), delayMs);
    return () => window.clearTimeout(timer);
  }, [value, delayMs]);
  return debounced;
}
