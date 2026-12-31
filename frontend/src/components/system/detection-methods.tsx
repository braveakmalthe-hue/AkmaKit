import { RefreshCw } from "lucide-react";
import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";

interface RefreshDetectionButtonProps {
  refreshing: boolean;
  onRefresh: () => void;
  disabled?: boolean;
  className?: string;
}

export function RefreshDetectionButton({
  refreshing,
  onRefresh,
  disabled = false,
  className,
}: RefreshDetectionButtonProps) {
  return (
    <Button
      type="button"
      variant="outline"
      size="sm"
      onClick={onRefresh}
      disabled={disabled || refreshing}
      className={className}
    >
      <RefreshCw className={cn("size-3.5", refreshing && "animate-spin")} aria-hidden="true" />
      {refreshing ? "Refreshing" : "Refresh"}
    </Button>
  );
}
