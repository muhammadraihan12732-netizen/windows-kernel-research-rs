import { useState } from "react";
import { Outlet } from "react-router-dom";
import { ApplicationSidebar } from "../components/ApplicationSidebar";
import { ApplicationHeader } from "../components/ApplicationHeader";
import { SidebarLayout } from "./SidebarLayout";

export function AppLayout() {
  const [mobileOpen, setMobileOpen] = useState(false);

  return (
    <SidebarLayout
      sidebar={<ApplicationSidebar />}
      mobileSidebar={<ApplicationSidebar onNavigate={() => setMobileOpen(false)} />}
      mobileOpen={mobileOpen}
      onCloseMobile={() => setMobileOpen(false)}
      header={<ApplicationHeader onOpenNavigation={() => setMobileOpen(true)} />}
    >
      <Outlet />
    </SidebarLayout>
  );
}
