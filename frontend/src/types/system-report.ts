export type OperatingSystemFamily = "linux" | "windows" | "macos" | "unknown";

export type IssueSeverity = "info" | "warning" | "error";

export interface DetectionIssue {
  severity: IssueSeverity;
  message: string;
}

export interface LinuxDistribution {
  id: string | null;
  name: string | null;
  versionId: string | null;
  version: string | null;
  prettyName: string | null;
  idLike: string[];
}

export interface OperatingSystemInfo {
  family: OperatingSystemFamily;
  name: string;
  version: string | null;
  kernelVersion: string | null;
  architecture: string;
  distribution: LinuxDistribution | null;
  issues: DetectionIssue[];
}

export interface DesktopEnvironmentInfo {
  name: string | null;
  sessionType: string | null;
  desktopSession: string | null;
  displayServer: string | null;
  source: string | null;
  issues: DetectionIssue[];
}

export interface ShellInfo {
  name: string | null;
  path: string | null;
  source: string | null;
  issues: DetectionIssue[];
}

export type EnvironmentVariableStatus = "set" | "missing" | "invalid";

export interface EnvironmentVariable {
  name: string;
  value: string | null;
  status: EnvironmentVariableStatus;
  note: string | null;
}

export interface PathInfo {
  entryCount: number;
  emptyEntries: number;
  duplicateEntries: number;
  hasJava: boolean;
  hasAdb: boolean;
  hasFastboot: boolean;
}

export interface EnvironmentInfo {
  variables: EnvironmentVariable[];
  path: PathInfo;
  issues: DetectionIssue[];
}

export interface JavaHomeInfo {
  value: string;
  executable: string | null;
  exists: boolean;
  valid: boolean;
  issue: string | null;
}

export interface JavaInstallation {
  executable: string;
  home: string | null;
  version: string | null;
  majorVersion: number | null;
  vendor: string | null;
  sources: string[];
}

export interface JavaDetection {
  javaHome: JavaHomeInfo | null;
  pathJava: string | null;
  installations: JavaInstallation[];
  issues: DetectionIssue[];
}

export type SdkPathStatus = "valid" | "missing" | "notADirectory" | "inaccessible";

export interface AndroidSdkLocation {
  path: string;
  sources: string[];
  status: SdkPathStatus;
  platformTools: boolean;
  adb: boolean;
  cmdlineTools: boolean;
  platforms: string[];
  buildTools: string[];
  issue: string | null;
}

export interface AndroidSdkDetection {
  androidHome: string | null;
  androidSdkRoot: string | null;
  locations: AndroidSdkLocation[];
  issues: DetectionIssue[];
}

export interface ToolLocation {
  source: string;
  path: string;
}

export interface ToolDetection {
  name: string;
  found: boolean;
  executable: string | null;
  version: string | null;
  locations: ToolLocation[];
  issues: DetectionIssue[];
}

export interface PlatformToolsDetection {
  adb: ToolDetection;
  fastboot: ToolDetection;
}

export interface SystemReport {
  operatingSystem: OperatingSystemInfo;
  desktopEnvironment: DesktopEnvironmentInfo;
  shell: ShellInfo;
  environment: EnvironmentInfo;
  java: JavaDetection;
  androidSdk: AndroidSdkDetection;
  platformTools: PlatformToolsDetection;
}

export type SystemReportStatus = "loading" | "ready" | "error";

export interface SystemReportState {
  status: SystemReportStatus;
  data: SystemReport | null;
  error: string | null;
  refreshing: boolean;
  refresh: () => void;
}
