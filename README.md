<p align="center">
  <img src="ui/logo.png" width="120" alt="Code Extractor Pro logo">
</p>

<h1 align="center">Code Extractor Pro</h1>

<p align="center">
  Turn a whole project — or a single file — into one tidy document you can paste into an AI assistant.
</p>

<p align="center">
  <a href="https://github.com/Azadmanjiri/Code-Extractor-Pro/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/Azadmanjiri/Code-Extractor-Pro?style=flat-square"></a>
  <a href="https://github.com/Azadmanjiri/Code-Extractor-Pro/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/Azadmanjiri/Code-Extractor-Pro/total?style=flat-square"></a>
  <img alt="Platforms" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-4a6fa5?style=flat-square">
  <img alt="Built with Tauri" src="https://img.shields.io/badge/built%20with-Tauri%202-24c8db?style=flat-square&logo=tauri&logoColor=white">
  <img alt="Rust" src="https://img.shields.io/badge/backend-Rust-dea584?style=flat-square&logo=rust&logoColor=white">
  <a href="LICENSE"><img alt="License: Apache 2.0" src="https://img.shields.io/badge/license-Apache%202.0-blue?style=flat-square"></a>
</p>

<p align="center">
  <b><a href="README.fa.md">توضیحات فارسی</a></b>
</p>

---

## Download and install

Pick your platform. The links always point at the newest release, so they never go stale.

| Platform | Installer | Notes |
| --- | --- | --- |
| **Windows 10/11 (64-bit)** | [**CodeExtractorPro-windows-x64-setup.exe**](https://github.com/Azadmanjiri/Code-Extractor-Pro/releases/latest/download/CodeExtractorPro-windows-x64-setup.exe) | Recommended. Per-user install, no admin rights needed. |
| Windows (MSI) | [CodeExtractorPro-windows-x64.msi](https://github.com/Azadmanjiri/Code-Extractor-Pro/releases/latest/download/CodeExtractorPro-windows-x64.msi) | For managed / enterprise deployment. |
| **macOS 10.15+ (Intel & Apple Silicon)** | [**CodeExtractorPro-macos-universal.dmg**](https://github.com/Azadmanjiri/Code-Extractor-Pro/releases/latest/download/CodeExtractorPro-macos-universal.dmg) | Universal binary. Unsigned — see below. |
| **Linux (64-bit)** | [**CodeExtractorPro-linux-x86_64.AppImage**](https://github.com/Azadmanjiri/Code-Extractor-Pro/releases/latest/download/CodeExtractorPro-linux-x86_64.AppImage) | Portable, no install needed. |
| Linux (Debian/Ubuntu) | [CodeExtractorPro-linux-amd64.deb](https://github.com/Azadmanjiri/Code-Extractor-Pro/releases/latest/download/CodeExtractorPro-linux-amd64.deb) | `sudo apt install ./CodeExtractorPro-linux-amd64.deb` |

Prefer to browse everything at once? Go to the [releases page](https://github.com/Azadmanjiri/Code-Extractor-Pro/releases/latest).

<details>
<summary><b>First-run notes for unsigned builds</b></summary>

The installers are not code-signed yet, so the operating system shows a one-time warning:

- **Windows** — SmartScreen may say *"Windows protected your PC"*. Click **More info → Run anyway**.
- **macOS** — Gatekeeper may say the app is from an unidentified developer. Right-click the app → **Open** → **Open**, or run once:
  ```bash
  xattr -dr com.apple.quarantine "/Applications/Code Extractor Pro.app"
  ```
- **Linux AppImage** — make it executable first:
  ```bash
  chmod +x CodeExtractorPro-linux-x86_64.AppImage
  ./CodeExtractorPro-linux-x86_64.AppImage
  ```

</details>

## Screenshot

<p align="center">
  <img src="assets/screenshot.png" width="1000" alt="Code Extractor Pro extracting a project: drop zone, progress bar, live preview and statistics">
  <br>
  <sub>Extracting a project: input on the left, live progress and per-file preview underneath.</sub>
</p>

## What it does

When you ask an AI assistant to change your project you usually have to hand it the code first.
Doing that by hand means opening ten files, copying each one, and inventing a separator.
Code Extractor Pro does that in one go:

1. Point it at a **project folder** (or a single file) — browse or drag & drop.
2. Choose **which extensions** to include and which folders to skip.
3. Pick an output format — **txt**, **json** or **md**.
4. Press **Start Extraction**. The result is one file containing every selected source file,
   each labelled with its relative path.

### Features

- **Project or single-file mode** — walk a folder recursively, or grab just one file.
- **Extension filters** — 34 defaults (`.py`, `.ts`, `.tsx`, `.rs`, `.go`, `.java`, `.vue`, …);
  toggle them as chips, select all / clear / reset. Special files such as `Dockerfile`,
  `Makefile`, `.gitignore` and `.env.example` are always picked up.
- **Excluded folders** — `node_modules`, `.git`, `venv`, `target`, `dist`, `build` and more are
  skipped by default; add or remove any folder name. Dot-folders and dot-files are skipped
  unless *Include hidden files* is ticked.
- **Three output formats** — readable text, structured JSON for scripts, or Markdown with
  fenced code blocks.
- **Live progress** — progress bar, per-file preview, elapsed time, ETA, and a statistics
  panel (files, size, file types, processing time, memory, errors).
- **Pause, resume and cancel** — a long scan can be paused or stopped at any moment.
- **Saved projects** — store a project's path, mode, extensions, exclusions and format under a
  name, then reload it from the *Quick Load Project* dropdown on the Input tab.
- **Log tab** — timestamped info/warning/error lines with search, level filter, copy and export.
- **Output helpers** — copy the generated file to the clipboard (first 1 MB, with a truncation
  note), open the output folder, jump back to recent outputs.
- **Tray icon** — closing the window sends the app to the tray; the tooltip shows the current
  percentage, a double-click brings the window back, and a desktop notification fires when the
  extraction finishes or fails.
- **Offline and private** — nothing leaves your machine: no network calls, no telemetry, no account.

## Output formats

Given a project `shop-api` with `src/main.ts` and `package.json`, a `.txt` output looks like:

```text
================================================================================
Project: D:\Projects\shop-api
Generated: 2026-12-22 10:14:03
Total files: 2
Total size: 1.2 KB
================================================================================

File: package.json
------------------------------------------------------------
{ "name": "shop-api", ... }

================================================================================

File: src/main.ts
------------------------------------------------------------
import "reflect-metadata";
...
================================================================================
```

`.json` writes an array of objects, one per file:

```json
[
  {
    "file": "src/main.ts",
    "extension": ".ts",
    "size": 812,
    "content": "import \"reflect-metadata\";\n..."
  }
]
```

`.md` writes a Markdown document with a heading per file and fenced code blocks:

````markdown
# Code Extract: shop-api

- **Project**: `D:\Projects\shop-api`
- **Generated**: 2026-12-22 10:14:03
- **Total files**: 2
- **Total size**: 1.2 KB

---

## `src/main.ts`

```
import "reflect-metadata";
...
```
````

Files larger than 10 MB are skipped (the reason is logged), and the output file is suggested as
`<project>_extract_<date>.<ext>` next to your last output folder.

## Where your data lives

Settings and saved projects are two plain JSON files in your home directory:

| OS | Folder |
| --- | --- |
| Windows | `%USERPROFILE%\.code_extractor_pro\` |
| macOS | `~/.code_extractor_pro/` |
| Linux | `~/.code_extractor_pro/` |

- `settings.json` — extensions, excluded folders, output format, recent outputs and options.
- `projects.json` — saved project entries.

The extracted documents are written wherever you point the *Output* field.

## Build from source

**Prerequisites:** [Rust](https://rustup.rs) (stable), [Node.js](https://nodejs.org) 18+ and the
[Tauri system dependencies](https://tauri.app/start/prerequisites/) for your OS (WebView2 on
Windows, Xcode command line tools on macOS, `libwebkit2gtk-4.1-dev`, `libayatana-appindicator3-dev`
and `build-essential` on Linux — the app uses a tray icon).

```bash
git clone https://github.com/Azadmanjiri/Code-Extractor-Pro.git
cd Code-Extractor-Pro
npm install
npm run tauri dev      # development window
npm run tauri build    # production installers in target/release/bundle/
cargo test             # unit tests for the scanner, config and projects modules
```

This repository uses Tauri's flat layout: `Cargo.toml`, `tauri.conf.json`, `src/`, `ui/` and
`icons/` all live in the repository root.

## Project structure

```
.
├── src/                      # Rust backend
│   ├── main.rs               # Tauri commands, tray icon, window events, drag & drop
│   ├── scanner.rs            # recursive walk, filters, pause/resume, txt/json/md writers
│   ├── config.rs             # settings file, defaults, path & newline helpers
│   ├── projects.rs           # saved project entries
│   └── stats.rs              # progress statistics and process memory
├── ui/                       # frontend: no framework, plain HTML/CSS/JS
│   ├── index.html
│   ├── styles.css
│   ├── app.js
│   └── logo.png
├── capabilities/default.json
├── icons/                    # platform icons
├── tauri.conf.json
└── .github/workflows/release.yml
```

## Releases

Installers are built by GitHub Actions on every `v*` tag — Windows (NSIS + MSI), macOS (universal
DMG) and Linux (AppImage + DEB). The workflow publishes them to a single release with stable file
names, which is what makes the download links above permanent.

To cut a release:

1. Bump the version in `tauri.conf.json` and `Cargo.toml`.
2. Commit, then push a tag:
   ```bash
   git tag v2.0.1
   git push origin v2.0.1
   ```
3. Wait for the **Release** workflow to finish — the new version appears on the
   [releases page](https://github.com/Azadmanjiri/Code-Extractor-Pro/releases).

The workflow can also be started manually from the Actions tab to produce installers without
publishing a release.

## Contributing

Issues and pull requests are welcome. The frontend is intentionally plain HTML/CSS/JS with no
build step, and the Rust side keeps each concern in its own module — please keep it that way.

## License

Licensed under the [Apache License 2.0](LICENSE).
