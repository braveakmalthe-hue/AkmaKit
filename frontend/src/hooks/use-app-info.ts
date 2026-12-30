import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import type { AppInfo, AppInfoState } from "@/types/app-info";

export function useAppInfo(): AppInfoState {
  const [state, setState] = useState<AppInfoState>({
    status: "loading",
    data: null,
    error: null,
  });

  useEffect(() => {
    let cancelled = false;

    invoke<AppInfo>("get_app_info")
      .then((data) => {
        if (!cancelled) {
          setState({ status: "connected", data, error: null });
        }
      })
      .catch((error: unknown) => {
        if (!cancelled) {
          setState({
            status: "unavailable",
            data: null,
            error: error instanceof Error ? error.message : String(error),
          });
        }
      });

    return () => {
      cancelled = true;
    };
  }, []);

  return state;
}
