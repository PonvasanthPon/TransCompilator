#!/usr/bin/env python3
"""Verify every Learn Hub example and exercise on the real tc_wasm.wasm.

The script is deliberately dependency-free: it reuses the same Node WebAssembly
bridge as the browser worker and performs static checks for the seven-color
palette, navigation, and service-worker precaching.
"""

from __future__ import annotations

import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SITE = ROOT / "web" / "site"
DATA = SITE / "learn-data.json"
WASM = SITE / "tc_wasm.wasm"
EVAL = ROOT / "scripts" / "wasm_eval.mjs"

ALLOWED_HEX = {
    "#000000",
    "#f6f8fa",
    "#ffffff",
    "#ff383c",
    "#ffcc00",
    "#34c759",
    "#0088ff",
}
HEX_RE = re.compile(r"#[0-9a-fA-F]{3,8}\b")
SNAKE_RE = re.compile(r"\b[a-z][a-z0-9]*_[a-z0-9_]+\b")
CONTROL_COLON_RE = re.compile(r"^\s*(If|Else|Otherwise|While|Repeat|For|Loop|Unless)\b.*:\s*$", re.IGNORECASE)
SINGLE_LETTER_DECL_RE = re.compile(
    r"\b(?:The|Let|Set|Create|Keep|Start|Add|Subtract)\s+(?:a\s+)?([ijn])\b",
    re.IGNORECASE,
)


def fail(message: str) -> None:
    print(f"FAIL: {message}")


def load_data() -> dict:
    if not DATA.exists():
        raise SystemExit(f"missing {DATA}; run the Learn Hub build first")
    return json.loads(DATA.read_text(encoding="utf-8"))


def flatten(data: dict):
    examples = []
    exercises = []
    chapters = []
    for part in data["parts"]:
        for chapter in part["chapters"]:
            chapters.append((part, chapter))
            for block in chapter["blocks"]:
                if block.get("type") == "example":
                    examples.append((part, chapter, block))
            if "exercise" in chapter:
                exercises.append((part, chapter, chapter["exercise"]))
    return chapters, examples, exercises


def evaluate(codes: list[dict]) -> dict[str, dict]:
    if not WASM.exists():
        raise SystemExit(
            f"missing {WASM}; run `make web` before `python3 scripts/verify_learn_examples.py`"
        )
    with tempfile.TemporaryDirectory(prefix="tc-learn-verify-") as temporary:
        temp = Path(temporary)
        jobs = []
        for index, job in enumerate(codes):
            source = temp / f"{index}.eng"
            source.write_text(job["code"], encoding="utf-8")
            jobs.append({"id": job["id"], "path": str(source)})
        jobs_path = temp / "jobs.json"
        out_path = temp / "out.json"
        jobs_path.write_text(json.dumps(jobs), encoding="utf-8")
        completed = subprocess.run(
            ["node", str(EVAL), str(WASM), str(jobs_path), str(out_path)],
            cwd=ROOT,
            capture_output=True,
            text=True,
        )
        if completed.returncode != 0:
            raise SystemExit(
                "node wasm evaluator failed:\n"
                + completed.stdout
                + completed.stderr
            )
        results = json.loads(out_path.read_text(encoding="utf-8"))
    by_id = {}
    for result in results:
        if "error" in result:
            fail(f"{result['id']}: evaluator error: {result['error']}")
            continue
        by_id[str(result["id"])] = result["payload"]
    return by_id


def check_payload(label: str, payload: dict, expected_output: str | None, expected_error: str | None) -> list[str]:
    problems = []
    if expected_error:
        codes = {item.get("code") for item in payload.get("diagnostics", [])}
        if expected_error not in codes:
            problems.append(
                f"{label}: expected diagnostic {expected_error}, got "
                + (", ".join(sorted(code for code in codes if code)) or "none")
            )
        return problems
    if not payload.get("ok"):
        problems.append(f"{label}: compile/run failed")
    if payload.get("exit_code") != 0:
        problems.append(f"{label}: exit_code={payload.get('exit_code')} stderr={payload.get('stderr')!r}")
    actual = payload.get("stdout", "")
    if actual != expected_output:
        problems.append(
            f"{label}: stdout mismatch\n  expected {expected_output!r}\n  actual   {actual!r}"
        )
    return problems


def check_prose(label: str, text: str) -> list[str]:
    problems = []
    if SNAKE_RE.search(text):
        problems.append(f"{label}: snake_case identifier in code")
    if "End." in text:
        problems.append(f"{label}: literal `End.` in code")
    for line in text.splitlines():
        if CONTROL_COLON_RE.match(line):
            problems.append(f"{label}: colon-headed control block: {line!r}")
    match = SINGLE_LETTER_DECL_RE.search(text)
    if match:
        problems.append(f"{label}: single-letter declaration `{match.group(1)}`")
    return problems


def check_palette() -> list[str]:
    problems = []
    targets = [
        SITE / "learn.html",
        SITE / "learn.css",
        SITE / "style.css",
        SITE / "index.html",
        SITE / "about.html",
    ]
    for path in targets:
        if not path.exists():
            problems.append(f"palette: missing {path.relative_to(ROOT)}")
            continue
        text = path.read_text(encoding="utf-8")
        for match in HEX_RE.finditer(text):
            value = match.group(0).lower()
            if value not in ALLOWED_HEX:
                problems.append(
                    f"palette: {path.relative_to(ROOT)} contains unauthorized {value}"
                )
    return problems


def check_navigation() -> list[str]:
    problems = []
    for name in ["index.html", "about.html", "learn.html"]:
        if not (SITE / name).exists():
            problems.append(f"nav: missing web/site/{name}")
    if problems:
        return problems
    index = (SITE / "index.html").read_text(encoding="utf-8")
    about = (SITE / "about.html").read_text(encoding="utf-8")
    learn = (SITE / "learn.html").read_text(encoding="utf-8")

    index_nav = re.search(r'<nav class="topnav"[^>]*>(.*?)</nav>', index, re.S)
    if not index_nav:
        problems.append("nav: index.html has no <nav class=\"topnav\">")
    else:
        nav = index_nav.group(1)
        if "./learn.html" not in nav or ">Learn<" not in nav:
            problems.append("nav: index.html topnav is missing Learn (./learn.html)")
        if "./about.html" not in nav:
            problems.append("nav: index.html topnav is missing About (./about.html)")
        if re.search(r"GitHub", nav, re.IGNORECASE):
            problems.append("nav: index.html topnav still contains a GitHub link")

    about_nav = re.search(r'<nav class="topnav"[^>]*>(.*?)</nav>', about, re.S)
    if not about_nav:
        problems.append("nav: about.html has no <nav class=\"topnav\">")
    else:
        nav = about_nav.group(1)
        if "./learn.html" not in nav or ">Learn<" not in nav:
            problems.append("nav: about.html topnav is missing Learn")
        if './index.html' not in nav and 'href="./"' not in nav:
            problems.append("nav: about.html topnav is missing Playground")

    learn_nav = re.search(r'<nav class="topnav"[^>]*>(.*?)</nav>', learn, re.S)
    if not learn_nav:
        problems.append("nav: learn.html has no <nav class=\"topnav\">")
    else:
        nav = learn_nav.group(1)
        if "./index.html" not in nav or ">Playground<" not in nav:
            problems.append("nav: learn.html topnav is missing Playground")
        if "./about.html" not in nav or ">About<" not in nav:
            problems.append("nav: learn.html topnav is missing About")
    return problems


def check_service_worker() -> list[str]:
    problems = []
    sw = (SITE / "sw.js").read_text(encoding="utf-8")
    cache = re.search(r'CACHE_NAME\s*=\s*"([^"]+)"', sw)
    if not cache:
        problems.append("sw: missing CACHE_NAME")
    elif cache.group(1) in {
        "tc-playground-v1",
        "tc-playground-v10",
        "tc-playground-v11",
        "tc-playground-v12",
        "tc-playground-v13",
        "tc-playground-v14",
        "tc-playground-v15",
        "tc-playground-v16",
        "tc-playground-v17",
        "tc-playground-v18",
        "tc-playground-v19",
        "tc-playground-v20",
        "tc-playground-v21",
    }:
        problems.append(f"sw: CACHE_NAME was not bumped ({cache.group(1)})")
    for asset in [
        "./learn.html",
        "./learn.css?v=4",
        "./learn.css",
        "./learn.js?v=11",
        "./learn.js",
        "./learn-data.json?v=11",
        "./learn-data.json",
    ]:
        if asset not in sw:
            problems.append(f"sw: precache list is missing {asset}")
    learn_html = (SITE / "learn.html").read_text(encoding="utf-8")
    for asset in ["./learn.css?v=4", "./learn.js?v=11"]:
        if asset not in learn_html:
            problems.append(f"sw: learn.html does not load {asset}")
    learn_js = (SITE / "learn.js").read_text(encoding="utf-8")
    if "./learn-data.json?v=11" not in learn_js:
        problems.append("sw: learn.js does not request learn-data.json?v=11")
    return problems


def main() -> int:
    data = load_data()
    chapters, examples, exercises = flatten(data)
    problems: list[str] = []

    if len(data.get("parts", [])) != 4:
        problems.append(f"data: expected 4 parts, found {len(data.get('parts', []))}")
    if len(chapters) != 28:
        problems.append(f"data: expected 28 chapters, found {len(chapters)}")
    if len(exercises) < 25:
        problems.append(f"data: expected at least 25 exercises, found {len(exercises)}")
    banned_terms = [
        "the path from sentence to silicon",
        "convergence_limits",
        "from english to static elf64",
        "honest boundaries",
        "reading compiler diagnostics",
        "compiler",
        "core-7",
        "tc-syntax",
        "tc-semantics",
        "tc-typeck",
        "tc-ir",
        "compiler pipeline",
        "diagnostics",
        "webassembly",
        "epigraph",
    ]
    data_text = DATA.read_text(encoding="utf-8").lower()
    for term in banned_terms:
        if term in data_text:
            problems.append(f"data: forbidden compiler/meta term remains: {term!r}")
    seen_chapters = set()
    seen_examples = set()
    for part, chapter in chapters:
        if chapter["id"] in seen_chapters:
            problems.append(f"data: duplicate chapter id {chapter['id']}")
        seen_chapters.add(chapter["id"])
        runnable = sum(1 for block in chapter["blocks"] if block.get("type") == "example")
        if runnable < 1 or runnable > 4:
            problems.append(
                f"data: chapter {chapter['id']} has {runnable} runnable examples; expected 1-4"
            )
    for part, chapter, block in examples:
        if block["id"] in seen_examples:
            problems.append(f"data: duplicate example id {block['id']}")
        seen_examples.add(block["id"])

    jobs = []
    for part, chapter, block in examples:
        jobs.append(
            {
                "id": f"chapter:{chapter['id']}:{block['id']}",
                "code": block["code"],
                "expectedOutput": block.get("expectedOutput"),
                "expectedError": block.get("expectedError"),
            }
        )
    for part, chapter, item in exercises:
        jobs.append(
            {
                "id": f"exercise:{chapter['id']}:{item['id']}",
                "code": item["solution"],
                "expectedOutput": item["expectedOutput"],
                "expectedError": None,
            }
        )

    results = evaluate(jobs)
    for job in jobs:
        payload = results.get(job["id"])
        if payload is None:
            problems.append(f"{job['id']}: no evaluator result")
            continue
        problems.extend(
            check_payload(
                job["id"],
                payload,
                job["expectedOutput"],
                job["expectedError"],
            )
        )
        if job["id"].startswith("chapter:"):
            problems.extend(check_prose(job["id"], job["code"]))
    for part, chapter, item in exercises:
        problems.extend(check_prose(f"exercise:{item['id']}:starter", item["starter"]))
        problems.extend(check_prose(f"exercise:{item['id']}:solution", item["solution"]))
        for pattern in item.get("requiredPatterns", []):
            if pattern not in item["solution"]:
                problems.append(
                    f"exercise:{item['id']}: solution lacks required pattern {pattern!r}"
                )

    problems.extend(check_palette())
    problems.extend(check_navigation())
    problems.extend(check_service_worker())

    readme = (ROOT / "README.md").read_text(encoding="utf-8")
    if f"{len(examples)} live examples" not in readme:
        problems.append(
            f"docs: README does not state the verified count of {len(examples)} live examples"
        )
    if f"{len(exercises)} exercises" not in readme:
        problems.append(
            f"docs: README does not state the verified count of {len(exercises)} exercises"
        )

    for problem in problems:
        print(problem)
    if problems:
        print(f"\nlearn verification: FAIL ({len(problems)} problems)")
        return 1

    example_count = len(examples)
    exercise_count = len(exercises)
    print(
        "learn verification: PASS "
        f"({len(chapters)} chapters, {example_count} examples, "
        f"{exercise_count} exercises, 7-color palette, navigation, service worker)"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
