# AkmaKit — Agent Instructions

> This file defines the long-term product vision, architecture, engineering standards, and working rules for AI coding agents contributing to AkmaKit.
>
> **Important:** This is the project-wide instruction file, not a request to implement the entire application in one pass. Work only on the milestone explicitly requested by the maintainer. Inspect the repository first and make incremental, reviewable changes.

## 1. Project Identity

- **Project name:** AkmaKit
- **Desktop application name:** AkmaKit Desktop
- **Repository name:** `AkmaKit` (repository slug may be `akmakit`)
- **Project type:** Open-source, cross-platform desktop developer toolkit
- **Primary goal:** Help users install, configure, manage, verify, and diagnose development toolchains from one desktop application.
- **Initial focus:** Android development tooling without requiring Android Studio as the IDE or requiring an emulator.
- **Long-term direction:** A modular toolkit that can support additional developer ecosystems.

Possible tagline: **Everything you need. One toolkit.**

Do not rename the project or change its product direction without maintainer approval.

## 2. Product Vision and Scope

AkmaKit should provide a reliable graphical way to manage developer tooling. It should not be merely a collection of shell scripts wrapped in a GUI.

### Initial Android toolchain scope

Plan for the following modules. Implement them only when requested in the relevant milestone:

1. **JDK management**
   - Detect installed Java distributions and versions.
   - Support appropriate JDK versions for Android development, including versions such as 17 and 21 when compatible with the selected Android Gradle Plugin and project requirements.
   - Support a trusted distribution such as Eclipse Temurin.
   - Install, verify, update, and optionally remove AkmaKit-managed JDK installations.
   - Do not replace or alter a user's existing Java installation without explicit consent.

2. **Android SDK management**
   - Detect existing Android SDK installations and their locations.
   - Support official Android command-line tools and SDK components.
   - Manage SDK platforms, build-tools, platform-tools, and other compatible components.
   - Account for changes in Google's Android command-line tooling; do not assume old `sdkmanager` behavior or package names remain unchanged.
   - Do not bundle the Android SDK into the desktop application. Download selected components when the user requests them.

3. **Platform tools and physical devices**
   - Detect `adb` and `fastboot`.
   - Help users verify physical Android device connectivity.
   - Explain USB debugging and device authorization when relevant.
   - An emulator must remain optional. Physical-device workflows should be supported without installing an emulator.

4. **Gradle**
   - Respect Gradle Wrapper usage in individual projects.
   - Offer standalone Gradle only where it is genuinely useful.
   - Do not replace project wrapper versions.

5. **Optional integrations**
   - Offer optional integrations such as Visual Studio Code where practical.
   - Never make VS Code or Android Studio mandatory for command-line Android builds.

### Future toolchains

The architecture should allow future modules for ecosystems such as:

- Flutter and Dart
- Node.js and npm-compatible package managers
- Python
- Java beyond Android-specific workflows
- Rust
- Other developer tools approved by the maintainer

Do not implement these future modules before the Android foundation is stable unless specifically instructed.

## 3. Supported Platforms

Target operating systems:

### Linux
- Arch Linux
- EndeavourOS
- Ubuntu
- Debian
- Fedora
- openSUSE

### Windows
- Windows 10 and Windows 11, subject to the supported Tauri and dependency versions.

### macOS
- Supported macOS releases and architectures according to the current Tauri toolchain.

Keep these concepts separate:

- **Application packaging:** AppImage, DEB, RPM, Windows installers, and macOS DMG.
- **Toolchain installation:** Installing JDK, Android SDK components, and other developer tools on the user's machine.
- **Distribution-specific integration:** Native package dependencies and optional package recipes.

AppImage, DEB, and RPM do not replace native Arch Linux packaging. A future Arch package should be handled separately, for example with a maintained PKGBUILD. Do not claim that one binary works universally on every Linux distribution.

## 4. Technology Stack

Use this stack unless the maintainer explicitly approves a change:

### Desktop
- Tauri 2

### Backend
- Rust
- Tokio for asynchronous work where appropriate
- Serde for serialization and configuration
- TOML for suitable human-readable configuration and manifests
- Reqwest for HTTP downloads and requests
- SQLite may be introduced for settings/history when there is a clear need; do not add it prematurely.

### Frontend
- React 19
- TypeScript
- Vite
- Tailwind CSS
- shadcn/ui
- Lucide icons

Use a conventional client-side SPA. Do not introduce Next.js or server-side rendering without a strong, approved reason.

### CI/CD
- GitHub Actions
- Official Tauri v2 build and release practices
- `tauri-apps/tauri-action` where appropriate and compatible with the current Tauri release.

Prefer a single backend language. Do not add Go or another backend runtime without maintainer approval.

## 5. Architecture Principles

Keep the frontend and backend responsibilities clear.

### Frontend responsibilities
- Present application state and progress.
- Collect user choices and confirmation.
- Display detection results, logs, diagnostics, and errors.
- Invoke narrowly scoped Tauri commands.
- Subscribe to backend progress events where appropriate.
- Never perform privileged system operations directly from the frontend.

### Rust backend responsibilities
- Detect the operating system and installed tools.
- Resolve toolchain versions and dependencies.
- Download and verify artifacts.
- Install, configure, and verify tools.
- Manage environment configuration safely.
- Run diagnostics and repair operations.
- Emit structured progress and error events to the frontend.

### Suggested architecture

This is a direction, not a requirement to create every file immediately. Adapt it to the actual repository and implement it incrementally.

```text
akmakit/
├── .github/
│   └── workflows/
├── frontend/
│   ├── components/
│   ├── pages/
│   ├── hooks/
│   ├── lib/
│   └── App.tsx
├── src-tauri/
│   ├── src/
│   │   ├── detection/
│   │   │   ├── operating_system.rs
│   │   │   ├── linux_distro.rs
│   │   │   ├── architecture.rs
│   │   │   ├── desktop_environment.rs
│   │   │   ├── shell.rs
│   │   │   └── installed_tools.rs
│   │   ├── installer/
│   │   │   ├── jdk.rs
│   │   │   ├── android_sdk.rs
│   │   │   ├── platform_tools.rs
│   │   │   └── vscode.rs
│   │   ├── environment/
│   │   │   ├── path.rs
│   │   │   └── variables.rs
│   │   ├── diagnostics/
│   │   └── main.rs
│   ├── capabilities/
│   └── tauri.conf.json
├── manifests/
├── tests/
├── package.json
├── README.md
├── LICENSE
└── AGENTS.md
```

Do not create empty modules just to match this diagram. Add files when they contain meaningful, tested functionality.

### Module boundaries

Prefer focused modules with clear interfaces. Keep detection separate from installation. Keep download/verification logic reusable. Keep platform-specific behavior behind explicit platform abstractions rather than scattering operating-system checks throughout the application.

## 6. System Detection

System detection is a foundational capability and must preserve useful functionality from the maintainer's earlier installer project if that source code is supplied or already present.

Do not claim to have preserved or migrated old code unless you have inspected it and verified the result.

Plan to detect:

- Operating system and version
- Linux distribution and release information
- CPU architecture
- Desktop environment where relevant
- Current shell where relevant
- Existing JDK versions and paths
- Existing Android SDK locations
- `adb` and `fastboot` versions and paths
- Relevant environment variables
- Existing developer tools and possible conflicts

### Detection rules

- Detection must be read-only.
- Do not require root/admin privileges merely to inspect the system.
- Use reliable platform APIs and commands with clear error handling.
- Treat missing commands and inaccessible paths as normal detectable states, not application crashes.
- Do not infer a Linux distribution from a desktop environment.
- Do not confuse package-manager availability with the operating system itself.
- Report unknown or unsupported environments honestly.
- Keep detection independent from installation. Distro information may guide dependency instructions, but cross-platform SDK management must not be hardwired to `pacman`.

## 7. Installation Engine

Build a reusable, manifest-driven installation engine rather than one-off installer code.

A typical installation should follow this sequence:

1. Inspect the current system and existing installation.
2. Resolve a compatible version and its dependencies.
3. Present a clear plan to the user.
4. Obtain confirmation before making system changes.
5. Download from trusted official or approved sources.
6. Verify checksums or signatures when reliable upstream verification data is available.
7. Install into a documented location.
8. Configure only the settings the user approved.
9. Verify the installation using real commands or APIs.
10. Report success, partial success, or failure accurately.

### Reliability requirements

- Operations should be idempotent: repeating an operation should detect and reuse, repair, or update an installation rather than blindly duplicating it.
- Support cancellation where technically safe.
- Provide meaningful progress events.
- Use bounded retries for transient network errors.
- Handle interrupted downloads and cleanup safely.
- Avoid leaving half-installed state where practical.
- Never report success based only on a download completing.
- Keep logs useful without exposing secrets or sensitive environment values.
- Do not silently change versions or downgrade tools.

### Manifests

Use structured manifests for tool metadata where practical. A manifest may describe:

- Tool identifier and display name
- Supported operating systems and architectures
- Available versions
- Official download locations
- Checksums/signature metadata
- Installation layout
- Dependencies
- Verification commands
- Environment variables
- Compatibility constraints

Treat manifest content as data, not executable instructions. Validate it before use. Do not execute arbitrary commands supplied by an untrusted manifest.

## 8. Downloads and Supply-Chain Security

- Prefer official vendor or project download sources.
- Use HTTPS.
- Verify checksums or signatures when upstream publishes trustworthy verification metadata.
- Do not invent checksums.
- Do not disable TLS verification.
- Do not pipe remote downloads directly into a shell.
- Validate archive paths before extraction to prevent path traversal.
- Avoid extracting archives over unrelated user files.
- Use temporary files and atomic moves where possible.
- Explain the source and version of software being installed.
- Respect upstream licenses and redistribution terms.

## 9. Environment Variables and PATH

Environment management must be conservative and reversible.

Important variables may include:

- `JAVA_HOME`
- `ANDROID_HOME`
- `PATH`

`ANDROID_SDK_ROOT` is deprecated in current Android guidance; do not make it the primary configuration variable. If compatibility requires recognizing it, explain the behavior and avoid conflicting values.

### Rules

- Never overwrite the user's entire PATH.
- Preserve existing entries and their order.
- Detect duplicates and missing entries.
- Prefer adding only the required paths.
- Back up configuration before modifying it.
- Show the proposed changes and obtain confirmation.
- Provide a way to undo AkmaKit-managed changes.
- Distinguish AkmaKit-managed installations from pre-existing user installations.
- Never modify shell startup files without user approval.

Support appropriate user-level configuration for:

- Bash
- Zsh
- Fish
- Windows user environment variables
- macOS zsh

Remember that GUI applications may not inherit environment variables configured only in interactive shell startup files. Handle this carefully and document platform-specific behavior.

## 10. Privileges and System Changes

- Prefer per-user installation locations.
- Do not run the application as root or administrator by default.
- Request elevated privileges only for operations that genuinely require them.
- Explain why elevation is required before requesting it.
- Never use `sudo` automatically or silently.
- Do not modify system package databases or install OS packages without explicit user approval.
- Do not overwrite system-managed tool installations.
- Keep privileged operations narrow and auditable.

## 11. User Interface Direction

The UI should be clean, modern, consistent, accessible, and practical. Avoid clutter and unnecessary animations.

Planned application areas:

1. Dashboard
2. Install Toolchains
3. Android SDK Manager
4. Environment Manager
5. Connected Devices
6. Diagnostics
7. Activity and Logs
8. Settings

These are planned areas, not a requirement to build every screen in the first UI milestone.

Use:
- React and TypeScript with strict typing where practical.
- Reusable components.
- Consistent spacing and typography.
- Accessible labels, focus states, and keyboard navigation.
- Clear loading, empty, success, warning, and error states.
- Confirmation for destructive or system-changing actions.

Do not put complex installation logic in React components. The frontend should call well-defined Rust commands.

## 12. Tauri Security

Follow Tauri 2 security practices.

- Use narrowly scoped capabilities and permissions.
- Do not grant broad shell or filesystem access without a documented need.
- Expose only the commands required by the frontend.
- Validate all frontend-provided arguments in Rust.
- Treat downloaded content and external process output as untrusted.
- Avoid arbitrary command execution interfaces.
- Do not expose secrets to the frontend.
- Review plugin permissions before adding plugins.
- Keep the application CSP and other security settings appropriate to the actual architecture.

Any feature that launches a process must use a controlled executable and argument list. Avoid constructing shell command strings from user input.

## 13. Application Packaging and CI/CD

The project should progressively establish GitHub Actions workflows for:

- CI checks
- Linux builds
- Windows builds
- macOS builds
- Draft releases

### Linux packaging
Plan for:
- AppImage
- DEB
- RPM

Build and test on appropriate supported runners. Include the actual Tauri/WebKitGTK/GTK dependencies required by the selected Tauri version. Keep Arch packaging as a separate PKGBUILD task.

### Windows packaging
Plan for supported Tauri Windows installer formats such as MSI and NSIS EXE, subject to the actual bundle configuration.

### macOS packaging
Plan for DMG builds. Account for Intel and Apple Silicon where practical. Signing and notarization must be configured securely and must not rely on invented credentials.

### Release behavior
- Use version tags such as `v0.1.0`.
- Build artifacts for the supported platforms.
- Aggregate artifacts reliably.
- Create a GitHub Release in **draft** status.
- Never publish a release automatically.
- Use minimal token permissions.
- Do not hardcode secrets.
- Use maintained actions and pin third-party actions to commit SHAs where practical.

Never claim a platform build succeeded unless the workflow actually ran and succeeded.

## 14. Testing Strategy

Add tests alongside functionality, not as an afterthought.

### Rust
- Unit tests for version parsing, path handling, manifest validation, and platform logic.
- Integration tests for detection and installer orchestration where practical.
- Mock external process execution and network behavior in tests.
- Avoid tests that make uncontrolled changes to the host system.

### Frontend
- TypeScript checks.
- Linting.
- Component and utility tests where useful.
- Production build checks.

### End-to-end and system tests
- Use disposable environments or controlled test fixtures.
- Do not run destructive installer tests on the maintainer's daily-use machine.
- Keep tests deterministic where possible.
- Clearly distinguish mocked tests from real installation verification.

## 15. Documentation

Keep documentation accurate and synchronized with the code.

The project should eventually document:

- Product overview and supported platforms
- Installation and development setup
- Architecture
- Toolchain modules
- Security model and permissions
- Environment variable behavior
- Troubleshooting
- Building and packaging
- Release process
- Contributing guidelines
- License and third-party notices

Do not document a feature as implemented when it is only planned.

## 16. Engineering Standards

- Prefer clear, maintainable code over clever abstractions.
- Use Rust error types and contextual error messages.
- Avoid panics for normal runtime failures.
- Use TypeScript types rather than `any` wherever practical.
- Keep functions and modules focused.
- Avoid unnecessary dependencies.
- Explain why a new dependency is needed.
- Keep dependency versions and lockfiles consistent.
- Format code using the project's configured formatters.
- Run relevant tests and checks after changes.
- Do not suppress warnings or tests merely to obtain a green build.
- Do not add fake implementations, placeholder success responses, or TODO-only features presented as complete.
- Do not silently change the agreed technology stack.

## 17. Mandatory AI Agent Workflow

Every task must follow this sequence:

### Phase A — Understand
1. Read this `AGENTS.md`.
2. Inspect the current repository and Git status.
3. Read relevant source files and configuration.
4. Identify existing behavior and constraints.
5. Determine the smallest scope that satisfies the requested milestone.

### Phase B — Plan
1. Explain what you intend to change.
2. List files to create or modify.
3. Identify dependencies and risks.
4. Identify any missing information that blocks safe implementation.
5. Do not ask the maintainer to repeat information already present in the repository or this file.

### Phase C — Implement
1. Work only on the requested milestone.
2. Preserve unrelated code and user changes.
3. Make small, coherent changes.
4. Do not overwrite existing files blindly.
5. Do not add speculative features outside the task.

### Phase D — Verify
1. Run the relevant formatter, linter, type checker, tests, and build.
2. Inspect the final diff.
3. Check for accidental secrets, destructive operations, and unrelated changes.
4. Report commands that could not be run and why.
5. Never claim checks passed if they were not executed.

### Phase E — Report
Provide:
- Summary of changes
- Files created or modified
- Important implementation decisions
- Tests and commands executed, with actual results
- Known limitations and remaining work
- Recommended next milestone

## 18. Git and Release Permissions

Unless the maintainer explicitly requests otherwise:

- Do not commit.
- Do not push.
- Do not create or push tags.
- Do not create, publish, or edit GitHub releases.
- Do not force-push, reset, rebase, or rewrite history.
- Do not discard uncommitted changes.
- Do not change repository visibility or settings.
- Do not create or modify GitHub secrets.
- Do not perform destructive cleanup.

You may provide suggested Git commands, but leave execution to the maintainer unless permission is explicitly granted.

## 19. Long-Term Development Roadmap

This roadmap defines the intended progression. It is not authorization to implement every phase at once.

1. **Repository foundation**
   - Repository structure
   - README, license, contribution basics, ignore rules
   - GitHub Actions CI/CD foundation

2. **Desktop application foundation**
   - Tauri 2 scaffold
   - Rust backend
   - React 19 + TypeScript + Vite frontend
   - Tailwind CSS, shadcn/ui, Lucide
   - Basic app window and navigation
   - Development and production build verification

3. **System detection**
   - OS, Linux distribution, architecture, desktop environment, shell
   - Existing JDK and Android SDK detection
   - ADB and environment detection
   - Tests and clear reporting

4. **Core backend infrastructure**
   - Typed errors
   - Process execution abstraction
   - Download and verification service
   - Progress and cancellation model
   - Manifest parsing and validation
   - Safe filesystem operations

5. **JDK management**
   - Version selection
   - Download, install, verify, update
   - Existing-installation handling

6. **Android SDK management**
   - Command-line tools
   - SDK platforms
   - Build-tools
   - Platform-tools
   - Physical-device workflow

7. **Environment management**
   - JAVA_HOME
   - ANDROID_HOME
   - PATH
   - Shell-specific configuration
   - Backup and rollback

8. **Core UI**
   - Dashboard
   - Install flow
   - SDK manager
   - Environment manager
   - Logs and diagnostics

9. **Reliability and security**
   - Recovery and repair
   - Permission review
   - Installer integration tests
   - Accessibility and usability improvements

10. **Additional toolchains**
    - Flutter, Node.js, Python, Rust, and other approved modules

11. **Cross-platform release maturity**
    - Linux package validation
    - Windows and macOS testing
    - Signing/notarization when configured
    - Draft release review and publishing by maintainer

## 20. Final Instruction

AkmaKit is intended to become a dependable open-source developer toolkit. Reliability, transparency, security, compatibility, and maintainability are more important than rushing to produce a large amount of code.

**Do not build the entire project in one prompt.**

The maintainer will provide separate prompts for individual milestones. Use this file as the persistent project-wide source of direction, and implement only the specific task requested in each prompt.

When requirements conflict, prioritize:
1. Explicit instructions in the current maintainer task.
2. This `AGENTS.md`.
3. Existing repository conventions, provided they do not contradict the above.

If a conflict could cause data loss, security risk, or a major architectural change, stop and ask for approval.
