import { useCallback, useState } from "react";
import type { AnalysisEvent } from "../types/events";
import type { JobProgress } from "../types/models";
import { useEventSubscription } from "./useEventSubscription";

export interface JobEventState {
  progress: JobProgress | null;
  message: string | null;
  terminal: boolean;
  event: AnalysisEvent;
}

/** Tracks the latest analysis event per job. */
export function useJobProgress(): {
  byJob: Record<string, JobEventState>;
  clear: (jobId?: string) => void;
} {
  const [byJob, setByJob] = useState<Record<string, JobEventState>>({});

  const handle = useCallback((event: AnalysisEvent) => {
    setByJob((current) => ({
      ...current,
      [event.job_id]: {
        progress: event.progress ?? current[event.job_id]?.progress ?? null,
        message: event.message ?? current[event.job_id]?.message ?? null,
        terminal:
          event.event === "analysis:completed" ||
          event.event === "analysis:failed" ||
          event.event === "analysis:cancelled",
        event,
      },
    }));
  }, []);

  useEventSubscription(handle);

  const clear = useCallback((jobId?: string) => {
    setByJob((current) => {
      if (!jobId) {
        return {};
      }
      const next = { ...current };
      delete next[jobId];
      return next;
    });
  }, []);

  return { byJob, clear };
}
