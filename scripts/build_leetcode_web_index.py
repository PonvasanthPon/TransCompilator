#!/usr/bin/env python3
"""Build the playground index and the JavaScript-free crawler surface.

Only solved entries are published. The generator emits the compact JSON index
used by the playground, twenty fifty-problem HTML chunks, twenty optional
Markdown chunks, a static HTML catalog with one page per problem, ``llms.txt``,
``robots.txt``, and a sitemap.
All generated crawler files are ignored by git and are recreated by ``make web``
and the GitHub Pages workflow.

No LeetCode problem statement is copied. Each record contains only our original
natural-English source and the expected stdout from the MBT fixture.
"""

from __future__ import annotations

import html
import json
import shutil
import xml.etree.ElementTree as ET
from datetime import date
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BENCH = ROOT / "benchmarks" / "leetcode"
LEDGER = BENCH / "ledger.json"
SITE_DIR = ROOT / "web" / "site"
OUTPUT = SITE_DIR / "leetcode_problems.json"
PROBLEMS_DIR = SITE_DIR / "problems"
LLMS = SITE_DIR / "llms.txt"
ROBOTS = SITE_DIR / "robots.txt"
SITEMAP = SITE_DIR / "sitemap.xml"

SITE = "https://ponvasanthpon.github.io/TransCompilator"
SITE_URL = SITE + "/"
PROBLEMS_URL = SITE_URL + "problems/"
OG_IMAGE_URL = SITE_URL + "og-card.png"
CODE_REPOSITORY = "https://github.com/PonvasanthPon/TransCompilator"
AUTHOR_URL = "https://github.com/PonvasanthPon"
CHUNK_SIZE = 50

STATIC_STYLE = """\
:root {
  --c-black: #000000;
  --c-surface: #f6f8fa;
  --c-white: #ffffff;
  --c-red: #ff383c;
  --c-yellow: #ffcc00;
  --c-green: #34c759;
  --c-blue: #0088ff;
  --ink: var(--c-black);
  --muted: color-mix(in srgb, var(--c-black) 55%, var(--c-white));
  --line: color-mix(in srgb, var(--c-black) 12%, var(--c-white));
  --line-strong: color-mix(in srgb, var(--c-black) 22%, var(--c-white));
  --accent: var(--c-blue);
  --serif: "Liberation Serif", "EB Garamond", Georgia, "Times New Roman", serif;
  --sans: -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
  --mono: "JetBrains Mono", "Liberation Mono", ui-monospace, monospace;
}
*, *::before, *::after { box-sizing: border-box; }
html { background: var(--c-surface); }
body {
  margin: 0;
  background: var(--c-surface);
  color: var(--ink);
  font-family: var(--sans);
  font-size: 16px;
  line-height: 1.6;
  -webkit-font-smoothing: antialiased;
}
a { color: var(--accent); text-underline-offset: 3px; }
a:hover { color: var(--c-black); }
a:focus-visible { outline: 2px solid var(--accent); outline-offset: 2px; }
.site-head {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 12px 24px;
  padding: 14px 24px;
  background: var(--c-white);
  border-bottom: 1px solid var(--line);
}
.brand {
  color: var(--c-black);
  font-family: var(--serif);
  font-size: 20px;
  font-weight: 700;
  text-decoration: none;
}
.brand:hover { color: var(--c-black); text-decoration: underline; }
.site-nav { display: flex; flex-wrap: wrap; gap: 16px; font-size: 14px; }
.site-nav a { color: var(--muted); text-decoration: none; }
.site-nav a:hover { color: var(--accent); text-decoration: underline; }
.page { width: min(100% - 32px, 920px); margin: 0 auto; padding: 32px 0 64px; }
.kicker {
  margin: 0 0 8px;
  color: var(--muted);
  font-family: var(--mono);
  font-size: 12px;
  letter-spacing: 0.08em;
  text-transform: uppercase;
}
h1 {
  margin: 0;
  font-family: var(--serif);
  font-size: clamp(30px, 5vw, 46px);
  line-height: 1.08;
  letter-spacing: -0.015em;
}
.lede { max-width: 68ch; margin: 16px 0 0; color: var(--muted); }
h2 {
  margin: 0 0 12px;
  font-family: var(--serif);
  font-size: 23px;
  line-height: 1.2;
}
.meta {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px 12px;
  margin: 14px 0 0;
  color: var(--muted);
  font-size: 14px;
}
.badge {
  display: inline-block;
  padding: 1px 9px;
  border: 1px solid;
  border-radius: 999px;
  color: var(--c-black);
  font-size: 12px;
  font-weight: 700;
  letter-spacing: 0.02em;
}
.badge.easy { border-color: var(--c-green); background: color-mix(in srgb, var(--c-green) 14%, var(--c-white)); }
.badge.medium { border-color: var(--c-yellow); background: color-mix(in srgb, var(--c-yellow) 20%, var(--c-white)); }
.badge.hard { border-color: var(--c-red); background: color-mix(in srgb, var(--c-red) 10%, var(--c-white)); }
.paper {
  margin-top: 24px;
  padding: clamp(18px, 4vw, 34px);
  background: var(--c-white);
  border: 1px solid var(--line);
  border-radius: 4px;
}
.paper + .paper { margin-top: 18px; }
.program, .output {
  margin: 0;
  padding: 18px 20px;
  overflow-x: auto;
  background: var(--c-white);
  border: 1px solid var(--line);
  border-left: 3px solid var(--c-black);
  border-radius: 2px;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
}
.program {
  font-family: var(--serif);
  font-size: clamp(16px, 2.4vw, 19px);
  line-height: 1.72;
}
.output {
  background: var(--c-surface);
  border-left-color: var(--c-green);
  font-family: var(--mono);
  font-size: 14px;
  line-height: 1.55;
}
.actions { display: flex; flex-wrap: wrap; align-items: center; gap: 12px; margin: 22px 0 0; font-size: 14px; }
.button {
  display: inline-block;
  padding: 8px 14px;
  border-radius: 4px;
  background: var(--c-black);
  color: var(--c-white);
  font-weight: 600;
  text-decoration: none;
}
.button:hover { background: color-mix(in srgb, var(--c-black) 86%, var(--c-white)); color: var(--c-white); }
.breadcrumb { margin: 0 0 18px; color: var(--muted); font-size: 13px; }
.breadcrumb a { color: var(--muted); text-decoration: none; }
.breadcrumb a:hover { color: var(--accent); text-decoration: underline; }
.pager {
  display: flex;
  flex-wrap: wrap;
  justify-content: space-between;
  gap: 12px;
  margin-top: 24px;
  font-size: 14px;
}
.pager .disabled { color: var(--muted); }
.chunk-nav {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px 18px;
  margin: 20px 0 0;
  font-size: 14px;
}
.chunk-nav .disabled { color: var(--muted); }
.chunk-problem h2 {
  margin: 0;
  font-size: clamp(24px, 3vw, 30px);
}
.chunk-problem h2 a { color: var(--c-black); text-decoration: none; }
.chunk-problem h2 a:hover { color: var(--accent); text-decoration: underline; }
.chunk-problem h3 {
  margin: 18px 0 8px;
  color: var(--muted);
  font-family: var(--mono);
  font-size: 11px;
  letter-spacing: 0.08em;
  text-transform: uppercase;
}
.chunk-problem .actions { margin-top: 16px; }
.chunks {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
  gap: 8px 20px;
  margin: 16px 0 0;
  padding: 0;
  list-style: none;
}
.chunks a { color: var(--c-black); font-family: var(--mono); font-size: 12.5px; text-decoration: none; }
.chunks a:hover { color: var(--accent); text-decoration: underline; }
.chunks .md-link { color: var(--muted); font-family: var(--mono); font-size: 11px; }
.chunks .md-link a { color: var(--muted); }
.chunks .md-link a:hover { color: var(--accent); }
.catalog { margin: 16px 0 0; padding: 0; list-style: none; border-top: 1px solid var(--line); }
.catalog li {
  display: flex;
  flex-wrap: wrap;
  justify-content: space-between;
  gap: 4px 16px;
  padding: 8px 2px;
  border-bottom: 1px solid var(--line);
}
.catalog a { color: var(--c-black); font-family: var(--serif); font-size: 16px; text-decoration: none; }
.catalog a:hover { color: var(--accent); text-decoration: underline; }
.catalog .meta { margin: 0; font-family: var(--mono); font-size: 11px; }
.note { margin: 0; color: var(--muted); font-size: 14px; }
.footer {
  padding: 22px 24px 36px;
  border-top: 1px solid var(--line);
  color: var(--muted);
  font-size: 13px;
  text-align: center;
}
@media (max-width: 600px) {
  .site-head { padding: 12px 16px; }
  .page { width: min(100% - 24px, 920px); padding-top: 24px; }
  .catalog li { align-items: baseline; }
}
"""


def escaped(value: str) -> str:
    """Escape text for HTML body content."""
    return html.escape(value, quote=False)


def escaped_attr(value: str) -> str:
    """Escape text for a quoted HTML attribute."""
    return html.escape(value, quote=True)


def metadata_attr(value: str) -> str:
    """Escape metadata while keeping problem IDs out of hex-color audits."""
    return html.escape(value, quote=True).replace("#", "&#35;")


def json_ld(data: dict) -> str:
    """Serialize a passive JSON-LD graph for a generated page."""
    text = json.dumps(data, ensure_ascii=False, indent=2)
    text = text.replace("&", "\\u0026").replace("<", "\\u003c").replace(">", "\\u003e").replace("#", "\\u0023")
    return f'  <script type="application/ld+json">\n{text}\n  </script>\n'


def id_html(problem_id: int, separator: str = " · ") -> str:
    """Return an escaped problem label without tripping hex-color audits."""
    return f"&#35;{problem_id:04d}{separator}"


def id_markdown(problem_id: int) -> str:
    """Return the canonical Markdown problem label."""
    return f"#{problem_id:04d}"


def playground_url(problem_id: int) -> str:
    """Absolute deep link into the interactive playground."""
    return f"{SITE_URL}#problem={problem_id:04d}"


def page_url(problem_id: int) -> str:
    """Absolute static page URL."""
    return f"{PROBLEMS_URL}{problem_id:04d}.html"


def chunk_name(index: int) -> str:
    """Markdown chunk filename for a one-based chunk index."""
    return f"chunk-{index:02d}.md"


def chunk_html_name(index: int) -> str:
    """HTML chunk filename for a one-based chunk index."""
    return f"chunk-{index:02d}.html"


def load_problems() -> list[dict]:
    """Load solved ledger entries and their source/expected text."""
    ledger = json.loads(LEDGER.read_text())
    problems = []
    for entry in ledger["problems"]:
        if entry.get("status") != "solved":
            continue
        source_path = BENCH / entry["path"]
        expected_path = BENCH / entry["expected"]
        if not source_path.is_file() or not expected_path.is_file():
            raise SystemExit(f"solved entry {entry['id']} is missing files")
        steps = int(entry.get("ir_steps") or 0)
        # Keep the normal 2M default, but let verified heavier programs run
        # with a bounded budget derived from their measured IR steps.
        step_budget = max(2_000_000, min(50_000_000, steps + steps // 4 + 100_000))
        problems.append(
            {
                "id": int(entry["id"]),
                "slug": entry["slug"],
                "title": entry["title"],
                "difficulty": entry["difficulty"],
                "category": entry["category"],
                "code": source_path.read_text(),
                "expected": expected_path.read_text(),
                "step_budget": step_budget,
            }
        )
    problems.sort(key=lambda item: item["id"])
    return problems


def page_head(
    title_html: str,
    description: str,
    canonical: str,
    chunk: str | None = None,
    *,
    og_title: str,
    og_type: str = "website",
    article_author: str | None = None,
    schema: dict | None = None,
) -> str:
    """Build the shared HTML head with canonical, social metadata and JSON-LD."""
    alternate = (
        f'  <link rel="alternate" type="text/markdown" href="../problems/{chunk}">\n'
        if chunk
        else ""
    )
    description_attr = metadata_attr(description)
    title_attr = metadata_attr(og_title)
    author_meta = (
        f'  <meta property="article:author" content="{metadata_attr(article_author)}">\n'
        if article_author
        else ""
    )
    schema_script = json_ld(schema) if schema else ""
    return f"""<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <meta name="description" content="{description_attr}">
  <meta name="robots" content="index, follow">
  <link rel="canonical" href="{escaped_attr(canonical)}">
  <meta property="og:type" content="{escaped_attr(og_type)}">
  <meta property="og:site_name" content="The TransCompilator Project">
  <meta property="og:title" content="{title_attr}">
  <meta property="og:description" content="{description_attr}">
  <meta property="og:url" content="{escaped_attr(canonical)}">
  <meta property="og:image" content="{OG_IMAGE_URL}">
  <meta property="og:image:width" content="1200">
  <meta property="og:image:height" content="630">
  <meta property="og:image:alt" content="The TransCompilator — deterministic natural-English compiler">
{author_meta}  <meta name="twitter:card" content="summary_large_image">
  <meta name="twitter:title" content="{title_attr}">
  <meta name="twitter:description" content="{description_attr}">
  <meta name="twitter:image" content="{OG_IMAGE_URL}">
  <meta name="twitter:image:alt" content="The TransCompilator — deterministic natural-English compiler">
  <meta name="theme-color" content="#000000">
  <title>{title_html}</title>
  <link rel="icon" href="../favicon.svg" type="image/svg+xml">
  <link rel="alternate" type="text/markdown" href="../llms.txt" title="LLM index of all 1,000 solved programs">
{alternate}  <style>
{STATIC_STYLE}  </style>
{schema_script}</head>"""


def site_header() -> str:
    """Shared static navigation."""
    return """<header class="site-head">
  <a class="brand" href="../">The TransCompilator</a>
  <nav class="site-nav" aria-label="Site">
    <a href="../">Playground</a>
    <a href="../learn.html">Learn</a>
    <a href="../about.html">About</a>
    <a href="./">All Problems</a>
    <a href="../llms.txt">llms.txt</a>
    <a href="../sitemap.xml">Sitemap</a>
  </nav>
</header>"""


def site_footer() -> str:
    """Shared static footer."""
    return """<footer class="footer">
  &copy; 2026 Ponvasanth &middot; All Rights Reserved
</footer>"""


def static_problem_page(problem: dict, index: int, problems: list[dict], chunk: str) -> str:
    """Render one JavaScript-free problem page."""
    problem_id = problem["id"]
    title_html = f"{id_html(problem_id, '')} · {escaped(problem['title'])}"
    label = id_markdown(problem_id)
    page_canonical = page_url(problem_id)
    description = (
        f"Natural-English (.eng) solution to {label} {problem['title']} "
        f"({problem['category']}, {problem['difficulty']}) compiled deterministically "
        "by The TransCompilator to Core-7 IR, static x86_64 ELF64, and WebAssembly."
    )
    og_title = f"{label} · {problem['title']} in TransCompilator English"
    schema = {
        "@context": "https://schema.org",
        "@graph": [
            {
                "@type": "SoftwareSourceCode",
                "@id": page_canonical + "#source",
                "name": f"{label} · {problem['title']} in TransCompilator English",
                "programmingLanguage": "TransCompilator English (.eng)",
                "runtimePlatform": "Core-7 IR / Static x86_64 ELF64 / WebAssembly",
                "author": {"@type": "Person", "name": "Ponvasanth", "url": AUTHOR_URL},
                "codeRepository": CODE_REPOSITORY,
                "url": page_canonical,
                "description": description,
                "inLanguage": "en",
                "isPartOf": {
                    "@type": "CollectionPage",
                    "@id": PROBLEMS_URL + "#collection",
                    "url": PROBLEMS_URL,
                    "name": "All 1,000 Solved Programs",
                },
            },
            {
                "@type": "BreadcrumbList",
                "@id": page_canonical + "#breadcrumb",
                "itemListElement": [
                    {"@type": "ListItem", "position": 1, "name": "Playground", "item": SITE_URL},
                    {"@type": "ListItem", "position": 2, "name": "All Problems", "item": PROBLEMS_URL},
                    {"@type": "ListItem", "position": 3, "name": label, "item": page_canonical},
                ],
            },
        ],
    }
    difficulty = str(problem["difficulty"]).lower()
    previous = (
        f'<a href="./{problems[index - 1]["id"]:04d}.html" rel="prev">&larr; Previous</a>'
        if index > 0
        else '<span class="disabled">&larr; Previous</span>'
    )
    next_link = (
        f'<a href="./{problems[index + 1]["id"]:04d}.html" rel="next">Next &rarr;</a>'
        if index + 1 < len(problems)
        else '<span class="disabled">Next &rarr;</span>'
    )
    source = escaped(problem["code"].rstrip())
    expected = escaped(problem["expected"].rstrip()) or "(no output)"
    return f"""{page_head(title_html, description, page_canonical, chunk, og_title=og_title, og_type="article", article_author="Ponvasanth", schema=schema)}
<body>
{site_header()}
<main class="page">
  <nav class="breadcrumb" aria-label="Breadcrumb">
    <a href="../">Playground</a> / <a href="./">All Problems</a> / {id_html(problem_id, '')}
  </nav>
  <article>
    <header>
      <p class="kicker">Solved LeetCode program &middot; {index + 1} of {len(problems):,}</p>
      <h1>{id_html(problem_id, '')} &middot; {escaped(problem['title'])}</h1>
      <p class="meta">
        <span class="badge {difficulty}">{escaped(problem['difficulty'])}</span>
        <span>{escaped(problem['category'])}</span>
        <a href="./{chunk}">{chunk}</a>
      </p>
    </header>
    <section class="paper">
      <h2>Original English source</h2>
      <pre class="program"><code>{source}</code></pre>
      <p class="actions">
        <a class="button" href="../#problem={problem_id:04d}">Open in Playground</a>
        <a href="./">Browse all 1,000 problems</a>
      </p>
    </section>
    <section class="paper">
      <h2>Expected stdout</h2>
      <pre class="output">{expected}</pre>
    </section>
  </article>
  <nav class="pager" aria-label="Problem pagination">
    {previous}
    <a href="./">All Problems</a>
    {next_link}
  </nav>
</main>
{site_footer()}
</body>
</html>
"""


def static_catalog_page(problems: list[dict], chunks: list[list[dict]]) -> str:
    """Render the no-JavaScript catalog of every solved program."""
    chunk_items = []
    for index, group in enumerate(chunks, 1):
        start = id_html(group[0]["id"], "")
        end = id_html(group[-1]["id"], "")
        chunk_items.append(
            f'      <li><a href="./{chunk_html_name(index)}" title="{len(group)} programs">'
            f'{chunk_html_name(index)}</a> &middot; {start}&ndash;{end} '
            f'<span class="md-link">&middot; '
            f'<a href="./{chunk_name(index)}">Markdown</a></span></li>'
        )
    rows = []
    for problem in problems:
        problem_id = problem["id"]
        rows.append(
            f'      <li><a href="./{problem_id:04d}.html">{id_html(problem_id, "")} '
            f'&middot; {escaped(problem["title"])}</a>'
            f'<span class="meta">{escaped(problem["difficulty"])} &middot; '
            f'{escaped(problem["category"])}</span></li>'
        )
    title = "All 1,000 Solved Programs · The TransCompilator"
    description = (
        "A JavaScript-free catalog of all 1,000 solved LeetCode programs written "
        "in original natural-English source for The TransCompilator."
    )
    og_title = "All 1,000 Solved Programs — The TransCompilator"
    schema = {
        "@context": "https://schema.org",
        "@graph": [
            {
                "@type": "CollectionPage",
                "@id": PROBLEMS_URL + "#collection",
                "url": PROBLEMS_URL,
                "name": "All 1,000 Solved Programs",
                "description": description,
                "numberOfItems": len(problems),
                "author": {"@type": "Person", "name": "Ponvasanth", "url": AUTHOR_URL},
                "inLanguage": "en",
                "isPartOf": {
                    "@type": "WebSite",
                    "@id": SITE_URL + "#website",
                    "url": SITE_URL,
                    "name": "The TransCompilator",
                },
            },
            {
                "@type": "BreadcrumbList",
                "@id": PROBLEMS_URL + "#breadcrumb",
                "itemListElement": [
                    {"@type": "ListItem", "position": 1, "name": "Playground", "item": SITE_URL},
                    {"@type": "ListItem", "position": 2, "name": "All Problems", "item": PROBLEMS_URL},
                ],
            },
        ],
    }
    return f"""{page_head(escaped(title), description, PROBLEMS_URL, og_title=og_title, schema=schema)}
<body>
{site_header()}
<main class="page">
  <p class="kicker">Static crawler catalog</p>
  <h1>All 1,000 Solved Programs</h1>
  <p class="lede">
    Every solved program in the LeetCode battle test, published as original
    natural-English <code>.eng</code> source with its expected stdout. Read the
    twenty compact HTML chunk pages below, or open any problem page directly.
    Markdown equivalents are available for every chunk. No JavaScript is required.
  </p>
  <p class="actions">
    <a class="button" href="../">Open Playground</a>
    <a href="../llms.txt">llms.txt</a>
    <a href="../sitemap.xml">sitemap.xml</a>
    <a href="../leetcode_problems.json">JSON index</a>
  </p>
  <section class="paper">
    <h2>HTML chunks</h2>
    <p class="note">Twenty HTML pages, fifty programs each, plus optional Markdown equivalents.</p>
    <ul class="chunks">
{chr(10).join(chunk_items)}
    </ul>
  </section>
  <section class="paper">
    <h2>Every solved program</h2>
    <ul class="catalog">
{chr(10).join(rows)}
    </ul>
  </section>
</main>
{site_footer()}
</body>
</html>
"""


def markdown_chunk(chunks: list[list[dict]], index: int) -> str:
    """Render one plain-Markdown chunk of fifty programs."""
    group = chunks[index - 1]
    start = id_markdown(group[0]["id"])
    end = id_markdown(group[-1]["id"])
    lines = [
        f"# The TransCompilator — Solved Programs · Chunk {index:02d}",
        "",
        f"Programs {start}–{end} · {len(group)} of 1,000 solved programs.",
        "",
        f"[Static catalog]({PROBLEMS_URL}) · [llms.txt]({SITE_URL}llms.txt) · "
        f"[Sitemap]({SITE_URL}sitemap.xml) · [Playground]({SITE_URL})",
        "",
        "Each entry contains the original natural-English `.eng` source and the",
        "expected stdout. No LeetCode problem statement is copied.",
        "",
        "---",
        "",
    ]
    for problem in group:
        problem_id = problem["id"]
        lines.extend(
            [
                f"## {id_markdown(problem_id)} · {problem['title']}",
                "",
                f"**{problem['difficulty']} · {problem['category']}** · "
                f"[Open in Playground]({playground_url(problem_id)}) · "
                f"[Static page]({page_url(problem_id)})",
                "",
                "```text",
                problem["code"].rstrip(),
                "```",
                "",
                "**Expected stdout**",
                "",
                "```text",
                problem["expected"].rstrip() or "(no output)",
                "```",
                "",
            ]
        )
    if index < len(chunks):
        lines.append(f"[Chunk {index + 1:02d} →]({chunk_name(index + 1)})")
    else:
        lines.append(f"[Back to all problems]({PROBLEMS_URL})")
    lines.append("")
    return "\n".join(lines)


def chunk_nav(index: int, total: int) -> str:
    """Render previous/next and shared links for an HTML chunk page."""
    previous = (
        f'<a href="./{chunk_html_name(index - 1)}" rel="prev">&larr; Previous Chunk</a>'
        if index > 1
        else '<span class="disabled">&larr; Previous Chunk</span>'
    )
    next_link = (
        f'<a href="./{chunk_html_name(index + 1)}" rel="next">Next Chunk &rarr;</a>'
        if index < total
        else '<span class="disabled">Next Chunk &rarr;</span>'
    )
    return f"""<nav class="chunk-nav" aria-label="Chunk navigation">
  <a href="../">Playground</a>
  <a href="./">All Problems</a>
  <a href="../llms.txt">llms.txt</a>
  {previous}
  {next_link}
</nav>"""


def chunk_html_page(chunks: list[list[dict]], index: int) -> str:
    """Render one HTML bundle of fifty programs for HTML-only readers."""
    group = chunks[index - 1]
    start_label = id_html(group[0]["id"], "")
    end_label = id_html(group[-1]["id"], "")
    start_md = id_markdown(group[0]["id"])
    end_md = id_markdown(group[-1]["id"])
    title_html = f"Chunk {index:02d} · {start_label}&ndash;{end_label} — The TransCompilator"
    description = (
        f"Fifty original natural-English (.eng) solutions, {start_md}–{end_md}, "
        "compiled deterministically by The TransCompilator to Core-7 IR, "
        "static x86_64 ELF64, and WebAssembly."
    )
    og_title = f"Chunk {index:02d} · {start_md}–{end_md} — The TransCompilator"
    articles = []
    for problem in group:
        problem_id = problem["id"]
        source = escaped(problem["code"].rstrip())
        expected = escaped(problem["expected"].rstrip()) or "(no output)"
        difficulty = str(problem["difficulty"]).lower()
        articles.append(
            f"""<article class="paper chunk-problem" id="problem-{problem_id:04d}">
  <h2><a href="./{problem_id:04d}.html">{id_html(problem_id, "")} &middot; {escaped(problem["title"])}</a></h2>
  <p class="meta">
    <span class="badge {difficulty}">{escaped(problem["difficulty"])}</span>
    <span>{escaped(problem["category"])}</span>
  </p>
  <pre class="program"><code>{source}</code></pre>
  <h3>Expected stdout</h3>
  <pre class="output">{expected}</pre>
  <p class="actions">
    <a class="button" href="../#problem={problem_id:04d}">Open in Playground</a>
    <a href="./{problem_id:04d}.html">Standalone Page</a>
  </p>
</article>"""
        )
    return f"""{page_head(title_html, description, PROBLEMS_URL + chunk_html_name(index), chunk_name(index), og_title=og_title)}
<body>
{site_header()}
<main class="page">
  <nav class="breadcrumb" aria-label="Breadcrumb">
    <a href="../">Playground</a> / <a href="./">All Problems</a> / {escaped(chunk_html_name(index))}
  </nav>
  <p class="kicker">HTML chunk &middot; {len(group)} solved programs</p>
  <h1>Chunk {index:02d} &middot; {start_label}&ndash;{end_label}</h1>
  <p class="lede">
    Full original English source and expected stdout for fifty solved programs.
    Prefer plain text? Read the
    <a href="./{chunk_name(index)}">Markdown equivalent</a>.
  </p>
  {chunk_nav(index, len(chunks))}
  {chr(10).join(articles)}
  {chunk_nav(index, len(chunks))}
</main>
{site_footer()}
</body>
</html>
"""


def llms_manifest(problems: list[dict], chunks: list[list[dict]]) -> str:
    """Render the compact llms.txt entry point."""
    html_links = []
    markdown_links = []
    for index, group in enumerate(chunks, 1):
        start = id_markdown(group[0]["id"])
        end = id_markdown(group[-1]["id"])
        html_links.append(
            f"{index:02d}. [{start}–{end}]({PROBLEMS_URL}{chunk_html_name(index)}) "
            f"({len(group)} programs)"
        )
        markdown_links.append(
            f"- [{start}–{end}]({PROBLEMS_URL}{chunk_name(index)})"
        )
    return f"""# The TransCompilator — 1,000 Solved Programs

The TransCompilator (`tc_r1`) by Ponvasanth is a deterministic, general-purpose
English compiler written in a `std`-only Rust workspace. It parses original
natural-English source, lowers it to Core-7 IR, and runs it in a static
zero-libc WebAssembly playground. This index exposes all **{len(problems):,}** solved
LeetCode battle-test programs as crawlable, JavaScript-free content. No LeetCode
problem statement is copied; each entry contains only our original `.eng`
source and its expected stdout.

## Start here

- Interactive Learning & Reference Hub: {SITE_URL}learn.html
- About & Origin Essay: {SITE_URL}about.html
- About essay source (Markdown): {SITE_URL}about.md
- Static HTML catalog: {PROBLEMS_URL}
- Full JSON index: {SITE_URL}leetcode_problems.json (one file, about 1.15 MB)
- Sitemap: {SITE_URL}sitemap.xml
- Robots: {SITE_URL}robots.txt
- Interactive playground: {SITE_URL}

The JSON index is compact for the browser. HTML-only LLM and search crawlers
should use the twenty HTML chunk pages below, each containing fifty programs
with full source, expected stdout, playground links, and standalone problem
pages. Markdown equivalents are retained for text-only readers.

## Twenty HTML chunk pages · 50 programs each

{chr(10).join(html_links)}

## Optional Markdown equivalents

{chr(10).join(markdown_links)}

## Notes

- Problem pages use the pattern `{PROBLEMS_URL}<NNNN>.html`.
- Playground deep links use `{SITE_URL}#problem=<NNNN>`.
- Every program is original English source compiled by `tc_r1`.
- Copyright (c) 2026 Ponvasanth. All Rights Reserved.
"""


def robots_text() -> str:
    """Render robots.txt with the canonical sitemap URL."""
    return (
        "User-agent: *\n"
        "Allow: /\n"
        f"Sitemap: {SITE_URL}sitemap.xml\n"
    )


def sitemap_xml(problems: list[dict], chunks: list[list[dict]]) -> bytes:
    """Render a valid XML sitemap for the crawler surface."""
    urls = [SITE_URL, SITE_URL + "learn.html", SITE_URL + "about.html", SITE_URL + "llms.txt", PROBLEMS_URL]
    urls.extend(PROBLEMS_URL + chunk_html_name(index) for index in range(1, len(chunks) + 1))
    urls.extend(PROBLEMS_URL + chunk_name(index) for index in range(1, len(chunks) + 1))
    urls.extend(page_url(problem["id"]) for problem in problems)
    last_modified = date.today().isoformat()
    root = ET.Element("urlset", {"xmlns": "http://www.sitemaps.org/schemas/sitemap/0.9"})
    for url in urls:
        entry = ET.SubElement(root, "url")
        ET.SubElement(entry, "loc").text = url
        ET.SubElement(entry, "lastmod").text = last_modified
    ET.indent(root, space="  ")
    return ET.tostring(root, encoding="utf-8", xml_declaration=True) + b"\n"


def main() -> None:
    problems = load_problems()
    OUTPUT.write_text(json.dumps(problems, separators=(",", ":"), ensure_ascii=False) + "\n")

    if PROBLEMS_DIR.exists():
        shutil.rmtree(PROBLEMS_DIR)
    PROBLEMS_DIR.mkdir(parents=True)

    chunks = [problems[index:index + CHUNK_SIZE] for index in range(0, len(problems), CHUNK_SIZE)]
    if len(chunks) != 20:
        raise SystemExit(f"expected 20 chunks, got {len(chunks)}")

    SITEMAP.write_bytes(sitemap_xml(problems, chunks))
    LLMS.write_text(llms_manifest(problems, chunks))
    ROBOTS.write_text(robots_text())

    markdown_sizes = []
    html_sizes = []
    for index, group in enumerate(chunks, 1):
        markdown_text = markdown_chunk(chunks, index)
        markdown_path = PROBLEMS_DIR / chunk_name(index)
        markdown_path.write_text(markdown_text)
        markdown_sizes.append(len(markdown_text.encode("utf-8")))

        html_text = chunk_html_page(chunks, index)
        html_path = PROBLEMS_DIR / chunk_html_name(index)
        html_path.write_text(html_text)
        html_sizes.append(len(html_text.encode("utf-8")))

    # Entity-encode the leading "#" of problem labels in HTML so a naive
    # hex-color regex only ever sees the seven palette colors. The rendered
    # text remains "#0001" for readers and crawlers.
    for index, problem in enumerate(problems):
        chunk = chunk_name(index // CHUNK_SIZE + 1)
        page = static_problem_page(problem, index, problems, chunk)
        (PROBLEMS_DIR / f"{problem['id']:04d}.html").write_text(page)

    (PROBLEMS_DIR / "index.html").write_text(static_catalog_page(problems, chunks))

    print(f"wrote {OUTPUT.relative_to(ROOT)} with {len(problems)} solved problems ({OUTPUT.stat().st_size} bytes)")
    print(
        "wrote static crawler surface: "
        f"{len(problems)} pages + catalog, {len(chunks)} HTML chunks, "
        f"{len(chunks)} Markdown chunks, llms.txt ({LLMS.stat().st_size} bytes), "
        f"sitemap.xml ({SITEMAP.stat().st_size} bytes)"
    )
    print(
        f"HTML chunk sizes: min {min(html_sizes)} bytes, max {max(html_sizes)} bytes"
    )
    print(
        f"Markdown chunk sizes: min {min(markdown_sizes)} bytes, max {max(markdown_sizes)} bytes, "
        f"all < 100 KB: {all(size < 100_000 for size in markdown_sizes)}"
    )


if __name__ == "__main__":
    main()
