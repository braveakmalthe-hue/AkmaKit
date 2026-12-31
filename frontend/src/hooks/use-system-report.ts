import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useRef, useState } from "react";
import type { SystemReport, SystemReportState, SystemReportStatus } from "@/types/system-report";

interface ReportSlice {
  status: SystemReportStatus;
  data: SystemReport | null;
  error: string | null;
}

function errorMessage(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

export function useSystemReport(): SystemReportState {
  const [slice, setSlice] = useState<ReportSlice>({
    status: "loading",
    data: null,
    error: null,
  });
  const [refreshing, setRefreshing] = useState(false);
  const requestId = useRef(0);

  const requestReport = useCallback((currentRequest: number) => {
    invoke<SystemReport>("get_system_report")
      .then((data) => {
        if (requestId.current === currentRequest) {
          setSlice({ status: "ready", data, error: null });
        }
      })
      .catch((error: unknown) => {
        if (requestId.current === currentRequest) {
          setSlice({ status: "error", data: null, error: errorMessage(error) });
        }
      })
      .finally(() => {
        if (requestId.current === currentRequest) {
          setRefreshing(false);
        }
      });
  }, []);

  useEffect(() => {
    const currentRequest = requestId.current + 1;
    requestId.current = currentRequest;
    requestReport(currentRequest);

    return () => {
      requestId.current += 1;
    };
  }, [requestReport]);

  const refresh = useCallback(() => {
    const currentRequest = requestId.current + 1;
    requestId.current = currentRequest;
    setRefreshing(true);
    requestReport(currentRequest);
  }, [requestReport]);

  return {
    status: slice.status,
    data: slice.data,
    error: slice.error,
    refreshing,
    refresh,
  };
}
