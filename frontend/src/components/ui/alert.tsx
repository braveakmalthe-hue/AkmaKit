import type { ComponentProps } from "react";
import { cn } from "@/lib/utils";

function Alert({ className, ...props }: ComponentProps<"div">) {
  return (
    <div
      role="note"
      data-slot="alert"
      className={cn("flex gap-3 rounded-lg border border-border p-4 text-sm", className)}
      {...props}
    />
  );
}

function AlertTitle({ className, ...props }: ComponentProps<"p">) {
  return <p data-slot="alert-title" className={cn("font-medium leading-tight", className)} {...props} />;
}

function AlertDescription({ className, ...props }: ComponentProps<"div">) {
  return (
    <div
      data-slot="alert-description"
      className={cn("mt-1 text-sm leading-relaxed text-muted-foreground", className)}
      {...props}
    />
  );
}

export { Alert, AlertDescription, AlertTitle };
