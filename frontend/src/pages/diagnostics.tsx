import { ShieldCheck } from "lucide-react";
import { PlanningNotice } from "@/components/planning-notice";
import { Badge } from "@/components/ui/badge";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";

const PLANNED_CHECKS = [
  {
    name: "Operating system",
    detail: "Identify the OS, Linux distribution, architecture, desktop environment, and shell.",
  },
  {
    name: "JDK",
    detail: "Find installed Java distributions, versions, and the active JAVA_HOME.",
  },
  {
    name: "Android SDK",
    detail: "Check SDK locations, command-line tools, platforms, build-tools, and platform-tools.",
  },
  {
    name: "Platform tools",
    detail: "Check adb and fastboot availability, versions, and basic device connectivity.",
  },
  {
    name: "Environment and PATH",
    detail: "Find missing entries, duplicates, and conflicting toolchain settings.",
  },
];

export function DiagnosticsPage() {
  return (
    <div className="space-y-6">
      <PlanningNotice title="Diagnostics are not implemented yet">
        This page describes checks planned for a later milestone. No system inspection runs in this
        scaffold.
      </PlanningNotice>

      <Card>
        <CardHeader>
          <CardTitle>Planned checks</CardTitle>
          <CardDescription>
            Each check will report a clear result and a suggested next step when something is
            missing.
          </CardDescription>
        </CardHeader>
        <CardContent className="px-0 pb-0">
          <ul className="divide-y divide-border border-t border-border">
            {PLANNED_CHECKS.map((check) => (
              <li key={check.name} className="flex items-start justify-between gap-4 px-5 py-4">
                <div className="min-w-0">
                  <p className="text-sm font-medium">{check.name}</p>
                  <p className="mt-1 text-sm leading-relaxed text-muted-foreground">{check.detail}</p>
                </div>
                <Badge variant="secondary">Planned</Badge>
              </li>
            ))}
          </ul>
        </CardContent>
      </Card>

      <Card>
        <CardHeader>
          <div className="flex items-center gap-2.5">
            <ShieldCheck className="size-4 text-primary" aria-hidden="true" />
            <CardTitle>Read-only checks</CardTitle>
          </div>
          <CardDescription>
            Diagnostics will inspect the system without requiring root or administrator access.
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
