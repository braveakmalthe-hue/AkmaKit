import { CircleAlert, ListChecks, ScrollText, ShieldCheck } from "lucide-react";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";

const LOG_FEATURES = [
  {
    icon: ListChecks,
    title: "Structured progress",
    description: "Install and setup operations will emit readable progress events.",
  },
  {
    icon: CircleAlert,
    title: "Errors and cancellation",
    description: "Failures and safe cancellation will leave a clear final state.",
  },
  {
    icon: ShieldCheck,
    title: "Safe logs",
    description: "Logs will avoid secrets and sensitive environment values.",
  },
];

export function ActivityLogsPage() {
  return (
    <div className="space-y-6">
      <Card>
        <CardContent className="flex flex-col items-center px-6 py-12 text-center">
          <span className="flex size-12 items-center justify-center rounded-full bg-muted text-muted-foreground">
            <ScrollText className="size-5" aria-hidden="true" />
          </span>
          <h2 className="mt-4 text-base font-semibold">No activity yet</h2>
          <p className="mt-1 max-w-md text-sm leading-relaxed text-muted-foreground">
            Operations such as installs, environment updates, and diagnostics will write progress
            and logs here. No operation has run in this scaffold.
          </p>
        </CardContent>
      </Card>

      <div className="grid gap-4 md:grid-cols-3">
        {LOG_FEATURES.map((feature) => {
          const Icon = feature.icon;

          return (
            <Card key={feature.title}>
              <CardHeader>
                <div className="flex items-center gap-2.5">
                  <Icon className="size-4 text-primary" aria-hidden="true" />
                  <CardTitle>{feature.title}</CardTitle>
                </div>
                <CardDescription>{feature.description}</CardDescription>
              </CardHeader>
              <CardContent>
                <p className="text-xs text-muted-foreground">Planned for later milestones.</p>
              </CardContent>
            </Card>
          );
        })}
      </div>
    </div>
  );
}
