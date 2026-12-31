import { useState } from "react";
import { AppShell } from "@/components/layout/app-shell";
import { useAppInfo } from "@/hooks/use-app-info";
import { useSystemReport } from "@/hooks/use-system-report";
import { NAV_ITEMS } from "@/lib/navigation";
import { ActivityLogsPage } from "@/pages/activity-logs";
import { AndroidSdkManagerPage } from "@/pages/android-sdk-manager";
import { ConnectedDevicesPage } from "@/pages/connected-devices";
import { DashboardPage } from "@/pages/dashboard";
import { DiagnosticsPage } from "@/pages/diagnostics";
import { EnvironmentManagerPage } from "@/pages/environment-manager";
import { InstallToolchainsPage } from "@/pages/install-toolchains";
import { SettingsPage } from "@/pages/settings";
import type { AppInfoState } from "@/types/app-info";
import type { PageId } from "@/types/navigation";
import type { SystemReportState } from "@/types/system-report";

function renderPage(page: PageId, appInfo: AppInfoState, report: SystemReportState) {
  switch (page) {
    case "install-toolchains":
      return <InstallToolchainsPage />;
    case "android-sdk-manager":
      return <AndroidSdkManagerPage />;
    case "environment-manager":
      return <EnvironmentManagerPage report={report} />;
    case "connected-devices":
      return <ConnectedDevicesPage />;
    case "diagnostics":
      return <DiagnosticsPage report={report} />;
    case "activity-logs":
      return <ActivityLogsPage />;
    case "settings":
      return <SettingsPage appInfo={appInfo} />;
    case "dashboard":
    default:
      return <DashboardPage appInfo={appInfo} report={report} />;
  }
}

export default function App() {
  const [activePage, setActivePage] = useState<PageId>("dashboard");
  const [mobileOpen, setMobileOpen] = useState(false);
  const appInfo = useAppInfo();
  const report = useSystemReport();
  const activeItem = NAV_ITEMS.find((item) => item.id === activePage) ?? NAV_ITEMS[0];

  return (
    <AppShell
      activeItem={activeItem}
      appInfo={appInfo}
      mobileOpen={mobileOpen}
      onMobileOpenChange={setMobileOpen}
      onNavigate={setActivePage}
    >
      {renderPage(activePage, appInfo, report)}
    </AppShell>
  );
}
