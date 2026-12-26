#!/usr/bin/env python3
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Automated license, SPDX, and dependency-boundary auditor for PS5-PerfKit."""
from __future__ import annotations

import json
import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

REQUIRED_ROOT_FILES = [
    "LICENSE-MIT",
    "LICENSE-APACHE",
    "LICENSE-GPL-3.0",
    "THIRD_PARTY_NOTICES.md",
    "docs/LICENSING.md",
]

PERMISSIVE_ALLOWED_DEPS = {
    "MIT",
    "Apache-2.0",
    "MIT OR Apache-2.0",
    "Apache-2.0 OR MIT",
    "MIT/Apache-2.0",
    "Apache-2.0/MIT",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "ISC",
    "Zlib",
    "Unicode-3.0",
    "(MIT OR Apache-2.0) AND Unicode-3.0",
    "Unlicense OR MIT",
    "Unlicense/MIT",
    "MIT OR Unlicense",
    "Apache-2.0 OR BSL-1.0",
    "Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT",
    "MIT OR Apache-2.0 OR Zlib",
    "BSD-2-Clause OR Apache-2.0 OR MIT",
}

SCAN_DIRS = ["crates", "adapters", "tools", "tests", "desktop", "skills", "agents"]
SOURCE_EXTS = {".rs", ".c", ".cpp", ".h", ".hpp", ".cs", ".py"}
SKIP_DIR_NAMES = {"target", "bin", "obj", "__pycache__", ".git"}


def expected_spdx_for(rel: Path) -> str:
    parts = rel.parts
    if len(parts) >= 2 and parts[0] == "adapters" and parts[1].startswith("ps5-"):
        return "GPL-3.0-or-later"
    if parts[0] in ("skills", "agents"):
        return "MIT"
    return "MIT OR Apache-2.0"


def check_root_files(errors: list[str]) -> None:
    for rel in REQUIRED_ROOT_FILES:
        path = ROOT / rel
        if not path.is_file() or path.stat().st_size == 0:
            errors.append(f"Missing required license/notice file: {rel}")


def check_spdx_headers(errors: list[str]) -> int:
    checked = 0
    for top in SCAN_DIRS:
        base = ROOT / top
        if not base.exists():
            continue
        for dirpath, dirnames, filenames in os.walk(base):
            dirnames[:] = [d for d in dirnames if d not in SKIP_DIR_NAMES]
            for name in sorted(filenames):
                path = Path(dirpath) / name
                if path.suffix not in SOURCE_EXTS:
                    continue
                rel = path.relative_to(ROOT)
                expected = expected_spdx_for(rel)
                head = path.read_text(encoding="utf-8", errors="replace").splitlines()[:5]
                tag = f"SPDX-License-Identifier: {expected}"
                if not any(tag in line for line in head):
                    errors.append(f"{rel}: missing '{tag}' in top 5 lines")
                checked += 1
    return checked


def find_cargo() -> str:
    cargo_bin = Path.home() / ".cargo" / "bin" / ("cargo.exe" if os.name == "nt" else "cargo")
    return str(cargo_bin) if cargo_bin.exists() else "cargo"


def check_cargo_metadata(errors: list[str]) -> dict:
    if not (ROOT / "Cargo.toml").exists():
        errors.append("Root Cargo.toml missing")
        return {}
    proc = subprocess.run(
        [find_cargo(), "metadata", "--format-version", "1"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
    )
    if proc.returncode != 0:
        errors.append(f"cargo metadata failed: {proc.stderr.strip()}")
        return {}
    meta = json.loads(proc.stdout)
    pkgs = {p["id"]: p for p in meta["packages"]}
    ws_ids = set(meta["workspace_members"])
    nodes = {n["id"]: n["deps"] for n in meta["resolve"]["nodes"]}

    audit = {"workspace": [], "external": []}

    def transitive_deps(pkg_id: str) -> set[str]:
        seen: set[str] = set()
        stack = [d["pkg"] for d in nodes.get(pkg_id, [])]
        while stack:
            cur = stack.pop()
            if cur in seen:
                continue
            seen.add(cur)
            for d in nodes.get(cur, []):
                stack.append(d["pkg"])
        return seen

    for wid in sorted(ws_ids):
        pkg = pkgs[wid]
        manifest = Path(pkg["manifest_path"]).resolve()
        rel = manifest.relative_to(ROOT.resolve())
        expected = expected_spdx_for(rel)
        actual = pkg.get("license")
        audit["workspace"].append({
            "name": pkg["name"],
            "path": str(rel.parent).replace("\\", "/"),
            "license": actual,
            "expected": expected,
        })
        if actual != expected:
            errors.append(f"Crate {pkg['name']} ({rel}): license={actual!r}, expected={expected!r}")

        if expected == "MIT OR Apache-2.0":
            for dep_id in transitive_deps(wid):
                dep = pkgs[dep_id]
                dep_lic = dep.get("license") or ""
                if "GPL" in dep_lic.upper() or dep_lic not in PERMISSIVE_ALLOWED_DEPS:
                    errors.append(
                        f"Permissive crate {pkg['name']} depends on {dep['name']} with license {dep_lic!r}"
                    )

    for pid, pkg in sorted(pkgs.items(), key=lambda kv: kv[1]["name"]):
        if pid in ws_ids:
            continue
        audit["external"].append({
            "name": pkg["name"],
            "version": pkg["version"],
            "license": pkg.get("license") or "UNKNOWN",
        })
    return audit


def main() -> int:
    errors: list[str] = []
    check_root_files(errors)
    spdx_count = check_spdx_headers(errors)
    audit = check_cargo_metadata(errors)

    report = {
        "status": "FAIL" if errors else "PASS",
        "spdx_files_checked": spdx_count,
        "workspace_crates": audit.get("workspace", []),
        "external_dependencies": audit.get("external", []),
        "errors": errors,
    }
    print(json.dumps(report, indent=2, ensure_ascii=False))
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
