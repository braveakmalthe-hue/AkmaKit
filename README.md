# AkmaKit

**Everything you need. One toolkit.**

AkmaKit Desktop is an open-source, cross-platform desktop toolkit for installing, configuring, managing, verifying and diagnosing developer toolchains.

The initial focus is Android development tooling without requiring Android Studio as the IDE or an emulator. The long-term direction is a modular toolkit that can support other developer ecosystems.

## Current development status

AkmaKit is under active development. The desktop foundation and read-only system detection are in place, but it is not yet a finished toolchain manager.

- **Phase 1 — Repository foundation:** complete. The repository has project instructions, a license, ignore rules, contribution notes and GitHub Actions workflows.
- **Phase 2 — Desktop application foundation:** complete. The Tauri 2 desktop shell, Rust backend, React 19 frontend and native IPC are in place.
- **Phase 3 — System detection:** complete. Read-only detection reports the operating system, Linux distribution, architecture, desktop session, shell, environment, Java installations, Android SDK locations, `adb` and `fastboot`.

Implemented:

- Tauri 2 desktop window with a React 19 and TypeScript frontend
- Eight navigation areas with clear placeholder content where features are still planned
- Light, dark and system themes
- Responsive sidebar layout with a header status area
- Async Rust commands `get_app_info` and `get_system_report`, called from the frontend over Tauri IPC
- Dashboard and Diagnostics system views with loading, detected, unavailable and refresh states
- Read-only detection with mockable filesystem, environment and process boundaries
- Minimal Tauri capability with no filesystem, shell or process permissions
- CI checks and Linux, Windows, macOS and draft-release workflows

Not implemented yet:

- Toolchain installation, updates or removal
- Android SDK downloads or package management
- Environment variable or shell configuration changes
- Device checks, repair actions, activity logs and history
- Installation manifests and checksum verification
- Code signing and notarization

## Technology stack

- **Desktop shell:** Tauri 2
- **Backend:** Rust, Tokio and Serde
- **Frontend:** React 19, TypeScript, Vite, Tailwind CSS, shadcn/ui-style components and Lucide icons
- **Package manager:** npm, with a lockfile in `frontend/`
- **CI/CD:** GitHub Actions, `tauri-apps/tauri-action` and draft GitHub releases

TypeScript is pinned to the 6.0.x line because the current `typescript-eslint` release supports TypeScript versions below 6.1.0.

## Development prerequisites

- Node.js 22.12 or newer and npm
- Rust stable with `rustfmt` and `clippy` installed through `rustup`
- Tauri 2 system prerequisites for your operating system

For Debian and Ubuntu, the Linux packages used by the project are:

```bash
sudo apt-get update
sudo apt-get install -y \
  build-essential \
  curl \
  file \
  libayatana-appindicator3-dev \
  librsvg2-dev \
  libssl-dev \
  libwebkit2gtk-4.1-dev \
  libxdo-dev \
  patchelf \
  wget
```

Other Linux distributions need the equivalent packages. See the official Tauri prerequisites guide at <https://v2.tauri.app/start/prerequisites/>. Windows needs the MSVC build tools and WebView2. macOS needs the Xcode Command Line Tools.

## Local development

Install the frontend dependencies once:

```bash
cd frontend
npm install
cd ..
```

Run the desktop application in development mode from the repository root:

```bash
npx --prefix frontend tauri dev
```

Tauri runs the Vite development server in `frontend/`. To run only the frontend in a browser, use `npm --prefix frontend run dev`. The browser preview has no Rust backend, so the UI shows the backend as unavailable.

## Checks

Run frontend checks from the repository root:

```bash
npm --prefix frontend run lint
npm --prefix frontend run typecheck
npm --prefix frontend run build
```

Run Rust checks from `src-tauri/`:

```bash
cd src-tauri
cargo fmt --all -- --check
cargo check --all-targets
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
```

The Rust tests include Tauri mock-runtime IPC tests for `get_app_info` and `get_system_report`, plus deterministic detection tests with mocked filesystem, environment and process inputs. The tests do not depend on tools installed on the host.

## Build instructions

Build the application and platform bundles from the repository root:

```bash
npx --prefix frontend tauri build
```

Tauri runs the frontend production build and then bundles the application with Cargo. Build on the target operating system; cross-platform bundling is not configured.

Build output goes to `src-tauri/target/release/`:

- Linux: AppImage, DEB and RPM under `bundle/`
- Windows: NSIS and MSI installers under `bundle/`
- macOS: app bundle and DMG under `bundle/`

Signing and notarization are not configured. Android SDK components are not bundled with AkmaKit.

## Tauri security and IPC

The main window uses the `default` capability in `src-tauri/capabilities/default.json`, which grants only `core:default`. The application does not include filesystem, shell or process plugins. A Content Security Policy is set in `src-tauri/tauri.conf.json`.

`get_app_info` is defined in `src-tauri/src/commands/app_info.rs` and registered in `src-tauri/src/lib.rs`. It returns the application name and version from Tauri package metadata. The frontend calls it through `@tauri-apps/api/core` in `frontend/src/hooks/use-app-info.ts`. The Dashboard and Settings pages show the returned values and connection state. The header shows whether the native bridge is connected.

`get_system_report` is defined in `src-tauri/src/commands/system_detection.rs`. It runs the read-only detection modules in `src-tauri/src/detection/` on a blocking worker thread and returns a structured `SystemReport`. The frontend calls it through `@tauri-apps/api/core` in `frontend/src/hooks/use-system-report.ts`. The Dashboard, Diagnostics and Environment Manager pages show the results and provide a refresh button.

## System detection

Detection is read-only. It reads files and environment variables and runs only fixed version commands such as `java -version`, `adb version`, `fastboot --version`, `sw_vers -productVersion` and `cmd /C ver`. It does not use `sudo`, install tools, download files, change PATH or edit shell configuration. No shell command strings are built from user input.

Detected data includes:

- **Operating system:** Linux, Windows or macOS; OS version where available; Linux distribution from `os-release`; CPU architecture; kernel version on Linux
- **Desktop session:** `XDG_CURRENT_DESKTOP`, `DESKTOP_SESSION`, `XDG_SESSION_TYPE`, Wayland and X11 display variables on Linux
- **Shell:** `SHELL`, `/etc/passwd` fallback on Unix, and `COMSPEC` on Windows
- **Java:** `JAVA_HOME`, `java` on PATH and common JDK directories, with parsed version and major version
- **Android SDK:** `ANDROID_HOME` as the primary variable, `ANDROID_SDK_ROOT` for compatibility, and common SDK paths, with platform-tools, cmdline-tools, platforms and build-tools contents
- **Platform tools:** `adb` and `fastboot` from PATH and detected Android SDKs, with parsed versions
- **Environment:** whitelisted `JAVA_HOME`, `ANDROID_HOME` and `ANDROID_SDK_ROOT` values plus a PATH summary; unrelated environment values and secrets are never exposed

Known detection limitations:

- Version commands have no timeout yet; the process abstraction is in place for a later timeout or cancellation step.
- Desktop environment detection applies to Linux only. Other platforms report unknown fields instead of guessing.
- Windows and macOS detection logic is covered by mocked tests and CI builds, not by runtime testing on those systems in this milestone.
- Common-installation scanning checks a small set of standard directories and does not search the whole disk.

## Continuous integration and builds

| Workflow | File | Trigger | Behavior |
| --- | --- | --- | --- |
| CI | `ci.yml` | Push to `main`, pull requests, manual run | Installs frontend dependencies, then runs lint, typecheck and production build. Runs Rust formatting, Clippy and tests with a Tauri mock IPC test. |
| Build Linux | `build-linux.yml` | Push to `main`, pull requests, manual run | Builds AppImage, DEB and RPM bundles and uploads them as workflow artifacts. |
| Build Windows | `build-windows.yml` | Push to `main`, pull requests, manual run | Builds NSIS and MSI bundles and uploads them as workflow artifacts. |
| Build macOS | `build-macos.yml` | Push to `main`, pull requests, manual run | Builds Apple Silicon and Intel app/DMG bundles and uploads them as workflow artifacts. |
| Release | `release.yml` | Push of a version tag such as `v0.1.0` | Builds all platforms and creates a **draft** GitHub release. Never publishes automatically. |

The build and release workflows use the repository-local Tauri CLI through `npx --prefix frontend tauri`. Workflows use Node.js npm caching and Rust workspace caching for `src-tauri`. GitHub Actions are pinned to release commit SHAs.

Bundle formats are set in `src-tauri/tauri.conf.json`. The release workflow creates draft releases only. The maintainer must review and publish each release manually. Signing and notarization credentials are not configured.

## Supported platform targets

- **Linux:** AppImage, DEB and RPM packages. Arch packaging remains a separate future task.
- **Windows:** Windows 10 and Windows 11, subject to Tauri and dependency support.
- **macOS:** supported releases for Apple Silicon and Intel, subject to Tauri and dependency support.

The Linux, Windows and macOS build workflows run on their matching GitHub Actions runners. A local build verifies only the host platform.

## Project structure

```text
.
├── .github/workflows/       CI, platform build and draft release workflows
├── frontend/                React 19, TypeScript and Vite application
│   ├── public/              Static frontend assets
│   ├── src/
│   │   ├── components/      Layout, theme, detection and shadcn/ui-style components
│   │   ├── hooks/           App info, system report and theme hooks
│   │   ├── lib/             Navigation data and class helpers
│   │   ├── pages/           Eight application pages
│   │   ├── types/           Shared TypeScript types
│   │   ├── App.tsx
│   │   ├── index.css        Tailwind CSS and theme tokens
│   │   └── main.tsx
│   ├── index.html
│   ├── package.json
│   └── vite.config.ts
├── src-tauri/               Tauri 2 and Rust backend
│   ├── capabilities/        Minimal Tauri permissions
│   ├── icons/               Application icons
│   ├── src/
│   │   ├── commands/        Registered Tauri commands
│   │   ├── detection/       Read-only OS, shell, environment, Java, SDK and tool detection
│   │   ├── lib.rs
│   │   └── main.rs
│   ├── Cargo.toml
│   ├── build.rs
│   └── tauri.conf.json
├── AGENTS.md                Project direction and engineering rules
├── CONTRIBUTING.md          Contribution basics
├── LICENSE                  MIT License
└── README.md                Project overview
```

`manifests/` and root-level `tests/` are planned for later phases. They are not created until they have a real use.

## Roadmap overview

1. Repository foundation — complete
2. Desktop application foundation — complete
3. System detection — complete
4. Core backend infrastructure — next
5. JDK management
6. Android SDK management
7. Environment management
8. Core UI for install, SDK and environment workflows
9. Reliability and security
10. Additional toolchains
11. Cross-platform release maturity

## Contributing

Read `CONTRIBUTING.md` and `AGENTS.md` before making changes.

## License

AkmaKit is licensed under the MIT License. See `LICENSE`.
