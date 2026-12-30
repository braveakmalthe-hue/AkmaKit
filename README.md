# AkmaKit

**Everything you need. One toolkit.**

AkmaKit Desktop is an open-source, cross-platform desktop toolkit for installing, configuring, managing, verifying and diagnosing developer toolchains.

The initial focus is Android development tooling without requiring Android Studio as the IDE or an emulator. The long-term direction is a modular toolkit that can support other developer ecosystems.

## Project status

AkmaKit is in early development.

- **Phase 1 — Repository foundation:** in place. The repository has project instructions, a license, ignore rules, contribution notes and GitHub Actions workflows.
- **Phase 2 — Desktop application foundation:** not started. The Tauri 2 scaffold, Rust backend, React frontend and Tauri configuration do not exist yet.

No application builds are available yet. The workflows detect whether the application scaffold exists. When it is absent, they skip application checks and builds, and they report a clear notice. The workflows do not fail on the current empty application state.

## Planned technology stack

- Tauri 2 desktop shell
- Rust backend
- React 19, TypeScript, Vite, Tailwind CSS, shadcn/ui and Lucide icons

## Repository contents

```text
.
├── .github/workflows/   GitHub Actions CI/CD workflows
├── AGENTS.md            Project direction and engineering rules
├── CONTRIBUTING.md      Contribution basics
├── LICENSE              MIT License
└── README.md            Project overview
```

Application source directories will be added with the Phase 2 scaffold.

## Continuous integration and builds

| Workflow | File | Trigger | Current behavior |
| --- | --- | --- | --- |
| CI | `ci.yml` | Push to `main`, pull requests, manual run | Runs frontend checks when a `package.json` exists and Rust checks when the `src-tauri` scaffold exists. Skips with a notice when neither exists. |
| Build Linux | `build-linux.yml` | Push to `main`, pull requests, manual run | Builds Linux bundles and uploads workflow artifacts when the Tauri scaffold exists. Skips with a notice until then. |
| Build Windows | `build-windows.yml` | Push to `main`, pull requests, manual run | Builds Windows bundles and uploads workflow artifacts when the Tauri scaffold exists. Skips with a notice until then. |
| Build macOS | `build-macos.yml` | Push to `main`, pull requests, manual run | Builds Apple Silicon and Intel bundles and uploads workflow artifacts when the Tauri scaffold exists. Skips with a notice until then. |
| Release | `release.yml` | Push of a version tag such as `v0.1.0` | Builds all platforms and creates a **draft** GitHub release when the Tauri scaffold exists. Skips with a notice until then. Never publishes automatically. |

The workflows use `tauri-apps/tauri-action` v1 and GitHub Actions pinned to release commit SHAs.

Bundle formats come from the future `src-tauri/tauri.conf.json`. This phase does not configure them. Planned Linux formats are AppImage, DEB and RPM. Planned Windows formats are MSI and NSIS. Planned macOS format is DMG.

## Prerequisites for platform builds

The Linux, Windows, macOS and release builds must wait for the Phase 2 Tauri scaffold. They can run after these files and settings exist:

- `src-tauri/Cargo.toml` and `src-tauri/tauri.conf.json`
- The Tauri 2 Rust application source and its bundle configuration
- A frontend manifest at `package.json` or `frontend/package.json`
- Frontend dependencies that the Tauri build command needs
- A `package-lock.json` for reproducible `npm ci` installs. CI falls back to `npm install` when no lockfile exists.
- Any frontend `lint`, `typecheck` and `build` scripts that CI should run. CI uses `--if-present` for these scripts.

Signing and notarization credentials are not configured. The release workflow creates draft releases only. The maintainer must review and publish each release manually.

## Development setup

Development setup instructions are not available yet. They will be added with the Tauri 2 scaffold in Phase 2.

## Contributing

Read `CONTRIBUTING.md` and `AGENTS.md` before making changes.

## License

AkmaKit is licensed under the MIT License. See `LICENSE`.
