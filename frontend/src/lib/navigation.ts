import {
  Boxes,
  Download,
  LayoutDashboard,
  ScrollText,
  Settings,
  SlidersHorizontal,
  Smartphone,
  Stethoscope,
  type LucideIcon,
} from "lucide-react";
import type { PageId } from "@/types/navigation";

export interface NavItem {
  id: PageId;
  label: string;
  description: string;
  icon: LucideIcon;
  group: "Workspace" | "System";
}

export const NAV_ITEMS: NavItem[] = [
  {
    id: "dashboard",
    label: "Dashboard",
    description: "Overview of the AkmaKit workspace and current milestone.",
    icon: LayoutDashboard,
    group: "Workspace",
  },
  {
    id: "install-toolchains",
    label: "Install Toolchains",
    description: "Plan and install the tools needed for Android development.",
    icon: Download,
    group: "Workspace",
  },
  {
    id: "android-sdk-manager",
    label: "Android SDK Manager",
    description: "Manage Android SDK components without bundling them in AkmaKit.",
    icon: Boxes,
    group: "Workspace",
  },
  {
    id: "environment-manager",
    label: "Environment Manager",
    description: "Review and safely manage toolchain environment variables.",
    icon: SlidersHorizontal,
    group: "System",
  },
  {
    id: "connected-devices",
    label: "Connected Devices",
    description: "Check adb and fastboot and verify physical device connectivity.",
    icon: Smartphone,
    group: "System",
  },
  {
    id: "diagnostics",
    label: "Diagnostics",
    description: "Inspect your toolchain and find configuration problems.",
    icon: Stethoscope,
    group: "System",
  },
  {
    id: "activity-logs",
    label: "Activity & Logs",
    description: "Read progress updates and logs from AkmaKit operations.",
    icon: ScrollText,
    group: "System",
  },
  {
    id: "settings",
    label: "Settings",
    description: "Adjust AkmaKit appearance and review application details.",
    icon: Settings,
    group: "System",
  },
];

export const NAV_GROUPS: Array<NavItem["group"]> = ["Workspace", "System"];
