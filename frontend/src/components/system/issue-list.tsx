import { AlertTriangle, Info, OctagonAlert } from "lucide-react";
import type { DetectionIssue, IssueSeverity } from "@/types/system-report";
import { cn } from "@/lib/utils";

const SEVERITY_STYLES: Record<IssueSeverity, { icon: typeof Info; className: string }> = {
  info: { icon: Info, className: "text-primary" },
  warning: { icon: AlertTriangle, className: "text-amber-600 dark:text-amber-400" },
  error: { icon: OctagonAlert, className: "text-destructive" },
};

export function IssueList({ issues, className }: { issues: DetectionIssue[]; className?: string }) {
  if (issues.length === 0) {
    return null;
  }

  return (
    <ul className={cn("space-y-2", className)}>
      {issues.map((issue, index) => {
        const style = SEVERITY_STYLES[issue.severity];
        const Icon = style.icon;

        return (
          <li
            key={`${issue.severity}-${index}`}
            className="flex gap-2.5 rounded-md bg-muted/60 px-3 py-2 text-xs leading-relaxed text-foreground"
          >
            <Icon className={cn("mt-0.5 size-3.5 shrink-0", style.className)} aria-hidden="true" />
            <span className="min-w-0 break-words">{issue.message}</span>
          </li>
        );
      })}
    </ul>
  );
}
