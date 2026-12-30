import { useEffect, type ReactNode } from "react";
import { AppHeader } from "@/components/layout/app-header";
import { Sidebar } from "@/components/layout/sidebar";
import type { AppInfoState } from "@/types/app-info";
import type { NavItem } from "@/lib/navigation";
import type { PageId } from "@/types/navigation";

interface AppShellProps {
  activeItem: NavItem;
  appInfo: AppInfoState;
  mobileOpen: boolean;
  onMobileOpenChange: (open: boolean) => void;
  onNavigate: (page: PageId) => void;
  children: ReactNode;
}

export function AppShell({
  activeItem,
  appInfo,
  mobileOpen,
  onMobileOpenChange,
  onNavigate,
  children,
}: AppShellProps) {
  useEffect(() => {
    if (!mobileOpen) {
      return;
    }

    const handleKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        onMobileOpenChange(false);
      }
    };

    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [mobileOpen, onMobileOpenChange]);

  const handleCloseMobile = () => onMobileOpenChange(false);

  return (
    <div className="flex h-screen overflow-hidden bg-background text-foreground">
      <aside className="hidden h-full shrink-0 md:flex">
        <Sidebar
          activePage={activeItem.id}
          appInfo={appInfo}
          onNavigate={onNavigate}
          onCloseMobile={handleCloseMobile}
        />
      </aside>

      {mobileOpen && (
        <div className="fixed inset-0 z-50 md:hidden">
          <button
            type="button"
            className="absolute inset-0 bg-black/50"
            onClick={handleCloseMobile}
            aria-label="Close navigation"
          />
          <div className="relative h-full w-64 max-w-[85vw] shadow-xl">
            <Sidebar
              activePage={activeItem.id}
              appInfo={appInfo}
              onNavigate={onNavigate}
              onCloseMobile={handleCloseMobile}
            />
          </div>
        </div>
      )}

      <div className="flex min-w-0 flex-1 flex-col">
        <AppHeader
          title={activeItem.label}
          description={activeItem.description}
          appInfo={appInfo}
          onOpenNavigation={() => onMobileOpenChange(true)}
        />
        <main className="flex-1 overflow-y-auto">
          <div className="mx-auto w-full max-w-6xl px-4 py-6 sm:px-6 lg:px-8">{children}</div>
        </main>
      </div>
    </div>
  );
}
