export interface AppInfo {
  name: string;
  version: string;
}

export type BackendStatus = "loading" | "connected" | "unavailable";

export interface AppInfoState {
  status: BackendStatus;
  data: AppInfo | null;
  error: string | null;
}
