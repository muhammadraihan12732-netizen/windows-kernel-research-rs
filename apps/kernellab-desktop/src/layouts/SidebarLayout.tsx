import { useEffect, type ReactNode } from "react";

export function SidebarLayout({
  sidebar,
  header,
  children,
  mobileSidebar,
  mobileOpen = false,
  onCloseMobile,
}: {
  sidebar: ReactNode;
  header: ReactNode;
  children: ReactNode;
  mobileSidebar?: ReactNode;
  mobileOpen?: boolean;
  onCloseMobile?: () => void;
}) {
  useEffect(() => {
    if (!mobileOpen || !onCloseMobile) return;
    const handler = (event: KeyboardEvent) => {
      if (event.key === "Escape") onCloseMobile();
    };
    window.addEventListener("keydown", handler);
    return () => window.removeEventListener("keydown", handler);
  }, [mobileOpen, onCloseMobile]);

  return (
    <div className="flex min-h-screen bg-base">
      <a
        href="#main-content"
        className="sr-only z-[60] rounded-lg border border-cyan/40 bg-panel px-3 py-2 text-sm text-ink focus:not-sr-only focus:fixed focus:left-4 focus:top-4"
      >
        Skip to main content
      </a>

      <div className="sticky top-0 hidden h-screen lg:block">{sidebar}</div>

      {mobileOpen && mobileSidebar ? (
        <div
          id="mobile-navigation"
          className="fixed inset-0 z-50 lg:hidden"
          role="dialog"
          aria-modal="true"
          aria-label="Navigation"
        >
          <button
            type="button"
            aria-label="Close navigation"
            className="absolute inset-0 h-full w-full cursor-default bg-black/60 backdrop-blur-sm"
            onClick={onCloseMobile}
          />
          <div className="absolute inset-y-0 left-0 z-10 overflow-y-auto border-r border-line bg-panel shadow-2xl">
            {mobileSidebar}
          </div>
        </div>
      ) : null}

      <div className="flex min-w-0 flex-1 flex-col">
        {header}
        <main id="main-content" className="flex-1 p-4 sm:p-5">
          <div className="mx-auto w-full max-w-[1500px]">{children}</div>
        </main>
      </div>
    </div>
  );
}
