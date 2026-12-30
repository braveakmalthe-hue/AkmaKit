import { CheckCircle2, Layers, Plug, ShieldCheck } from "lucide-react";
import { Badge } from "@/components/ui/badge";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import type { AppInfoState } from "@/types/app-info";

const WORKING_NOW = [
  "Desktop shell with eight navigation areas",
  "Light, dark, and system theme support",
  "Native get_app_info command over Tauri IPC",
  "Minimal capability set with no filesystem or shell access",
];

const NEXT_MILESTONES = [
  "System detection",
  "Core backend infrastructure",
  "JDK management",
  "Android SDK management",
  "Environment management",
];

export function DashboardPage({ appInfo }: { appInfo: AppInfoState }) {
  const connected = appInfo.status === "connected" && appInfo.data !== null;
  const appName = appInfo.data?.name ?? "AkmaKit";
  const appVersion = appInfo.data?.version;
  const backendLabel = connected && appVersion ? `Native bridge v${appVersion}` : "Native bridge not connected";

  return (
    <div className="space-y-6">
      <section className="rounded-xl border border-border bg-card p-6 shadow-sm sm:p-8">
        <div className="flex flex-col gap-5 lg:flex-row lg:items-end lg:justify-between">
          <div className="max-w-2xl space-y-3">
            <Badge variant="secondary">Phase 2 · Desktop foundation</Badge>
            <h2 className="text-2xl font-semibold tracking-tight sm:text-3xl">
              Everything you need. One toolkit.
            </h2>
            <p className="text-sm leading-relaxed text-muted-foreground sm:text-base">
              AkmaKit brings Android toolchain setup, environment management, device checks, and
              diagnostics into one desktop window. This scaffold establishes the application shell
              and native bridge for the modules that follow.
            </p>
          </div>

          <div className="flex shrink-0 items-center gap-3 rounded-lg border border-border bg-muted/50 px-4 py-3">
            <span className="flex size-10 items-center justify-center rounded-lg bg-primary/10 text-primary">
              <Plug className="size-5" aria-hidden="true" />
            </span>
            <div>
              <p className="text-sm font-medium">{connected ? appName : "AkmaKit"}</p>
              <p className="text-xs text-muted-foreground">{backendLabel}</p>
            </div>
          </div>
        </div>
      </section>

      <div className="grid gap-4 lg:grid-cols-3">
        <Card>
          <CardHeader>
            <div className="flex items-start justify-between gap-3">
              <div className="flex items-center gap-2.5">
                <Plug className="size-4 text-primary" aria-hidden="true" />
                <CardTitle>IPC demonstration</CardTitle>
              </div>
              <Badge variant={connected ? "success" : appInfo.status === "loading" ? "secondary" : "destructive"}>
                {connected ? "Connected" : appInfo.status === "loading" ? "Connecting" : "Unavailable"}
              </Badge>
            </div>
            <CardDescription>Live application metadata from the Rust backend.</CardDescription>
          </CardHeader>
          <CardContent>
            <dl className="space-y-3 text-sm">
              <div className="flex items-center justify-between gap-3">
                <dt className="text-muted-foreground">Command</dt>
                <dd className="font-mono text-xs">get_app_info</dd>
              </div>
              <div className="flex items-center justify-between gap-3">
                <dt className="text-muted-foreground">Name</dt>
                <dd className="font-medium">{appInfo.data?.name ?? "—"}</dd>
              </div>
              <div className="flex items-center justify-between gap-3">
                <dt className="text-muted-foreground">Version</dt>
                <dd className="font-mono text-xs">{appVersion ?? "—"}</dd>
              </div>
            </dl>

            {appInfo.status === "unavailable" && (
              <p className="mt-4 rounded-md bg-muted px-3 py-2 text-xs leading-relaxed text-muted-foreground">
                Open the AkmaKit desktop window to reach the Rust backend.
                {appInfo.error ? (
                  <span className="mt-1 block break-words font-mono text-[11px]">{appInfo.error}</span>
                ) : null}
              </p>
            )}
          </CardContent>
        </Card>

        <Card>
          <CardHeader>
            <div className="flex items-start justify-between gap-3">
              <div className="flex items-center gap-2.5">
                <Layers className="size-4 text-primary" aria-hidden="true" />
                <CardTitle>Current milestone</CardTitle>
              </div>
              <Badge>Active</Badge>
            </div>
            <CardDescription>Phase 2 builds the desktop foundation only.</CardDescription>
          </CardHeader>
          <CardContent className="space-y-3 text-sm leading-relaxed text-muted-foreground">
            <p>The window, navigation, themes, and first IPC command are in place.</p>
            <p>Installation, detection, and environment changes are not implemented yet.</p>
          </CardContent>
        </Card>

        <Card>
          <CardHeader>
            <div className="flex items-start justify-between gap-3">
              <div className="flex items-center gap-2.5">
                <ShieldCheck className="size-4 text-primary" aria-hidden="true" />
                <CardTitle>Toolchain modules</CardTitle>
              </div>
              <Badge variant="secondary">Planned</Badge>
            </div>
            <CardDescription>No toolchain actions are active in this scaffold.</CardDescription>
          </CardHeader>
          <CardContent className="text-sm leading-relaxed text-muted-foreground">
            JDK, Android SDK, environment, devices, and diagnostics will arrive in later milestones.
          </CardContent>
        </Card>
      </div>

      <div className="grid gap-4 lg:grid-cols-2">
        <Card>
          <CardHeader>
            <CardTitle>Working in this scaffold</CardTitle>
          </CardHeader>
          <CardContent>
            <ul className="space-y-3 text-sm">
              {WORKING_NOW.map((item) => (
                <li key={item} className="flex gap-2.5">
                  <CheckCircle2 className="mt-0.5 size-4 shrink-0 text-success" aria-hidden="true" />
                  <span>{item}</span>
                </li>
              ))}
            </ul>
          </CardContent>
        </Card>

        <Card>
          <CardHeader>
            <CardTitle>Next milestones</CardTitle>
            <CardDescription>Work continues in small, reviewable phases.</CardDescription>
          </CardHeader>
          <CardContent>
            <ol className="space-y-3 text-sm">
              {NEXT_MILESTONES.map((item, index) => (
                <li key={item} className="flex items-center gap-3">
                  <span className="flex size-6 shrink-0 items-center justify-center rounded-full bg-muted font-mono text-[11px] text-muted-foreground">
                    {index + 1}
                  </span>
                  <span>{item}</span>
                </li>
              ))}
            </ol>
          </CardContent>
        </Card>
      </div>
    </div>
  );
}
