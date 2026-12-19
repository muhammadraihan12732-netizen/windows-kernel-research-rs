import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { api, queryKeys } from "../services/queries";
import type { MemoryAnalysisArgs } from "../types/commands";

/** Job list plus start/cancel actions with cache invalidation. */
export function useAnalysisJobs(limit = 50) {
  const client = useQueryClient();

  const jobs = useQuery({
    queryKey: queryKeys.jobs(limit),
    queryFn: () => api.jobs(limit),
    refetchInterval: 5_000,
  });

  const start = useMutation({
    mutationFn: (args: MemoryAnalysisArgs) =>
      api.startMemoryAnalysis(args.evidencePath, args.inventoryPath, args.outputPath),
    onSuccess: () => {
      void client.invalidateQueries({ queryKey: ["jobs"] });
      void client.invalidateQueries({ queryKey: queryKeys.dashboard });
    },
  });

  const cancel = useMutation({
    mutationFn: (id: string) => api.cancelJob(id),
    onSuccess: () => {
      void client.invalidateQueries({ queryKey: ["jobs"] });
      void client.invalidateQueries({ queryKey: queryKeys.dashboard });
    },
  });

  return { jobs, start, cancel };
}
