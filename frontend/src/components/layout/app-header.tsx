import { CircleDashed, Menu, Moon, Sun, Wifi, WifiOff } from "lucide-react";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { useTheme } from "@/hooks/use-theme";
import type { AppInfoState } from "@/types/app-info";

interface AppHeaderProps {
  title: string;
  description: string;
  appInfo: AppInfoState;
  onOpenNavigation: () => void;
}

function BackendStatusBadge({ appInfo }: { appInfo: AppInfoState }) {
  if (appInfo.status === "connected") {
    return (
      <Badge variant="success" title="The native get_app_info command responded.">
        <Wifi aria-hidden="true" />
        Rust IPC connected
      </Badge>
    );
  }

  if (appInfo.status === "loading") {
    return (
      <Badge variant="secondary">
        <CircleDashed aria-hidden="true" />
        Connecting to backend
      </Badge>
    );
  }

  return (
    <Badge variant="outline" title="Open the desktop window to reach the Rust backend.">
      <WifiOff aria-hidden="true" />
      Backend unavailable
    </Badge>
  );
}

function ThemeToggle() {
  const { resolvedTheme, setTheme } = useTheme();
  const nextTheme = resolvedTheme === "dark" ? "light" : "dark";

  return (
    <Button
      type="button"
      variant="outline"
      size="icon"
      onClick={() => setTheme(nextTheme)}
      aria-label={`Switch to ${nextTheme} theme`}
      title={`Switch to ${nextTheme} theme`}
    >
      {resolvedTheme === "dark" ? <Sun aria-hidden="true" /> : <Moon aria-hidden="true" />}
    </Button>
  );
}

export function AppHeader({ title, description, appInfo, onOpenNavigation }: AppHeaderProps) {
  return (
    <header className="flex min-h-16 shrink-0 flex-wrap items-center justify-between gap-3 border-b border-border bg-background px-4 py-3 sm:px-6 lg:px-8">
      <div className="flex min-w-0 flex-1 items-start gap-3">
        <Button
          type="button"
          variant="ghost"
          size="icon"
          className="md:hidden"
          onClick={onOpenNavigation}
          aria-label="Open navigation"
        >
          <Menu aria-hidden="true" />
        </Button>
        <div className="min-w-0">
          <h1 id="page-title" className="truncate text-lg font-semibold tracking-tight sm:text-xl">
            {title}
          </h1>
          <p className="mt-0.5 hidden text-sm text-muted-foreground sm:block">{description}</p>
        </div>
      </div>

      <div className="flex shrink-0 items-center gap-2">
        <BackendStatusBadge appInfo={appInfo} />
        <ThemeToggle />
      </div>
    </header>
  );
}
