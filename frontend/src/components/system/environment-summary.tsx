import { Badge } from "@/components/ui/badge";
import { IssueList } from "@/components/system/issue-list";
import type {
  EnvironmentInfo,
  EnvironmentVariableStatus,
  PathInfo,
} from "@/types/system-report";

const STATUS_BADGE: Record<
  EnvironmentVariableStatus,
  { label: string; variant: "success" | "secondary" | "destructive" }
> = {
  set: { label: "Set", variant: "success" },
  missing: { label: "Not set", variant: "secondary" },
  invalid: { label: "Invalid", variant: "destructive" },
};

function YesNo({ value }: { value: boolean }) {
  return (
    <Badge variant={value ? "success" : "secondary"}>{value ? "Yes" : "No"}</Badge>
  );
}

function PathSummary({ path }: { path: PathInfo }) {
  return (
    <dl className="grid gap-3 text-sm sm:grid-cols-2 lg:grid-cols-3">
      <div className="rounded-lg border border-border bg-muted/30 px-3 py-2.5">
        <dt className="text-xs text-muted-foreground">PATH entries</dt>
        <dd className="mt-1 font-medium">{path.entryCount}</dd>
      </div>
      <div className="rounded-lg border border-border bg-muted/30 px-3 py-2.5">
        <dt className="text-xs text-muted-foreground">Empty entries</dt>
        <dd className="mt-1 font-medium">{path.emptyEntries}</dd>
      </div>
      <div className="rounded-lg border border-border bg-muted/30 px-3 py-2.5">
        <dt className="text-xs text-muted-foreground">Duplicate entries</dt>
        <dd className="mt-1 font-medium">{path.duplicateEntries}</dd>
      </div>
      <div className="flex items-center justify-between gap-3 rounded-lg border border-border bg-muted/30 px-3 py-2.5">
        <dt className="text-xs text-muted-foreground">java on PATH</dt>
        <dd>
          <YesNo value={path.hasJava} />
        </dd>
      </div>
      <div className="flex items-center justify-between gap-3 rounded-lg border border-border bg-muted/30 px-3 py-2.5">
        <dt className="text-xs text-muted-foreground">adb on PATH</dt>
        <dd>
          <YesNo value={path.hasAdb} />
        </dd>
      </div>
      <div className="flex items-center justify-between gap-3 rounded-lg border border-border bg-muted/30 px-3 py-2.5">
        <dt className="text-xs text-muted-foreground">fastboot on PATH</dt>
        <dd>
          <YesNo value={path.hasFastboot} />
        </dd>
      </div>
    </dl>
  );
}

export function EnvironmentSummary({ environment }: { environment: EnvironmentInfo }) {
  return (
    <div className="space-y-4">
      <dl className="divide-y divide-border text-sm">
        {environment.variables.map((variable) => {
          const badge = STATUS_BADGE[variable.status];

          return (
            <div key={variable.name} className="py-3 first:pt-0 last:pb-0">
              <div className="flex flex-wrap items-center justify-between gap-2">
                <dt className="font-mono text-xs font-medium">{variable.name}</dt>
                <dd>
                  <Badge variant={badge.variant}>{badge.label}</Badge>
                </dd>
              </div>
              <dd className="mt-1.5 break-all font-mono text-xs text-muted-foreground">
                {variable.value ?? "Not set"}
              </dd>
              {variable.note && (
                <dd className="mt-1 text-xs text-muted-foreground">{variable.note}</dd>
              )}
            </div>
          );
        })}
      </dl>

      <div>
        <p className="mb-2 text-xs font-medium uppercase tracking-wide text-muted-foreground">
          PATH summary
        </p>
        <PathSummary path={environment.path} />
      </div>

      <IssueList issues={environment.issues} />
    </div>
  );
}
