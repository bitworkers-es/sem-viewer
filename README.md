# Sem Viewer

Desktop viewer for [sem](https://github.com/ataraxy-labs/sem): see which functions, classes and
methods changed in a git repository, refreshed live. English and Spanish.

*Visor de escritorio para sem: muestra qué funciones, clases y métodos han cambiado. En inglés y español.*

> Unofficial viewer, not affiliated with the authors of sem.

## Download

Installers for Windows, macOS (Apple Silicon and Intel) and Linux are in the repository's
[Releases](https://github.com/bitworkers-es/sem-viewer/releases) section.

The app is not signed with a paid certificate:

- **macOS:** after the first warning, System Settings → Privacy & Security → *Open Anyway*.
- **Windows:** in the SmartScreen warning, *More info* → *Run anyway*.

## Requirement

`sem` must be installed (`brew install sem-cli`, `winget install AtaraxyLabs.sem`).
If it lives in an unusual path, set `SEM_BIN`.

## Development

    pnpm install
    pnpm tauri dev

## Build

    pnpm tauri build

It builds for the system it runs on.

## Release

Pushing a `v0.1.0` tag runs GitHub Actions, which builds the four installers and creates a
draft release. Review it and publish it from GitHub.

## Author

Developed by BitWorkers · hola@bitworkers.es

## License

MIT
