// Analysis event subscription.

import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import {
  ANALYSIS_EVENT_NAMES,
  SUPPORTED_EVENT_VERSION,
  type AnalysisEvent,
} from "../types/events";
import { isTauriRuntime } from "./tauri";

/**
 * Subscribes to every analysis event. Returns an unsubscribe function.
 * The callback ignores payloads from an unsupported schema version.
 */
export async function subscribeAnalysis(
  handler: (event: AnalysisEvent) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    return () => {};
  }

  const unlisteners: UnlistenFn[] = await Promise.all(
    ANALYSIS_EVENT_NAMES.map((name) =>
      listen<AnalysisEvent>(name, (event) => {
        if (event.payload?.version !== SUPPORTED_EVENT_VERSION) {
          return;
        }
        handler(event.payload);
      }),
    ),
  );

  return () => {
    for (const unlisten of unlisteners) {
      unlisten();
    }
  };
}
