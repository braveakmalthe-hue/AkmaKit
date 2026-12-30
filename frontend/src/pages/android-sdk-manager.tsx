import { Download, Layers, Smartphone, Wrench } from "lucide-react";
import { PlannedFeatureCard } from "@/components/planned-feature-card";
import { PlanningNotice } from "@/components/planning-notice";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";

export function AndroidSdkManagerPage() {
  return (
    <div className="space-y-6">
      <PlanningNotice title="No SDK management yet">
        AkmaKit does not detect or download Android SDK components in this milestone. No SDK files
        are bundled with the application.
      </PlanningNotice>

      <div className="grid gap-4 md:grid-cols-2">
        <PlannedFeatureCard
          icon={Download}
          title="Command-line tools"
          summary="Install the official Android command-line tools into a location you approve."
          items={[
            "Account for changes in Google's command-line tooling",
            "Verify downloaded archives before extraction",
            "Report the source and version before installation",
          ]}
        />
        <PlannedFeatureCard
          icon={Layers}
          title="SDK platforms"
          summary="Choose and manage Android API platforms needed by your projects."
          items={[
            "Show installed and available platforms",
            "Check compatibility with build-tools versions",
            "Install only the components you select",
          ]}
        />
        <PlannedFeatureCard
          icon={Wrench}
          title="Build-tools"
          summary="Manage the Android build-tools versions that your builds require."
          items={[
            "Keep existing SDK installations separate from managed ones",
            "Detect missing or conflicting components",
            "Verify the installation after changes",
          ]}
        />
        <PlannedFeatureCard
          icon={Smartphone}
          title="Platform tools"
          summary="Manage adb and fastboot without requiring an emulator or Android Studio."
          items={[
            "Support physical-device workflows first",
            "Explain device authorization when it is needed",
            "Keep the emulator optional",
          ]}
        />
      </div>

      <Card>
        <CardHeader>
          <CardTitle>Physical devices remain first-class</CardTitle>
          <CardDescription>
            You will not need Android Studio or an emulator to build and deploy to a physical
            Android device.
          </CardDescription>
        </CardHeader>
        <CardContent className="space-y-3 text-sm leading-relaxed text-muted-foreground">
          <p>
            AkmaKit will use the official Android SDK command-line tools and keep the SDK outside
            the desktop application bundle.
          </p>
          <p>
            Detection, downloads, and package management are planned for later milestones. No SDK
            actions are available from this page yet.
          </p>
        </CardContent>
      </Card>
    </div>
  );
}
