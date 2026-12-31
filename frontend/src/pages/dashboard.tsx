import { CheckCircle2, Layers, Loader2, Monitor, Plug, ShieldCheck } from "lucide-react";
import { RefreshDetectionButton } from "@/components/system/detection-methods";
import { Badge } from "@/components/ui/badge";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import type { AppInfoState } from "@/types/app-info";
import type { SystemReport, SystemReportState } from "@/types/system-report";

const WORKING_NOW = [
  "Read-only OS, distribution, architecture, desktop and shell detection",
  "Java, Android SDK, adb and fastboot discovery",
  "Safe environment and PATH inspection with no secret exposure",
  "One minimal get_system_report command over Tauri IPC",
];

const NEXT_MILESTONES = [
  "Core backend infrastructure",
  "JDK management",
  "Android SDK management",
  "Environment management",
  "Reliability and diagnostics",
];

function distributionLabel(report: SystemReport): string {
  const distro = report.operatingSystem.distribution;
  if (!distro) {
    return report.operatingSystem.family === "linux"
      ? "Distribution unknown"
      : "Not applicable";
  }
  return distro.prettyName ?? distro.name ?? distro.id ?? "Distribution unknown";
}

function desktopLabel(report: SystemReport): string {
  const desktop = report.desktopEnvironment;
  const parts = [desktop.name, desktop.sessionType, desktop.displayServer].filter(
    (value): value is string => Boolean(value),
  );
  return parts.length > 0 ? parts.join(" · ") : "Not detected";
}

function javaLabel(report: SystemReport): string {
  const installations = report.java.installations;
  if (installations.length === 0) {
    return "Not detected";
  }
  const latest = installations.find((item) => item.majorVersion !== null) ?? installations[0];
  const version = latest.version ?? "version unknown";
  const extra = installations.length > 1 ? ` (+${installations.length - 1} more)` : "";
  return `${version}${extra}`;
}

function sdkLabel(report: SystemReport): string {
  const locations = report.androidSdk.locations;
  if (locations.length === 0) {
    return "Not detected";
  }
  const valid = locations.filter((location) => location.status === "valid").length;
  if (valid === 0) {
    return `${locations.length} path${locations.length === 1 ? "" : "s"}, none valid`;
  }
  return `${valid} valid location${valid === 1 ? "" : "s"}`;
}

function toolLabel(report: SystemReport, key: "adb" | "fastboot"): string {
  const tool = report.platformTools[key];
  if (!tool.found) {
    return "Not found";
  }
  return tool.version ?? "Version unknown";
}

function SummaryItem({ label, value }: { label: string; value: string }) {
  return (
    <div className="rounded-lg border border-border bg-muted/30 px-3 py-2.5">
      <dt className="text-xs text-muted-foreground">{label}</dt>
      <dd className="mt-1 break-words text-sm font-medium" title={value}>
        {value}
      </dd>
    </div>
  );
}

function SystemOverviewCard({ report }: { report: SystemReportState }) {
  const data = report.data;
  const statusBadge =
    report.status === "ready" ? (
      <Badge variant="success">Detected</Badge>
    ) : report.status === "loading" ? (
      <Badge variant="secondary">Detecting</Badge>
    ) : (
      <Badge variant="destructive">Unavailable</Badge>
    );

  return (
    <Card>
      <CardHeader>
        <div className="flex flex-wrap items-start justify-between gap-3">
          <div className="flex items-center gap-2.5">
            <Monitor className="size-4 text-primary" aria-hidden="true" />
            <CardTitle>System overview</CardTitle>
          </div>
          <div className="flex items-center gap-2">
            {statusBadge}
            <RefreshDetectionButton
              refreshing={report.refreshing}
              onRefresh={report.refresh}
              disabled={report.status === "loading"}
            />
          </div>
        </div>
        <CardDescription>
          Live results from the read-only detection command. AkmaKit does not change your system.
        </CardDescription>
      </CardHeader>
      <CardContent>
        {report.status === "loading" && (
          <div className="flex items-center gap-2.5 rounded-lg bg-muted/50 px-3 py-4 text-sm text-muted-foreground">
            <Loader2 className="size-4 animate-spin" aria-hidden="true" />
            Detecting operating system and developer tools…
          </div>
        )}

        {report.status === "error" && (
          <div className="rounded-lg border border-destructive/30 bg-destructive/5 px-3 py-3 text-sm">
            <p className="font-medium text-destructive">System detection is unavailable.</p>
            <p className="mt-1 text-xs leading-relaxed text-muted-foreground">
              Open the AkmaKit desktop window to reach the Rust backend.
            </p>
            {report.error && (
              <p className="mt-2 break-words font-mono text-[11px] text-muted-foreground">
                {report.error}
              </p>
            )}
          </div>
        )}

        {report.status === "ready" && data && (
          <dl className="grid gap-3 sm:grid-cols-2 xl:grid-cols-3">
            <SummaryItem
              label="Operating system"
              value={`${data.operatingSystem.name}${data.operatingSystem.version ? ` ${data.operatingSystem.version}` : ""}`}
            />
            <SummaryItem label="Distribution" value={distributionLabel(data)} />
            <SummaryItem label="Architecture" value={data.operatingSystem.architecture} />
            <SummaryItem label="Desktop and session" value={desktopLabel(data)} />
            <SummaryItem
              label="Shell"
              value={data.shell.name ?? "Not detected"}
            />
            <SummaryItem label="Java" value={javaLabel(data)} />
            <SummaryItem label="Android SDK" value={sdkLabel(data)} />
            <SummaryItem label="ADB" value={toolLabel(data, "adb")} />
            <SummaryItem label="Fastboot" value={toolLabel(data, "fastboot")} />
          </dl>
        )}
      </CardContent>
    </Card>
  );
}

export function DashboardPage({
  appInfo,
  report,
}: {
  appInfo: AppInfoState;
  report: SystemReportState;
}) {
  const connected = appInfo.status === "connected" && appInfo.data !== null;
  const appName = appInfo.data?.name ?? "AkmaKit";
  const appVersion = appInfo.data?.version;
  const backendLabel = connected && appVersion ? `Native bridge v${appVersion}` : "Native bridge not connected";

  return (
    <div className="space-y-6">
      <section className="rounded-xl border border-border bg-card p-6 shadow-sm sm:p-8">
        <div className="flex flex-col gap-5 lg:flex-row lg:items-end lg:justify-between">
          <div className="max-w-2xl space-y-3">
            <Badge variant="secondary">Phase 3 · System detection</Badge>
            <h2 className="text-2xl font-semibold tracking-tight sm:text-3xl">
              Everything you need. One toolkit.
            </h2>
            <p className="text-sm leading-relaxed text-muted-foreground sm:text-base">
              AkmaKit can now inspect your operating system, shell, Java, Android SDK and platform
              tools without changing anything. Installation and environment changes arrive in later
              milestones.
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

      <SystemOverviewCard report={report} />

      <div className="grid gap-4 lg:grid-cols-3">
        <Card>
          <CardHeader>
            <div className="flex items-start justify-between gap-3">
              <div className="flex items-center gap-2.5">
                <Plug className="size-4 text-primary" aria-hidden="true" />
                <CardTitle>Native bridge</CardTitle>
              </div>
              <Badge variant={connected ? "success" : appInfo.status === "loading" ? "secondary" : "destructive"}>
                {connected ? "Connected" : appInfo.status === "loading" ? "Connecting" : "Unavailable"}
              </Badge>
            </div>
            <CardDescription>Application metadata from the Rust backend.</CardDescription>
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
            <CardDescription>Phase 3 adds read-only system detection.</CardDescription>
          </CardHeader>
          <CardContent className="space-y-3 text-sm leading-relaxed text-muted-foreground">
            <p>
              Detection covers the OS, desktop session, shell, Java installations, Android SDK
              locations, adb, fastboot and relevant environment variables.
            </p>
            <p>Installation, downloads and environment changes are not implemented yet.</p>
          </CardContent>
        </Card>

        <Card>
          <CardHeader>
            <div className="flex items-start justify-between gap-3">
              <div className="flex items-center gap-2.5">
                <ShieldCheck className="size-4 text-primary" aria-hidden="true" />
                <CardTitle>Read-only safety</CardTitle>
              </div>
              <Badge variant="secondary">No changes</Badge>
            </div>
            <CardDescription>Detection does not need elevation or system writes.</CardDescription>
          </CardHeader>
          <CardContent className="text-sm leading-relaxed text-muted-foreground">
            Reports only read files, environment variables and standard version commands. No sudo,
            no PATH edits and no shell file changes.
          </CardContent>
        </Card>
      </div>

      <div className="grid gap-4 lg:grid-cols-2">
        <Card>
          <CardHeader>
            <CardTitle>Working in this milestone</CardTitle>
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
