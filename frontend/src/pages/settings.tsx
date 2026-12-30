import { Monitor, Moon, Sun, type LucideIcon } from "lucide-react";
import { Badge } from "@/components/ui/badge";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { useTheme } from "@/hooks/use-theme";
import { cn } from "@/lib/utils";
import type { AppInfoState } from "@/types/app-info";
import type { Theme } from "@/types/theme";

const THEME_OPTIONS = [
  {
    value: "light",
    label: "Light",
    description: "Bright interface for well-lit spaces.",
    icon: Sun,
  },
  {
    value: "dark",
    label: "Dark",
    description: "Low-glare interface for dim spaces.",
    icon: Moon,
  },
  {
    value: "system",
    label: "System",
    description: "Follow the operating system setting.",
    icon: Monitor,
  },
] satisfies Array<{
  value: Theme;
  label: string;
  description: string;
  icon: LucideIcon;
}>;

export function SettingsPage({ appInfo }: { appInfo: AppInfoState }) {
  const { theme, resolvedTheme, setTheme } = useTheme();

  const backendBadge =
    appInfo.status === "connected" ? (
      <Badge variant="success">Connected</Badge>
    ) : appInfo.status === "loading" ? (
      <Badge variant="secondary">Loading</Badge>
    ) : (
      <Badge variant="destructive">Unavailable</Badge>
    );

  return (
    <div className="space-y-6">
      <Card>
        <CardHeader>
          <CardTitle>Appearance</CardTitle>
          <CardDescription>
            Choose a theme for the application window. The choice is saved on this device.
          </CardDescription>
        </CardHeader>
        <CardContent className="space-y-4">
          <div className="grid gap-3 sm:grid-cols-3">
            {THEME_OPTIONS.map((option) => {
              const Icon = option.icon;
              const selected = theme === option.value;

              return (
                <button
                  key={option.value}
                  type="button"
                  aria-pressed={selected}
                  onClick={() => setTheme(option.value)}
                  className={cn(
                    "flex items-start gap-3 rounded-lg border p-3 text-left transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring",
                    selected
                      ? "border-primary bg-primary/5"
                      : "border-border hover:bg-muted/60",
                  )}
                >
                  <Icon
                    className={cn("mt-0.5 size-4 shrink-0", selected ? "text-primary" : "text-muted-foreground")}
                    aria-hidden="true"
                  />
                  <span className="min-w-0">
                    <span className="block text-sm font-medium">{option.label}</span>
                    <span className="mt-0.5 block text-xs leading-relaxed text-muted-foreground">
                      {option.description}
                    </span>
                  </span>
                </button>
              );
            })}
          </div>
          <p className="text-xs text-muted-foreground">
            Active appearance: <span className="font-medium text-foreground">{resolvedTheme}</span>
          </p>
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle>Application</CardTitle>
          <CardDescription>Details reported by the native Tauri backend.</CardDescription>
        </CardHeader>
        <CardContent>
          <dl className="divide-y divide-border text-sm">
            <div className="flex items-center justify-between gap-4 py-3 first:pt-0">
              <dt className="text-muted-foreground">Name</dt>
              <dd className="font-medium">{appInfo.data?.name ?? "Not available"}</dd>
            </div>
            <div className="flex items-center justify-between gap-4 py-3">
              <dt className="text-muted-foreground">Version</dt>
              <dd className="font-mono text-xs">{appInfo.data?.version ?? "Not available"}</dd>
            </div>
            <div className="flex items-center justify-between gap-4 py-3">
              <dt className="text-muted-foreground">Backend status</dt>
              <dd>{backendBadge}</dd>
            </div>
            <div className="flex items-center justify-between gap-4 py-3 last:pb-0">
              <dt className="text-muted-foreground">Desktop shell</dt>
              <dd className="font-medium">Tauri 2</dd>
            </div>
          </dl>
          {appInfo.status === "unavailable" && (
            <p className="mt-3 rounded-md bg-muted px-3 py-2 text-xs leading-relaxed text-muted-foreground">
              The application details are read from the Rust backend. Open the AkmaKit desktop
              window to make the IPC connection available.
            </p>
          )}
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <CardTitle>More settings later</CardTitle>
          <CardDescription>
            Toolchain locations, environment backups, and other module settings will appear when
            those features exist.
          </CardDescription>
        </CardHeader>
        <CardContent className="text-sm leading-relaxed text-muted-foreground">
          No other settings can be changed in this scaffold.
        </CardContent>
      </Card>
    </div>
  );
}
