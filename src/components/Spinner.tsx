interface SpinnerProps {
  size?: number;
  label?: string;
}

export default function Spinner({ size = 20, label }: SpinnerProps) {
  return (
    <span
      className="pv-spinner"
      style={{ width: size, height: size }}
      role={label ? "status" : undefined}
      aria-label={label}
      aria-hidden={label ? undefined : true}
    />
  );
}

export function Skeleton({ height = 16 }: { height?: number }) {
  return <span className="pv-skeleton" style={{ height }} aria-hidden="true" />;
}

export function LoadingState({
  message = "Carregando…",
}: {
  message?: string;
}) {
  return (
    <div className="pv-loading" role="status">
      <Spinner size={28} />
      <p>{message}</p>
    </div>
  );
}
