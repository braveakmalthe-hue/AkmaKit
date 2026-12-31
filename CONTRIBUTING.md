# Contributing to AkmaKit

Thank you for your interest in AkmaKit. Please read `AGENTS.md` before making changes. It defines the project direction, architecture, security rules and engineering standards.

## Project status

AkmaKit is in early development. The Tauri 2 desktop scaffold exists, with a React 19 frontend, a Rust backend, Tauri IPC commands and GitHub Actions workflows. Read-only system detection and core backend infrastructure are implemented. Toolchain installation, environment changes and management features are planned for later phases.

## Ground rules

- Keep changes focused on the current milestone and preserve unrelated code.
- Do not add fake implementations or placeholder success responses.
- Do not commit secrets, tokens, signing certificates or credentials.
- Do not add generated build output or dependency directories.
- Run the relevant checks before opening a pull request. See `README.md` for frontend and Rust commands. CI runs lint, typecheck, frontend build, Rust formatting, Clippy and tests automatically.
- Do not make a release public automatically. Release workflows must create draft releases only.
- Do not add broad Tauri permissions. Keep capabilities minimal and review any plugin before adding it.
- Respect the MIT license and the licenses of third-party dependencies.

## Reporting problems

Open an issue with clear steps to reproduce, the expected result, the actual result, and your operating system and version where relevant. Remove personal information and secrets from logs before attaching them.

## License

By contributing, you agree that your contributions are licensed under the MIT License in `LICENSE`.
