import { createContext, useContext } from "react";

export type ToastKind = "info" | "success" | "error";

export const ToastContext = createContext<
  (kind: ToastKind, message: string) => void
>(() => undefined);

export function useToast() {
  return useContext(ToastContext);
}
