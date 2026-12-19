import { useEffect } from "react";
import { RouterProvider } from "react-router-dom";
import { useQuery } from "@tanstack/react-query";
import { api, queryKeys } from "../services/queries";
import { applyTheme } from "../lib/theme";
import { AppProviders } from "./providers";
import { router } from "./router";

/** Keeps the document theme in sync with persisted backend settings. */
function ThemeSync() {
  const settings = useQuery({
    queryKey: queryKeys.settings,
    queryFn: api.settings,
    staleTime: 60_000,
  });

  useEffect(() => {
    if (settings.data) {
      applyTheme(settings.data.theme);
    }
  }, [settings.data]);

  return null;
}

export function App() {
  return (
    <AppProviders>
      <ThemeSync />
      <RouterProvider router={router} />
    </AppProviders>
  );
}
