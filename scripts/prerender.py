#!/usr/bin/env python3
"""Prerender the Dioxus SPA into per-locale static HTML trees.

The app is a client-only wasm build. Every URL otherwise returns the same
empty shell, so non-JS crawlers and social scrapers see no page content or
metadata. This script loads each route in headless Chrome, lets the app
render, captures the DOM, rewrites the local origin to the production host,
and writes `out/en/**` and `out/sv/**` for Caddy to serve.

Usage:
    python3 scripts/prerender.py \
        --root target/dx/portfolio/release/web/public \
        --out /out/public \
        --chrome chromium
"""

from __future__ import annotations

import argparse
import http.server
import os
import re
import shutil
import socketserver
import subprocess
import tempfile
import threading
import xml.etree.ElementTree as ET
from datetime import datetime, timezone
from pathlib import Path
from urllib.parse import urlsplit

LANGS = {"en": "https://max.trewhitt.au", "sv": "https://max.trewhitt.se"}
SITEMAP_NS = {"sm": "http://www.sitemaps.org/schemas/sitemap/0.9"}


def sitemap_paths(path: Path) -> list[str]:
    tree = ET.parse(path)
    paths = []
    for loc in tree.getroot().findall(".//sm:loc", SITEMAP_NS):
        if loc.text:
            path_part = urlsplit(loc.text.strip()).path
            paths.append(path_part or "/")
    if not paths:
        raise RuntimeError(f"no URLs found in {path}")
    return paths


def serve(root: Path, port: int) -> socketserver.ThreadingTCPServer:
    class Handler(http.server.SimpleHTTPRequestHandler):
        def __init__(self, *args, **kwargs):
            super().__init__(*args, directory=str(root), **kwargs)

        def do_GET(self):
            translated = self.translate_path(self.path)
            if not os.path.exists(translated) or os.path.isdir(translated):
                self.path = "/index.html"
            return super().do_GET()

        def log_message(self, *_args):
            pass

    class Server(socketserver.ThreadingTCPServer):
        allow_reuse_address = True
        daemon_threads = True

    server = Server(("127.0.0.1", port), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server


def render(chrome: str, url: str, budget_ms: int) -> str:
    with tempfile.TemporaryDirectory(prefix="prerender-chrome-") as profile:
        command = [
            chrome,
            "--headless=new",
            "--no-sandbox",
            "--disable-gpu",
            "--disable-dev-shm-usage",
            "--no-first-run",
            "--disable-extensions",
            f"--user-data-dir={profile}",
            f"--virtual-time-budget={budget_ms}",
            "--dump-dom",
            url,
        ]
        result = subprocess.run(
            command,
            capture_output=True,
            text=True,
            encoding="utf-8",
            timeout=120,
        )
    if result.returncode != 0:
        tail = result.stderr.strip().splitlines()[-6:]
        raise RuntimeError(f"chrome failed for {url}: {' | '.join(tail)}")
    html = result.stdout
    if '<div id="main"' not in html or "<h1" not in html or "data-seo" not in html:
        raise RuntimeError(f"app did not render for {url}")
    return html


def rewrite(html: str, lang: str, local_origin: str) -> str:
    current_origin = LANGS[lang]
    lang_pattern = re.compile(
        re.escape(local_origin) + r'(?P<path>[^"\' <]*?)\?lang=(?P<lang>en|se)'
    )

    def replace_lang(match: re.Match[str]) -> str:
        requested = "sv" if match.group("lang") == "se" else "en"
        target = LANGS[requested]
        path = match.group("path")
        if path == "/":
            path = ""
        return f"{target}{path}"

    html = lang_pattern.sub(replace_lang, html)
    html = html.replace(local_origin, current_origin)
    # The prerendered app markup replaces the no-JS fallback. Keeping both
    # would put a second <h1> in the static document.
    html = re.sub(r"<noscript>.*?</noscript>", "", html, flags=re.S)
    return html


def target_file(tree: Path, path: str) -> Path:
    if path == "/":
        return tree / "index.html"
    return tree / path.lstrip("/") / "index.html"


def refresh_lastmod(path: Path) -> None:
    today = datetime.now(timezone.utc).date().isoformat()
    text = path.read_text(encoding="utf-8")
    text = re.sub(r"<lastmod>[^<]*</lastmod>", f"<lastmod>{today}</lastmod>", text)
    path.write_text(text, encoding="utf-8")


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--root", required=True, type=Path)
    parser.add_argument("--out", required=True, type=Path)
    parser.add_argument("--chrome", default="google-chrome-stable")
    parser.add_argument("--port", default=7999, type=int)
    parser.add_argument("--budget", default=10000, type=int, help="Chrome virtual time budget in ms")
    args = parser.parse_args()

    root = args.root.resolve()
    out = args.out.resolve()
    if not (root / "index.html").exists():
        raise SystemExit(f"{root} does not look like a dx web build")

    local_origin = f"http://127.0.0.1:{args.port}"
    server = serve(root, args.port)
    try:
        for lang in LANGS:
            paths = sitemap_paths(root / f"sitemap-{lang}.xml")
            tree = out / lang
            if tree.exists():
                shutil.rmtree(tree)
            shutil.copytree(root, tree)
            for obsolete in (
                "_redirects",
                "robots-en.txt",
                "robots-sv.txt",
                "sitemap-en.xml",
                "sitemap-sv.xml",
            ):
                (tree / obsolete).unlink(missing_ok=True)
            shutil.copy(root / f"robots-{lang}.txt", tree / "robots.txt")
            shutil.copy(root / f"sitemap-{lang}.xml", tree / "sitemap.xml")
            refresh_lastmod(tree / "sitemap.xml")

            for path in paths:
                url = f"{local_origin}{path}?lang={lang}"
                html = rewrite(render(args.chrome, url, args.budget), lang, local_origin)
                destination = target_file(tree, path)
                destination.parent.mkdir(parents=True, exist_ok=True)
                destination.write_text(html, encoding="utf-8")
                print(f"[{lang}] {path} -> {destination.relative_to(out)}")

            # The SPA renders NotFound for unknown paths. Reuse it as the
            # static 404 document served by Caddy with a real 404 status.
            html = rewrite(
                render(args.chrome, f"{local_origin}/missing-page?lang={lang}", args.budget),
                lang,
                local_origin,
            )
            (tree / "404.html").write_text(html, encoding="utf-8")
            print(f"[{lang}] /missing-page -> {lang}/404.html")
    finally:
        server.shutdown()
        server.server_close()


if __name__ == "__main__":
    main()
