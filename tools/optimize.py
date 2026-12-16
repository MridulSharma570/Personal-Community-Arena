#!/usr/bin/env python3
"""Python production build optimizer for Personal Community Arena.

Runs on every build (local + Vercel):
  1. Copies the static app into dist/ (index, PWA files, assets, Rust WASM)
  2. Safely minifies the inline CSS (comments/whitespace only — JS untouched)
  3. Validates the build (HTML ids vs JS lookups, WASM magic bytes, files)
  4. Emits dist/build-info.json with sizes + SHA-256 hashes for verification

Rust does the heavy lifting at runtime (WASM); Python makes the
shipped bytes lean and proves the build is correct.
"""
import hashlib
import json
import re
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DIST = ROOT / "dist"
FILES = ["index.html", "manifest.webmanifest", "sw.js"]


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()[:16]


def minify_css(html: str) -> tuple[str, int]:
    """Minify only the <style> block: strip comments + needless whitespace."""
    m = re.search(r"(<style>)(.*?)(</style>)", html, re.S)
    if not m:
        return html, 0
    css = m.group(2)
    before = len(css)
    css = re.sub(r"/\*.*?\*/", "", css, flags=re.S)
    css = re.sub(r"\s+", " ", css)
    css = re.sub(r"\s*([{}:;,>])\s*", r"\1", css)
    css = css.replace(";}", "}")
    return html[: m.start(2)] + css + html[m.end(2):], before - len(css)


def minify_html(html: str) -> tuple[str, int]:
    """Collapse inter-tag whitespace + strip comments OUTSIDE script/style."""
    parts = re.split(r"(<script>.*?</script>|<style>.*?</style>)", html, flags=re.S)
    saved = 0
    for i, part in enumerate(parts):
        if part.startswith("<script") or part.startswith("<style"):
            continue
        new = re.sub(r"<!--.*?-->", "", part, flags=re.S)
        new = re.sub(r">\s+<", "><", new)
        saved += len(part) - len(new)
        parts[i] = new
    return "".join(parts), saved


def main() -> int:
    if DIST.exists():
        shutil.rmtree(DIST)
    DIST.mkdir(parents=True)

    html = (ROOT / "index.html").read_text(encoding="utf-8")
    html, saved = minify_css(html)
    html, hsaved = minify_html(html)
    saved += hsaved

    # Validation: every $('id') in JS must exist in the HTML.
    js = re.search(r"<script>(.*)</script>", html, re.S).group(1)
    html_ids = set(re.findall(r'id="([^"]+)"', html))
    used_ids = set(re.findall(r"\$\('([^']+)'\)", js))
    missing = sorted(i for i in used_ids - html_ids if not i.startswith(("h-", "cm-", "an-")))
    if missing:
        print(f"BUILD FAILED — missing element ids: {missing}", file=sys.stderr)
        return 1

    wasm = ROOT / "assets" / "arena_core.wasm"
    if not wasm.exists() or wasm.read_bytes()[:4] != b"\x00asm":
        print("BUILD FAILED — assets/arena_core.wasm missing/invalid (run cargo build)", file=sys.stderr)
        return 1

    (DIST / "index.html").write_text(html, encoding="utf-8")
    for name in FILES[1:]:
        shutil.copy2(ROOT / name, DIST / name)
    shutil.copytree(ROOT / "assets", DIST / "assets")

    info = {"app": "personal-community-arena", "engine": "rust-wasm + python-build", "files": {}}
    for f in sorted(DIST.rglob("*")):
        if f.is_file():
            data = f.read_bytes()
            info["files"][str(f.relative_to(DIST))] = {"bytes": len(data), "sha256": sha256(data)}
    (DIST / "build-info.json").write_text(json.dumps(info, indent=2))
    total = sum(v["bytes"] for v in info["files"].values())
    print(f"optimize.py: CSS saved {saved} B | dist {total/1024:.0f} KiB | "
          f"wasm {info['files']['assets/arena_core.wasm']['bytes']/1024:.0f} KiB | ids OK")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
