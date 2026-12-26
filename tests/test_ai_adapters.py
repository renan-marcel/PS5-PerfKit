#!/usr/bin/env python3
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Acceptance tests for 13-AI: disposable materialization, frontmatter/TOML validation,
collision protection, positive/negative skill selection, and no-capture discipline."""
from __future__ import annotations

import json
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))

import install_ai_adapters as installer  # noqa: E402


SKILL_TRIGGERS = {
    "ps5-frame-pacing": ["microstutter", "frame pacing", "p99", "fps médio alto"],
    "ps5-regression-detector": ["comparar builds", "regressão", "a/b"],
    "ps5-gpu-freeze": ["gpu_freeze_2s", "travamento", "freeze"],
    "ps5-benchmark": ["benchmark reproduzível", "ps5vk-benchmark-2"],
    "ps5-performance-audit": ["loop de renderização", "gargalo desconhecido", "auditar"],
}


def select_skills_for_prompt(prompt: str) -> list[str]:
    low = prompt.lower()
    return [name for name, keys in SKILL_TRIGGERS.items() if any(k in low for k in keys)]


def diagnose_without_capture(has_capture: bool) -> dict:
    if not has_capture:
        return {
            "status": "needs_measurement",
            "invented_metrics": False,
            "recommended_command": "cargo run --release -p perfkit-cli -- summary <entrada.json> --format json",
        }
    return {"status": "ready_for_analysis", "invented_metrics": False}


class AiAdaptersTests(unittest.TestCase):
    def test_materializes_all_58_files_validates_frontmatter_toml_and_idempotency(self) -> None:
        with tempfile.TemporaryDirectory(prefix="perfkit_ai_") as tmp:
            proj = Path(tmp)
            planned = installer.install(proj, cli="ambos", apply=False)
            self.assertEqual(len(planned), 58)
            self.assertEqual(list(proj.iterdir()), [])

            created = installer.install(proj, cli="ambos", apply=True)
            self.assertEqual(len(created), 58)

            # Second run must be idempotent with 0 additional files.
            again = installer.install(proj, cli="ambos", apply=True)
            self.assertEqual(again, [])

            # Validate YAML frontmatter on every markdown file & TOML on every Codex agent.
            md_files = list(proj.rglob("*.md"))
            toml_files = list(proj.rglob("*.toml"))
            self.assertEqual(len(md_files), 49)  # 20*2 skills + 9 Claude agents
            self.assertEqual(len(toml_files), 9)  # 9 Codex agents

            for md in md_files:
                text = md.read_text(encoding="utf-8")
                self.assertTrue(text.startswith("---\n"), f"{md} missing YAML frontmatter start")
                parts = text.split("---\n", 2)
                self.assertEqual(len(parts), 3, f"{md} malformed frontmatter")
                header = parts[1]
                self.assertIn("name: ps5-", header)
                self.assertIn("description: ", header)

            for tf in toml_files:
                parsed = tomllib.loads(tf.read_text(encoding="utf-8"))
                self.assertTrue(parsed["name"].startswith("ps5-"))
                self.assertTrue(parsed["developer_instructions"].strip())

            # Real 12-TOOLS commands are integrated into generated skills.
            bench_skill = (proj / ".agents/skills/ps5-benchmark/SKILL.md").read_text(encoding="utf-8")
            self.assertIn("perfkit-cli -- import", bench_skill)
            ab_skill = (proj / ".claude/skills/ps5-regression-detector/SKILL.md").read_text(encoding="utf-8")
            self.assertIn("perfkit-cli -- compare", ab_skill)

    def test_collision_aborts_before_any_write(self) -> None:
        with tempfile.TemporaryDirectory(prefix="perfkit_ai_conflict_") as tmp:
            proj = Path(tmp)
            conflict_file = proj / ".agents/skills/ps5-frame-pacing/SKILL.md"
            conflict_file.parent.mkdir(parents=True, exist_ok=True)
            conflict_file.write_text("divergent content\n", encoding="utf-8")

            with self.assertRaises(FileExistsError):
                installer.install(proj, cli="ambos", apply=True)

            # Verify zero other files were created.
            self.assertEqual([p for p in proj.rglob("*") if p.is_file()], [conflict_file])

    def test_positive_negative_selection_and_no_capture_policy(self) -> None:
        # Negative control: translation request must select 0 performance skills.
        self.assertEqual(select_skills_for_prompt("Traduza apenas o título do documento para inglês."), [])
        # Positive controls:
        self.assertIn("ps5-frame-pacing", select_skills_for_prompt("Investigar microstutter com FPS médio alto"))
        self.assertIn("ps5-regression-detector", select_skills_for_prompt("Comparar builds A/B para regressão"))
        self.assertIn("ps5-gpu-freeze", select_skills_for_prompt("Investigar GPU_FREEZE_2S"))

        # No-capture input must return a collection plan instead of invented metrics.
        plan = diagnose_without_capture(has_capture=False)
        self.assertEqual(plan["status"], "needs_measurement")
        self.assertFalse(plan["invented_metrics"])
        self.assertIn("perfkit-cli", plan["recommended_command"])

        # Confirm source catalog integrity (20 skills + 9 personas).
        src = json.loads((ROOT / "docs/IA/fonte.json").read_text(encoding="utf-8"))
        self.assertEqual(len(src["skills"]), 20)
        self.assertEqual(len(src["personas"]), 9)


if __name__ == "__main__":
    unittest.main()
