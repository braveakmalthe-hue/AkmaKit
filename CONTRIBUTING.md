# Contributing to AkmaKit

Thank you for your interest in AkmaKit. Please read `AGENTS.md` before making changes. It defines the project direction, architecture, security rules and engineering standards.

## Project status

AkmaKit is in early development. The repository foundation and GitHub Actions workflows are in place. The Tauri 2 desktop scaffold, Rust backend and React frontend do not exist yet. Development setup instructions will be added with the scaffold in Phase 2.

## Ground rules

- Keep changes focused on the current milestone and preserve unrelated code.
- Do not add fake implementations or placeholder success responses.
- Do not commit secrets, tokens, signing certificates or credentials.
- Do not add generated build output or dependency directories.
- Run the relevant checks when the application scaffold exists. CI will run available frontend and Rust checks automatically.
- Do not make a release public automatically. Release workflows must create draft releases only.
- Respect the MIT license and the licenses of third-party dependencies.

## Reporting problems

Open an issue with clear steps to reproduce, the expected result, the actual result, and your operating system and version where relevant. Remove personal information and secrets from logs before attaching them.

## License

By contributing, you agree that your contributions are licensed under the MIT License in `LICENSE`.
