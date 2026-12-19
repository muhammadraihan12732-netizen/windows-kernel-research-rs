import type { FindingRecord, JobProgress, JobState } from "./models";

export type AnalysisEventName =
  | "analysis:queued"
  | "analysis:started"
  | "analysis:progress"
  | "analysis:finding"
  | "analysis:completed"
  | "analysis:failed"
  | "analysis:cancelled";

export interface AnalysisEvent {
  version: number;
  job_id: string;
  event: AnalysisEventName;
  state: JobState | null;
  progress: JobProgress | null;
  message: string | null;
  finding: FindingRecord | null;
}

export const ANALYSIS_EVENT_NAMES: AnalysisEventName[] = [
  "analysis:queued",
  "analysis:started",
  "analysis:progress",
  "analysis:finding",
  "analysis:completed",
  "analysis:failed",
  "analysis:cancelled",
];

export const SUPPORTED_EVENT_VERSION = 1;
