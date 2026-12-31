import type { ReactNode } from "react";
import {
  Coffee,
  Loader2,
  Monitor,
  ShieldCheck,
  Smartphone,
  Terminal,
} from "lucide-react";
import { RefreshDetectionButton } from "@/components/system/detection-methods";
import { EnvironmentSummary } from "@/components/system/environment-summary";
import { IssueList } from "@/components/system/issue-list";
import { PlanningNotice } from "@/components/planning-notice";
import { Badge } from "@/components/ui/badge";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import type {
  AndroidSdkDetection,
  AndroidSdkLocation,
  JavaDetection,
  PlatformToolsDetection,
  SdkPathStatus,
  SystemReportState,
  ToolDetection,
} from "@/types/system-report";

const SDK_STATUS: Record<
  SdkPathStatus,
  { label: string; variant: "success" | "destructive" }
> = {
  valid: { label: "Valid", variant: "success" },
  missing: { label: "Missing", variant: "destructive" },
  notADirectory: { label: "Not a directory", variant: "destructive" },
  inaccessible: { label: "Inaccessible", variant: "destructive" },
};

function DetailRow({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="flex flex-col gap-1 py-3 first:pt-0 last:pb-0 sm:flex-row sm:items-start sm:justify-between sm:gap-6">
      <dt className="shrink-0 text-sm text-muted-foreground">{label}</dt>
      <dd className="min-w-0 break-words text-sm sm:text-right">{children}</dd>
    </div>
  );
}

function boolLabel(value: boolean, present: string, absent: string) {
  return value ? (
    <Badge variant="success">{present}</Badge>
  ) : (
    <Badge variant="secondary">{absent}</Badge>
  );
}

function JavaCard({ java }: { java: JavaDetection }) {
  return (
    <Card>
      <CardHeader>
        <div className="flex items-start justify-between gap-3">
          <div className="flex items-center gap-2.5">
            <Coffee className="size-4 text-primary" aria-hidden="true" />
            <CardTitle>Java</CardTitle>
          </div>
          <Badge variant={java.installations.length > 0 ? "success" : "secondary"}>
            {java.installations.length} installation{java.installations.length === 1 ? "" : "s"}
          </Badge>
        </div>
        <CardDescription>Detected Java runtimes and the active JAVA_HOME.</CardDescription>
      </CardHeader>
      <CardContent className="space-y-4">
        <dl className="divide-y divide-border text-sm">
          <DetailRow label="JAVA_HOME">
            {java.javaHome ? (
              <div className="space-y-1">
                <p className="break-all font-mono text-xs">{java.javaHome.value}</p>
                <Badge variant={java.javaHome.valid ? "success" : "destructive"}>
                  {java.javaHome.valid ? "Valid" : "Invalid"}
                </Badge>
                {java.javaHome.executable && (
                  <p className="break-all font-mono text-[11px] text-muted-foreground">
                    {java.javaHome.executable}
                  </p>
                )}
                {java.javaHome.issue && (
                  <p className="text-xs text-muted-foreground">{java.javaHome.issue}</p>
                )}
              </div>
            ) : (
              <span className="text-muted-foreground">Not set</span>
            )}
          </DetailRow>
          <DetailRow label="Java on PATH">
            {java.pathJava ? (
              <span className="break-all font-mono text-xs">{java.pathJava}</span>
            ) : (
              <span className="text-muted-foreground">Not found</span>
            )}
          </DetailRow>
        </dl>

        {java.installations.length === 0 ? (
          <p className="rounded-md bg-muted px-3 py-2 text-sm text-muted-foreground">
            No Java installations were detected.
          </p>
        ) : (
          <ul className="space-y-3">
            {java.installations.map((installation) => (
              <li
                key={installation.executable}
                className="rounded-lg border border-border p-3 text-sm"
              >
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <p className="font-medium">
                    {installation.version
                      ? `Java ${installation.version}`
                      : "Version unknown"}
                  </p>
                  <div className="flex flex-wrap gap-1.5">
                    {installation.majorVersion !== null && (
                      <Badge variant="outline">Major {installation.majorVersion}</Badge>
                    )}
                    {installation.sources.map((source) => (
                      <Badge key={source} variant="secondary">
                        {source}
                      </Badge>
                    ))}
                  </div>
                </div>
                <dl className="mt-2 space-y-1 text-xs text-muted-foreground">
                  <div className="break-all">
                    <dt className="inline text-foreground/80">Executable: </dt>
                    <dd className="inline font-mono">{installation.executable}</dd>
                  </div>
                  {installation.home && (
                    <div className="break-all">
                      <dt className="inline text-foreground/80">Home: </dt>
                      <dd className="inline font-mono">{installation.home}</dd>
                    </div>
                  )}
                  {installation.vendor && (
                    <div>
                      <dt className="inline text-foreground/80">Vendor: </dt>
                      <dd className="inline">{installation.vendor}</dd>
                    </div>
                  )}
                </dl>
              </li>
            ))}
          </ul>
        )}

        <IssueList issues={java.issues} />
      </CardContent>
    </Card>
  );
}

function SdkLocationItem({ location }: { location: AndroidSdkLocation }) {
  const status = SDK_STATUS[location.status];

  return (
    <li className="rounded-lg border border-border p-3 text-sm">
      <div className="flex flex-wrap items-start justify-between gap-2">
        <p className="min-w-0 break-all font-mono text-xs">{location.path}</p>
        <Badge variant={status.variant}>{status.label}</Badge>
      </div>
      <div className="mt-2 flex flex-wrap gap-1.5">
        {location.sources.map((source) => (
          <Badge key={source} variant="secondary">
            {source}
          </Badge>
        ))}
      </div>
      {location.status === "valid" && (
        <>
          <dl className="mt-3 grid gap-2 text-xs sm:grid-cols-3">
            <div className="flex items-center justify-between gap-2 rounded-md bg-muted/50 px-2.5 py-2">
              <dt className="text-muted-foreground">platform-tools</dt>
              <dd>{boolLabel(location.platformTools, "Present", "Missing")}</dd>
            </div>
            <div className="flex items-center justify-between gap-2 rounded-md bg-muted/50 px-2.5 py-2">
              <dt className="text-muted-foreground">adb</dt>
              <dd>{boolLabel(location.adb, "Present", "Missing")}</dd>
            </div>
            <div className="flex items-center justify-between gap-2 rounded-md bg-muted/50 px-2.5 py-2">
              <dt className="text-muted-foreground">cmdline-tools</dt>
              <dd>{boolLabel(location.cmdlineTools, "Present", "Missing")}</dd>
            </div>
          </dl>
          <dl className="mt-3 space-y-1 text-xs">
            <div>
              <dt className="inline text-muted-foreground">Platforms: </dt>
              <dd className="inline">{location.platforms.length > 0 ? location.platforms.join(", ") : "None detected"}</dd>
            </div>
            <div>
              <dt className="inline text-muted-foreground">Build-tools: </dt>
              <dd className="inline">{location.buildTools.length > 0 ? location.buildTools.join(", ") : "None detected"}</dd>
            </div>
          </dl>
        </>
      )}
      {location.issue && (
        <p className="mt-2 text-xs leading-relaxed text-muted-foreground">{location.issue}</p>
      )}
    </li>
  );
}

function AndroidSdkCard({ sdk }: { sdk: AndroidSdkDetection }) {
  return (
    <Card>
      <CardHeader>
        <div className="flex items-start justify-between gap-3">
          <div className="flex items-center gap-2.5">
            <Smartphone className="size-4 text-primary" aria-hidden="true" />
            <CardTitle>Android SDK</CardTitle>
          </div>
          <Badge variant={sdk.locations.length > 0 ? "secondary" : "outline"}>
            {sdk.locations.length} path{sdk.locations.length === 1 ? "" : "s"}
          </Badge>
        </div>
        <CardDescription>SDK locations from the environment and common install paths.</CardDescription>
      </CardHeader>
      <CardContent className="space-y-4">
        <dl className="divide-y divide-border text-sm">
          <DetailRow label="ANDROID_HOME">
            {sdk.androidHome ? (
              <span className="break-all font-mono text-xs">{sdk.androidHome}</span>
            ) : (
              <span className="text-muted-foreground">Not set</span>
            )}
          </DetailRow>
          <DetailRow label="ANDROID_SDK_ROOT">
            {sdk.androidSdkRoot ? (
              <span className="break-all font-mono text-xs">{sdk.androidSdkRoot}</span>
            ) : (
              <span className="text-muted-foreground">Not set</span>
            )}
          </DetailRow>
        </dl>

        {sdk.locations.length === 0 ? (
          <p className="rounded-md bg-muted px-3 py-2 text-sm text-muted-foreground">
            No Android SDK locations were detected.
          </p>
        ) : (
          <ul className="space-y-3">
            {sdk.locations.map((location) => (
              <SdkLocationItem key={location.path} location={location} />
            ))}
          </ul>
        )}

        <IssueList issues={sdk.issues} />
      </CardContent>
    </Card>
  );
}

function ToolItem({
  tool,
  versionLabel,
}: {
  tool: ToolDetection;
  versionLabel: string;
}) {
  return (
    <li className="rounded-lg border border-border p-3 text-sm">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <p className="font-mono text-sm font-medium">{tool.name}</p>
        <Badge variant={tool.found ? "success" : "secondary"}>
          {tool.found ? "Found" : "Not found"}
        </Badge>
      </div>
      {tool.found ? (
        <dl className="mt-2 space-y-1 text-xs">
          <div>
            <dt className="inline text-muted-foreground">{versionLabel}: </dt>
            <dd className="inline font-medium">{tool.version ?? "Unknown"}</dd>
          </div>
          {tool.executable && (
            <div className="break-all">
              <dt className="inline text-muted-foreground">Executable: </dt>
              <dd className="inline font-mono">{tool.executable}</dd>
            </div>
          )}
          {tool.locations.length > 0 && (
            <div>
              <dt className="text-muted-foreground">Locations</dt>
              <dd>
                <ul className="mt-1 space-y-1">
                  {tool.locations.map((location) => (
                    <li key={location.path} className="break-all">
                      <span className="text-muted-foreground">{location.source}: </span>
                      <span className="font-mono">{location.path}</span>
                    </li>
                  ))}
                </ul>
              </dd>
            </div>
          )}
        </dl>
      ) : (
        <p className="mt-2 text-xs text-muted-foreground">
          Not found on PATH or in a detected Android SDK.
        </p>
      )}
      <IssueList issues={tool.issues} className="mt-2" />
    </li>
  );
}

function PlatformToolsCard({ tools }: { tools: PlatformToolsDetection }) {
  return (
    <Card>
      <CardHeader>
        <div className="flex items-center gap-2.5">
          <Terminal className="size-4 text-primary" aria-hidden="true" />
          <CardTitle>Platform tools</CardTitle>
        </div>
        <CardDescription>ADB and Fastboot from PATH and detected Android SDKs.</CardDescription>
      </CardHeader>
      <CardContent>
        <ul className="space-y-3">
          <ToolItem tool={tools.adb} versionLabel="Version" />
          <ToolItem tool={tools.fastboot} versionLabel="Version" />
        </ul>
      </CardContent>
    </Card>
  );
}

export function DiagnosticsPage({ report }: { report: SystemReportState }) {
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
    <div className="space-y-6">
      <PlanningNotice title="Read-only detection is live">
        AkmaKit now inspects the system from the Rust backend. Repair actions, installers and
        environment changes are still planned for later milestones.
      </PlanningNotice>

      <Card>
        <CardHeader>
          <div className="flex flex-wrap items-start justify-between gap-3">
            <div className="flex items-center gap-2.5">
              <ShieldCheck className="size-4 text-primary" aria-hidden="true" />
              <CardTitle>System report</CardTitle>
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
            Results come from the read-only <span className="font-mono text-xs">get_system_report</span>{" "}
            command. Detection does not need root or administrator access.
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
            <dl className="grid gap-3 text-sm sm:grid-cols-2 lg:grid-cols-3">
              <div className="rounded-lg border border-border bg-muted/30 px-3 py-2.5">
                <dt className="text-xs text-muted-foreground">Operating system</dt>
                <dd className="mt-1 font-medium">
                  {data.operatingSystem.name}
                  {data.operatingSystem.version ? ` ${data.operatingSystem.version}` : ""}
                </dd>
              </div>
              <div className="rounded-lg border border-border bg-muted/30 px-3 py-2.5">
                <dt className="text-xs text-muted-foreground">Architecture</dt>
                <dd className="mt-1 font-medium">{data.operatingSystem.architecture}</dd>
              </div>
              <div className="rounded-lg border border-border bg-muted/30 px-3 py-2.5">
                <dt className="text-xs text-muted-foreground">Shell</dt>
                <dd className="mt-1 font-medium">{data.shell.name ?? "Not detected"}</dd>
              </div>
              <div className="rounded-lg border border-border bg-muted/30 px-3 py-2.5">
                <dt className="text-xs text-muted-foreground">Java installations</dt>
                <dd className="mt-1 font-medium">{data.java.installations.length}</dd>
              </div>
              <div className="rounded-lg border border-border bg-muted/30 px-3 py-2.5">
                <dt className="text-xs text-muted-foreground">Android SDK paths</dt>
                <dd className="mt-1 font-medium">{data.androidSdk.locations.length}</dd>
              </div>
              <div className="rounded-lg border border-border bg-muted/30 px-3 py-2.5">
                <dt className="text-xs text-muted-foreground">ADB · Fastboot</dt>
                <dd className="mt-1 font-medium">
                  {data.platformTools.adb.found ? "ADB found" : "ADB not found"} ·{" "}
                  {data.platformTools.fastboot.found ? "Fastboot found" : "Fastboot not found"}
                </dd>
              </div>
            </dl>
          )}
        </CardContent>
      </Card>

      {report.status === "ready" && data && (
        <>
          <Card>
            <CardHeader>
              <div className="flex items-center gap-2.5">
                <Monitor className="size-4 text-primary" aria-hidden="true" />
                <CardTitle>Operating system and session</CardTitle>
              </div>
              <CardDescription>
                OS, Linux distribution, architecture, desktop session and configured shell.
              </CardDescription>
            </CardHeader>
            <CardContent className="space-y-4">
              <dl className="divide-y divide-border text-sm">
                <DetailRow label="Operating system">
                  {data.operatingSystem.name}
                  {data.operatingSystem.version ? ` ${data.operatingSystem.version}` : ""}
                </DetailRow>
                <DetailRow label="Kernel">
                  {data.operatingSystem.kernelVersion ?? (
                    <span className="text-muted-foreground">Not reported</span>
                  )}
                </DetailRow>
                <DetailRow label="Architecture">
                  <span className="font-mono text-xs">{data.operatingSystem.architecture}</span>
                </DetailRow>
                <DetailRow label="Linux distribution">
                  {data.operatingSystem.distribution ? (
                    <div className="space-y-1">
                      <p>
                        {data.operatingSystem.distribution.prettyName ??
                          data.operatingSystem.distribution.name ??
                          "Unknown name"}
                      </p>
                      <p className="text-xs text-muted-foreground">
                        ID: {data.operatingSystem.distribution.id ?? "unknown"}
                        {data.operatingSystem.distribution.versionId
                          ? ` · Version: ${data.operatingSystem.distribution.versionId}`
                          : ""}
                        {data.operatingSystem.distribution.idLike.length > 0
                          ? ` · Like: ${data.operatingSystem.distribution.idLike.join(", ")}`
                          : ""}
                      </p>
                    </div>
                  ) : (
                    <span className="text-muted-foreground">
                      {data.operatingSystem.family === "linux"
                        ? "Unknown"
                        : "Not applicable"}
                    </span>
                  )}
                </DetailRow>
                <DetailRow label="Desktop environment">
                  {data.desktopEnvironment.name ? (
                    <div className="space-y-1">
                      <p>{data.desktopEnvironment.name}</p>
                      <p className="text-xs text-muted-foreground">
                        {data.desktopEnvironment.sessionType
                          ? `Session: ${data.desktopEnvironment.sessionType}`
                          : "Session type unknown"}
                        {data.desktopEnvironment.displayServer
                          ? ` · Display: ${data.desktopEnvironment.displayServer}`
                          : ""}
                        {data.desktopEnvironment.source
                          ? ` · From: ${data.desktopEnvironment.source}`
                          : ""}
                      </p>
                    </div>
                  ) : (
                    <span className="text-muted-foreground">Not detected</span>
                  )}
                </DetailRow>
                <DetailRow label="Shell">
                  {data.shell.path ? (
                    <div className="space-y-1">
                      <p>{data.shell.name ?? "Unknown shell"}</p>
                      <p className="break-all font-mono text-xs text-muted-foreground">
                        {data.shell.path}
                      </p>
                      {data.shell.source && (
                        <p className="text-xs text-muted-foreground">From: {data.shell.source}</p>
                      )}
                    </div>
                  ) : (
                    <span className="text-muted-foreground">Not detected</span>
                  )}
                </DetailRow>
              </dl>
              <IssueList
                issues={[
                  ...data.operatingSystem.issues,
                  ...data.desktopEnvironment.issues,
                  ...data.shell.issues,
                ]}
              />
            </CardContent>
          </Card>

          <div className="grid gap-4 lg:grid-cols-2">
            <JavaCard java={data.java} />
            <AndroidSdkCard sdk={data.androidSdk} />
          </div>

          <div className="grid gap-4 lg:grid-cols-2">
            <PlatformToolsCard tools={data.platformTools} />

            <Card>
              <CardHeader>
                <div className="flex items-center gap-2.5">
                  <Terminal className="size-4 text-primary" aria-hidden="true" />
                  <CardTitle>Environment and PATH</CardTitle>
                </div>
                <CardDescription>
                  Only whitelisted toolchain variables are shown. Unrelated environment values are
                  never exposed.
                </CardDescription>
              </CardHeader>
              <CardContent>
                <EnvironmentSummary environment={data.environment} />
              </CardContent>
            </Card>
          </div>
        </>
      )}

      <Card>
        <CardHeader>
          <div className="flex items-center gap-2.5">
            <ShieldCheck className="size-4 text-primary" aria-hidden="true" />
            <CardTitle>Read-only checks</CardTitle>
          </div>
          <CardDescription>
            Detection inspects the system without requiring root or administrator access.
          </CardDescription>
        </CardHeader>
        <CardContent className="text-sm leading-relaxed text-muted-foreground">
          Repair actions that change the system will require a clear plan and your confirmation.
          Diagnostics will not modify tool installations on their own.
        </CardContent>
      </Card>
    </div>
  );
}
