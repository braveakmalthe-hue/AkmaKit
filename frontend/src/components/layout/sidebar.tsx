import { BrandMark } from "@/components/layout/brand-mark";
import { Separator } from "@/components/ui/separator";
import { NAV_GROUPS, NAV_ITEMS } from "@/lib/navigation";
import { cn } from "@/lib/utils";
import type { AppInfoState } from "@/types/app-info";
import type { PageId } from "@/types/navigation";

interface SidebarProps {
  activePage: PageId;
  appInfo: AppInfoState;
  onNavigate: (page: PageId) => void;
  onCloseMobile: () => void;
}

export function Sidebar({ activePage, appInfo, onNavigate, onCloseMobile }: SidebarProps) {
  return (
    <div className="flex h-full w-64 shrink-0 flex-col border-r border-sidebar-border bg-sidebar text-sidebar-foreground">
      <div className="flex h-16 shrink-0 items-center gap-3 px-5">
        <BrandMark className="size-8 shrink-0" />
        <div className="min-w-0">
          <p className="truncate text-sm font-semibold tracking-tight text-sidebar-foreground">AkmaKit</p>
          <p className="truncate text-[11px] text-sidebar-muted">Desktop toolkit</p>
        </div>
      </div>

      <Separator className="bg-sidebar-border" />

      <nav aria-label="Primary navigation" className="flex-1 overflow-y-auto px-3 py-4">
        {NAV_GROUPS.map((group) => (
          <div key={group} className="mb-6 last:mb-0">
            <p className="px-2 pb-2 text-[11px] font-semibold uppercase tracking-wider text-sidebar-muted">
              {group}
            </p>
            <ul className="space-y-1">
              {NAV_ITEMS.filter((item) => item.group === group).map((item) => {
                const active = item.id === activePage;
                const Icon = item.icon;

                return (
                  <li key={item.id}>
                    <button
                      type="button"
                      onClick={() => {
                        onNavigate(item.id);
                        onCloseMobile();
                      }}
                      aria-current={active ? "page" : undefined}
                      title={item.description}
                      className={cn(
                        "flex w-full items-center gap-3 rounded-lg px-3 py-2.5 text-left text-sm transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-sidebar-ring",
                        active
                          ? "bg-sidebar-accent font-medium text-sidebar-accent-foreground"
                          : "text-sidebar-muted hover:bg-sidebar-accent/60 hover:text-sidebar-foreground",
                      )}
                    >
                      <Icon
                        className={cn(
                          "size-4 shrink-0",
                          active ? "text-sidebar-primary" : "text-sidebar-muted",
                        )}
                        aria-hidden="true"
                      />
                      <span className="min-w-0">{item.label}</span>
                    </button>
                  </li>
                );
              })}
            </ul>
          </div>
        ))}
      </nav>

      <div className="shrink-0 border-t border-sidebar-border p-4">
        <div className="flex items-center justify-between gap-2 text-xs">
          <span className="text-sidebar-muted">Phase 2 scaffold</span>
          <span className="font-mono text-sidebar-muted">
            {appInfo.data ? `v${appInfo.data.version}` : "—"}
          </span>
        </div>
        <p className="mt-2 text-[11px] leading-relaxed text-sidebar-muted">
          Everything you need. One toolkit.
        </p>
      </div>
    </div>
  );
}
