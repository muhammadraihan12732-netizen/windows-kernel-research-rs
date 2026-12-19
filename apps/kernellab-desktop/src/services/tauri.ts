// Typed Tauri command client with a synthetic browser-preview fallback.

import { invoke } from "@tauri-apps/api/core";
import type { CommandMap } from "../types/commands";
import type { CommandError } from "../types/models";
import { demoResult } from "./demo";

export function isTauriRuntime(): boolean {
  return (
    typeof window !== "undefined" &&
    ("__TAURI_INTERNALS__" in window || "__TAURI__" in window)
  );
}

/** Invokes a Rust command and normalizes error messages for the UI. */
export async function invokeCommand<K extends keyof CommandMap>(
  command: K,
  args?: CommandMap[K]["args"],
): Promise<CommandMap[K]["result"]> {
  if (!isTauriRuntime()) {
    const preview = demoResult(command, args as Record<string, unknown> | undefined);
    if (preview !== undefined) {
      return preview as CommandMap[K]["result"];
    }
    throw new Error(
      "This action requires the KernelLab desktop runtime (Tauri). Browser preview is read-only.",
    );
  }

  try {
    return await invoke<CommandMap[K]["result"]>(
      command,
      args as Record<string, unknown> | undefined,
    );
  } catch (error) {
    throw new Error(formatCommandError(error));
  }
}

export function formatCommandError(error: unknown): string {
  if (typeof error === "string") {
    return error;
  }

  if (error && typeof error === "object") {
    const candidate = error as Partial<CommandError> & { message?: unknown };
    if (typeof candidate.message === "string") {
      return candidate.code ? `${candidate.message} (${candidate.code})` : candidate.message;
    }
  }

  if (error instanceof Error) {
    return error.message;
  }

  return "Unknown backend error.";
}
