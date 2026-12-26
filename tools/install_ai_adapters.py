#!/usr/bin/env python3
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Materializes PS5-PerfKit Codex & Claude local skills/personas from docs/IA/fonte.json,
enriching skill bodies with real verified commands from 12-TOOLS (perfkit-cli)."""
from __future__ import annotations

import argparse
import json
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT_SOURCE = ROOT / "docs" / "IA" / "fonte.json"

REAL_COMMANDS_BY_SKILL: dict[str, list[str]] = {
    "ps5-performance-audit": [
        "cargo run --release -p perfkit-cli -- summary <entrada.json> --format html --out resumo.html",
        "python tools/check_licenses.py",
    ],
    "ps5-benchmark": [
        "cargo run --release -p perfkit-cli -- import <pasta_benchmarks> --out catalogo.json",
        "cargo run --release -p perfkit-cli -- summary <entrada.json> --format json",
    ],
    "ps5-frame-pacing": [
        "cargo run --release -p perfkit-cli -- summary <entrada.json> --target-fps 60 --format html --out pacing.html",
        "cargo run --release -p perfkit-cli -- summary <entrada.json> --format csv --out frames.csv",
    ],
    "ps5-regression-detector": [
        "cargo run --release -p perfkit-cli -- compare <baseline.json> <candidata.json> --format json",
        "cargo run --release -p perfkit-cli -- compare <baseline.json> <candidata.json> --format html --out ab.html",
    ],
    "ps5-cpu-profiler": [
        "cargo run --release -p perfkit-clock --example clock_bench",
        "cargo run --release -p perfkit-trace --example trace_bench",
        "cargo run --release -p perfkit-cli -- summary <entrada.json> --format perfetto --out timeline.json",
    ],
    "ps5-gpu-profiler": [
        "cargo run --release -p perfkit-cli -- summary <entrada.json> --format perfetto --out gpu_timeline.json",
    ],
    "ps5-performance-review": [
        "cargo run --release -p perfkit-cli -- compare <baseline.json> <candidata.json> --format json",
        "python tools/check_licenses.py",
    ],
}


def _quote(val: str) -> str:
    return json.dumps(val, ensure_ascii=False)


def render_adapters(source: Path = DEFAULT_SOURCE) -> dict[str, str]:
    data = json.loads(source.read_text(encoding="utf-8"))
    files: dict[str, str] = {}
    for group in ("skills", "personas"):
        for item in data[group].values():
            name = item["name"]
            if not name.startswith("ps5-") or not name.replace("-", "").isalnum():
                raise ValueError(f"Invalid adapter name: {name}")
            body = item["body"]
            if group == "skills":
                cmds = REAL_COMMANDS_BY_SKILL.get(name)
                if cmds:
                    block = "\n".join(f"- `{cmd}`" for cmd in cmds)
                    body = f"{body}\n\n## Comandos reais do PS5-PerfKit (`12-TOOLS`)\n{block}"
            md = f"---\nname: {name}\ndescription: {_quote(item['description'])}\n---\n\n{body}\n"
            if group == "skills":
                for folder in (".agents", ".claude"):
                    files[f"{folder}/skills/{name}/SKILL.md"] = md
            else:
                files[f".claude/agents/{name}.md"] = md
                toml_body = (
                    f"name = {_quote(name)}\n"
                    f"description = {_quote(item['description'])}\n"
                    f"developer_instructions = {_quote(body)}\n"
                )
                if tomllib.loads(toml_body)["name"] != name:
                    raise ValueError(f"TOML validation failed for {name}")
                files[f".codex/agents/{name}.toml"] = toml_body
    if len(files) != 58:
        raise ValueError(f"Incomplete adapter catalog: {len(files)} != 58")
    return files


def install(project_dir: Path, cli: str = "ambos", apply: bool = False, source: Path = DEFAULT_SOURCE) -> list[str]:
    root = project_dir.resolve(strict=True)
    if not root.is_dir() or root == Path.home().resolve() or root.parent == root:
        raise ValueError("Invalid target project directory")
    rendered = render_adapters(source)
    todo: list[tuple[Path, str]] = []
    for rel, content in rendered.items():
        if cli != "ambos" and (cli == "claude") != rel.startswith(".claude/"):
            continue
        target = root / rel
        if target.resolve() != target:
            raise ValueError(f"Unsafe path: {rel}")
        if target.exists():
            if target.is_file() and target.read_bytes() == content.encode("utf-8"):
                continue
            raise FileExistsError(f"Conflict, no files written: {rel}")
        todo.append((target, content))
    if apply:
        for target, content in todo:
            target.parent.mkdir(parents=True, exist_ok=True)
            with target.open("xb") as stream:
                stream.write(content.encode("utf-8"))
    return [str(t.relative_to(root)).replace("\\", "/") for t, _ in todo]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("project", type=Path)
    parser.add_argument("--cli", choices=["ambos", "claude", "codex"], default="ambos")
    parser.add_argument("--apply", action="store_true")
    args = parser.parse_args()
    planned = install(args.project, cli=args.cli, apply=args.apply)
    for rel in planned:
        print(rel)
    print(len(planned), "criados" if args.apply else "previstos")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
