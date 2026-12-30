import { Search, ShieldCheck, Smartphone, Usb } from "lucide-react";
import { PlannedFeatureCard } from "@/components/planned-feature-card";
import { PlanningNotice } from "@/components/planning-notice";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";

export function ConnectedDevicesPage() {
  return (
    <div className="space-y-6">
      <PlanningNotice title="No device detection yet">
        adb and fastboot checks are planned for a later milestone. AkmaKit does not scan, control,
        or modify Android devices in this scaffold.
      </PlanningNotice>

      <div className="grid gap-4 md:grid-cols-3">
        <PlannedFeatureCard
          icon={Search}
          title="Detect platform tools"
          summary="Find adb and fastboot and show the detected version and location."
          items={[
            "Report missing tools as a normal state",
            "Use controlled commands with fixed argument lists",
            "Keep detection read-only",
          ]}
        />
        <PlannedFeatureCard
          icon={Usb}
          title="Verify a physical device"
          summary="Help you confirm that an Android device is connected and authorized."
          items={[
            "Show connected device state clearly",
            "Explain USB debugging when it is needed",
            "Provide clear next steps for offline or unauthorized devices",
          ]}
        />
        <PlannedFeatureCard
          icon={ShieldCheck}
          title="Stay in control"
          summary="Explain what each device command does before you run it."
          items={[
            "No automatic device modification",
            "No hidden background scanning",
            "No emulator requirement",
          ]}
        />
      </div>

      <Card>
        <CardHeader>
          <div className="flex items-center gap-2.5">
            <Smartphone className="size-4 text-primary" aria-hidden="true" />
            <CardTitle>Emulator stays optional</CardTitle>
          </div>
          <CardDescription>
            Physical-device workflows are the focus. You will not need to install an emulator to
            use adb with a connected phone.
          </CardDescription>
        </CardHeader>
        <CardContent className="text-sm leading-relaxed text-muted-foreground">
          Device detection and platform-tools management will arrive with the Android SDK
          milestones. This page currently has no active controls.
        </CardContent>
      </Card>
    </div>
  );
}
