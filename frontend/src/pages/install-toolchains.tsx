import { Code, Coffee, Download, Layers, ListChecks } from "lucide-react";
import { PlannedFeatureCard } from "@/components/planned-feature-card";
import { PlanningNotice } from "@/components/planning-notice";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";

const INSTALL_STEPS = [
  "Inspect the current system and existing tool installations.",
  "Resolve a compatible version and list its dependencies.",
  "Show a clear plan and wait for confirmation before changes.",
  "Download from trusted official sources over HTTPS.",
  "Verify checksums or signatures when upstream provides them.",
  "Verify the installed tools with real commands and report the result.",
];

export function InstallToolchainsPage() {
  return (
    <div className="space-y-6">
      <PlanningNotice title="No toolchain installation yet">
        This page shows the planned installation flow. AkmaKit does not download, install, or remove
        software in this milestone.
      </PlanningNotice>

      <div className="grid gap-4 md:grid-cols-2">
        <PlannedFeatureCard
          icon={Coffee}
          title="JDK"
          summary="Install a trusted JDK for Android builds and keep existing Java installations safe."
          items={[
            "Eclipse Temurin as a trusted distribution",
            "JDK 17 and 21 support when compatible with the project",
            "Detection of existing installations before any change",
          ]}
        />
        <PlannedFeatureCard
          icon={Download}
          title="Android SDK command-line tools"
          summary="Download official Android command-line tools and selected SDK components on request."
          items={[
            "Official Google tooling only, downloaded over HTTPS",
            "User-approved SDK platforms, build-tools, and platform-tools",
            "No Android SDK bundled inside the desktop application",
          ]}
        />
        <PlannedFeatureCard
          icon={Layers}
          title="Gradle"
          summary="Respect each project's Gradle Wrapper and offer standalone Gradle only when useful."
          items={[
            "Project wrapper versions stay in control",
            "No silent replacement or downgrade of project tools",
            "Clear separation between project and managed installations",
          ]}
        />
        <PlannedFeatureCard
          icon={Code}
          title="Optional integrations"
          summary="Suggest practical integrations such as Visual Studio Code without making them mandatory."
          items={[
            "Command-line Android builds never require an IDE",
            "Android Studio and an emulator stay optional",
            "Integrations are offered only when practical",
          ]}
        />
      </div>

      <Card>
        <CardHeader>
          <div className="flex items-center gap-2.5">
            <ListChecks className="size-4 text-primary" aria-hidden="true" />
            <CardTitle>How installation will work</CardTitle>
          </div>
          <CardDescription>
            Every install operation will follow the same visible, confirm-first sequence.
          </CardDescription>
        </CardHeader>
        <CardContent>
          <ol className="space-y-3 text-sm">
            {INSTALL_STEPS.map((step, index) => (
              <li key={step} className="flex gap-3">
                <span className="flex size-6 shrink-0 items-center justify-center rounded-full bg-muted font-mono text-[11px] text-muted-foreground">
                  {index + 1}
                </span>
                <span className="pt-0.5">{step}</span>
              </li>
            ))}
          </ol>
        </CardContent>
      </Card>
    </div>
  );
}
