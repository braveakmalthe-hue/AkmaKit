import { Info } from "lucide-react";
import type { ReactNode } from "react";
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";

interface PlanningNoticeProps {
  title: string;
  children: ReactNode;
}

export function PlanningNotice({ title, children }: PlanningNoticeProps) {
  return (
    <Alert className="border-primary/25 bg-primary/5">
      <Info className="mt-0.5 size-4 shrink-0 text-primary" aria-hidden="true" />
      <div>
        <AlertTitle>{title}</AlertTitle>
        <AlertDescription>{children}</AlertDescription>
      </div>
    </Alert>
  );
}
