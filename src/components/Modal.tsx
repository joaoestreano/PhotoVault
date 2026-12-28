import { useEffect, useRef, type ReactNode } from "react";
import Button from "./Button";

interface ModalProps {
  title: string;
  onClose: () => void;
  children: ReactNode;
  footer?: ReactNode;
}

export default function Modal({
  title,
  onClose,
  children,
  footer,
}: ModalProps) {
  const closeRef = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    closeRef.current?.focus();
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") onClose();
    };
    document.addEventListener("keydown", onKeyDown);
    return () => document.removeEventListener("keydown", onKeyDown);
  }, [onClose]);

  return (
    <div className="pv-modal-overlay" onClick={onClose}>
      <div
        className="pv-modal"
        role="dialog"
        aria-modal="true"
        aria-label={title}
        onClick={(event) => event.stopPropagation()}
      >
        <header className="pv-modal__header">
          <h2>{title}</h2>
          <button
            ref={closeRef}
            type="button"
            className="pv-modal__close"
            aria-label="Fechar"
            onClick={onClose}
          >
            ×
          </button>
        </header>
        <div className="pv-modal__body">{children}</div>
        {footer ? (
          <footer className="pv-modal__footer">{footer}</footer>
        ) : (
          <footer className="pv-modal__footer">
            <Button variant="secondary" onClick={onClose}>
              Fechar
            </Button>
          </footer>
        )}
      </div>
    </div>
  );
}
