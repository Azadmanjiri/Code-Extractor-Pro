#!/usr/bin/env python3
"""Collect Tauri bundle outputs into ``dist/`` with stable, version-less names.

The README links to ``/releases/latest/download/<name>`` so every asset must keep
the same file name across releases. Tauri names its bundles after the product
name, version and target triple, which changes on every bump, therefore the
installers are copied here under a fixed name before being uploaded.

Runs on the Windows, macOS and Linux runners, so it must stay dependency free.
"""

from __future__ import annotations

import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TARGET_DIRS = (ROOT / "target", ROOT / "src-tauri" / "target")
OUT_DIR = ROOT / "dist"

# (file suffix, published asset name) - order matters, the first match wins.
RULES = (
    ("-setup.exe", "CodeExtractorPro-windows-x64-setup.exe"),
    (".msi", "CodeExtractorPro-windows-x64.msi"),
    (".dmg", "CodeExtractorPro-macos-universal.dmg"),
    (".AppImage", "CodeExtractorPro-linux-x86_64.AppImage"),
    (".deb", "CodeExtractorPro-linux-amd64.deb"),
)


def main() -> int:
    found_any = [d for d in TARGET_DIRS if d.is_dir()]
    if not found_any:
        return fail("missing build directory: " + ", ".join(str(d) for d in TARGET_DIRS))

    OUT_DIR.mkdir(exist_ok=True)
    copied: list[str] = []

    for target_dir in found_any:
        for bundle_dir in sorted(target_dir.rglob("bundle")):
            if not bundle_dir.is_dir():
                continue
            for file in sorted(bundle_dir.rglob("*")):
                if not file.is_file():
                    continue
                for suffix, asset_name in RULES:
                    if not file.name.endswith(suffix):
                        continue
                    destination = OUT_DIR / asset_name
                    if destination.exists():
                        break
                    shutil.copy2(file, destination)
                    print(f"collected {file.relative_to(ROOT)} -> dist/{asset_name}")
                    copied.append(asset_name)
                    break

    if not copied:
        return fail("no installer found, did the bundling step fail?")

    print(f"\n{len(copied)} installer(s) ready:")
    for name in copied:
        size = (OUT_DIR / name).stat().st_size / (1024 * 1024)
        print(f"  - {name} ({size:.1f} MB)")
    return 0


def fail(message: str) -> int:
    print(f"error: {message}", file=sys.stderr)
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
