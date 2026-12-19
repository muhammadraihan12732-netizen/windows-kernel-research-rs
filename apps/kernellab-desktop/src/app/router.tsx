import { createHashRouter } from "react-router-dom";
import { AppLayout } from "../layouts/AppLayout";
import { DashboardPage } from "../pages/DashboardPage";
import { IoctlWorkbenchPage } from "../pages/IoctlWorkbenchPage";
import { DriverInventoryPage } from "../pages/DriverInventoryPage";
import { DriverIntegrityPage } from "../pages/DriverIntegrityPage";
import { MemoryForensicsPage } from "../pages/MemoryForensicsPage";
import { FindingsExplorerPage } from "../pages/FindingsExplorerPage";
import { AnalysisHistoryPage } from "../pages/AnalysisHistoryPage";
import { EvidenceManagerPage } from "../pages/EvidenceManagerPage";
import { ReportsPage } from "../pages/ReportsPage";
import { SettingsPage } from "../pages/SettingsPage";

// Hash routing keeps deep links working inside the Tauri webview.
export const router = createHashRouter([
  {
    path: "/",
    element: <AppLayout />,
    children: [
      { index: true, element: <DashboardPage /> },
      { path: "ioctl", element: <IoctlWorkbenchPage /> },
      { path: "drivers", element: <DriverInventoryPage /> },
      { path: "integrity", element: <DriverIntegrityPage /> },
      { path: "memory", element: <MemoryForensicsPage /> },
      { path: "findings", element: <FindingsExplorerPage /> },
      { path: "history", element: <AnalysisHistoryPage /> },
      { path: "evidence", element: <EvidenceManagerPage /> },
      { path: "reports", element: <ReportsPage /> },
      { path: "settings", element: <SettingsPage /> },
    ],
  },
]);
