import { ListChecks, Loader2 } from "lucide-react";
import { PlanningNotice } from "@/components/planning-notice";
import { RefreshDetectionButton } from "@/components/system/detection-methods";
import { EnvironmentSummary } from "@/components/system/environment-summary";
import { Badge } from "@/components/ui/badge";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import type { SystemReportState } from "@/types/system-report";

const VARIABLES = [
  {
    name: "JAVA_HOME",
    description: "Point Java and Gradle builds at the selected JDK.",
    points: [
      "Show the current value before any change",
      "Let you choose an existing or managed JDK",
      "Keep unrelated Java installations untouched",
    ],
  },
  {
    name: "ANDROID_HOME",
    description: "Point Android tools at your chosen Android SDK location.",
    points: [
      "Use ANDROID_HOME as the primary variable",
      "Keep the selected SDK path explicit and visible",
      "Recognize ANDROID_SDK_ROOT only for compatibility",
    ],
  },
  {
    name: "PATH",
    description: "Add only the tool directories that are actually needed.",
    points: [
      "Preserve existing entries and their order",
      "Detect duplicates and missing entries",
      "Prefer adding the smallest required path set",
    ],
  },
];

const SAFETY_RULES = [
  "Show the proposed changes before applying them.",
  "Back up configuration before every modification.",
  "Provide an undo action for AkmaKit-managed changes.",
  "Never overwrite the user's entire PATH.",
  "Never modify shell startup files without approval.",
];

export function EnvironmentManagerPage({ report }: { report: SystemReportState }) {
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
      <PlanningNotice title="Environment changes are still planned">
        AkmaKit can inspect the relevant environment variables below, but it is read-only in this
        milestone. It does not change variables, PATH or shell files.
      </PlanningNotice>

      <Card>
        <CardHeader>
          <div className="flex flex-wrap items-start justify-between gap-3">
            <div>
              <CardTitle>Detected configuration</CardTitle>
              <CardDescription className="mt-1.5">
                Read-only snapshot of toolchain variables and PATH from the Rust backend.
              </CardDescription>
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
        </CardHeader>
        <CardContent>
          {report.status === "loading" && (
            <div className="flex items-center gap-2.5 rounded-lg bg-muted/50 px-3 py-4 text-sm text-muted-foreground">
              <Loader2 className="size-4 animate-spin" aria-hidden="true" />
              Detecting environment configuration…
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
            <EnvironmentSummary environment={data.environment} />
          )}
        </CardContent>
      </Card>

      <div className="grid gap-4 lg:grid-cols-3">
        {VARIABLES.map((variable) => (
          <Card key={variable.name}>
            <CardHeader>
              <div className="flex items-start justify-between gap-3">
                <CardTitle className="font-mono text-sm">{variable.name}</CardTitle>
                <Badge variant="secondary">Changes planned</Badge>
              </div>
              <CardDescription>{variable.description}</CardDescription>
            </CardHeader>
            <CardContent>
              <ul className="space-y-2 text-sm text-muted-foreground">
                {variable.points.map((point) => (
                  <li key={point} className="flex gap-2.5">
                    <span className="mt-2 size-1.5 shrink-0 rounded-full bg-primary/60" aria-hidden="true" />
                    <span>{point}</span>
                  </li>
                ))}
              </ul>
            </CardContent>
          </Card>
        ))}
      </div>

      <Card>
        <CardHeader>
          <div className="flex items-center gap-2.5">
            <ListChecks className="size-4 text-primary" aria-hidden="true" />
            <CardTitle>Safety rules planned for environment changes</CardTitle>
          </div>
          <CardDescription>
            Environment management must stay conservative, visible, and reversible.
          </CardDescription>
        </CardHeader>
        <CardContent>
          <ul className="grid gap-3 text-sm sm:grid-cols-2">
            {SAFETY_RULES.map((rule) => (
              <li key={rule} className="flex gap-2.5">
                <span className="mt-2 size-1.5 shrink-0 rounded-full bg-primary/60" aria-hidden="true" />
                <span>{rule}</span>
              </li>
            ))}
          </ul>
          <p className="mt-4 rounded-md bg-muted px-3 py-2 text-xs leading-relaxed text-muted-foreground">
            Android guidance treats ANDROID_SDK_ROOT as deprecated. AkmaKit will not use it as the
            primary configuration variable.
          </p>
        </CardContent>
      </Card>
    </div>
  );
}
