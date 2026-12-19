import { formatCommandError } from "../services/tauri";

export function ErrorState({
  error,
  onRetry,
  title = "Request failed",
}: {
  error: unknown;
  onRetry?: () => void;
  title?: string;
}) {
  return (
    <div className="rounded-lg border border-danger/30 bg-danger/5 p-4" role="alert">
      <div className="text-sm font-semibold text-danger">{title}</div>
      <p className="mt-1 break-words text-xs leading-relaxed text-muted">
        {formatCommandError(error)}
      </p>
      {onRetry ? (
        <button type="button" className="btn btn-danger mt-3 px-3 py-1 text-xs" onClick={onRetry}>
          Retry
        </button>
      ) : null}
    </div>
  );
}
