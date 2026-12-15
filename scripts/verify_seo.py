#!/usr/bin/env python3
"""Validate SEO invariants in the prerendered English and Swedish trees.

Run after `scripts/prerender.py`. Exits non-zero on the first tree containing
missing metadata, non-canonical hosts, broken hreflang reciprocity, or broken
internal links.
"""

from __future__ import annotations

import argparse
import sys
from datetime import date
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import urlsplit
import xml.etree.ElementTree as ET

LANGS = {"en": "https://max.trewhitt.au", "sv": "https://max.trewhitt.se"}
HTML_LANG = {"en": "en-AU", "sv": "sv-SE"}
SITEMAP_NS = {"sm": "http://www.sitemaps.org/schemas/sitemap/0.9", "x": "http://www.w3.org/1999/xhtml"}
OLD_HOSTS = ("https://trewhitt.au", "https://trewhitt.se")
ASSET_PREFIXES = (
    "/assets/",
    "/fonts/",
    "/favicon",
    "/og-default.png",
    "/avatar-640.avif",
    "/robots.txt",
    "/sitemap.xml",
)


class PageParser(HTMLParser):
    def __init__(self) -> None:
        super().__init__(convert_charrefs=True)
        self.html_lang: str | None = None
        self.title: str | None = None
        self._in_title = False
        self.metas: list[dict[str, str]] = []
        self.links: list[dict[str, str]] = []
        self.anchors: list[dict[str, str]] = []
        self.scripts: list[tuple[dict[str, str], str]] = []
        self._script_attrs: dict[str, str] | None = None
        self._script_data: list[str] = []
        self.h1_count = 0

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        values = {key: value or "" for key, value in attrs}
        if tag == "html":
            self.html_lang = values.get("lang")
        elif tag == "title":
            self._in_title = True
        elif tag == "meta":
            self.metas.append(values)
        elif tag == "link":
            self.links.append(values)
        elif tag == "a":
            self.anchors.append(values)
        elif tag == "h1":
            self.h1_count += 1
        elif tag == "script":
            self._script_attrs = values
            self._script_data = []

    def handle_endtag(self, tag: str) -> None:
        if tag == "title":
            self._in_title = False
        elif tag == "script" and self._script_attrs is not None:
            self.scripts.append((self._script_attrs, "".join(self._script_data)))
            self._script_attrs = None

    def handle_data(self, data: str) -> None:
        if self._in_title:
            self.title = f"{self.title or ''}{data}"
        if self._script_attrs is not None:
            self._script_data.append(data)


def path_for_url(url: str) -> str:
    path = urlsplit(url).path
    return path or "/"


def file_for_path(tree: Path, path: str) -> Path:
    if path == "/":
        return tree / "index.html"
    return tree / path.lstrip("/") / "index.html"


def url_for_path(origin: str, path: str) -> str:
    if path == "/":
        return origin
    return f"{origin}{path}"


def check_page(tree: Path, lang: str, href: str) -> tuple[dict[str, str], list[str], str]:
    errors: list[str] = []
    path = path_for_url(href)
    target = file_for_path(tree, path)
    if not target.exists():
        return {}, [f"missing prerendered file for {href}: {target}"], path

    raw = target.read_text(encoding="utf-8")
    parser = PageParser()
    parser.feed(raw)

    origin = LANGS[lang]
    other_lang = "sv" if lang == "en" else "en"
    other_origin = LANGS[other_lang]

    if path not in ("/",):
        # Normalize path comparison for the canonical URL.
        pass

    if parser.html_lang != HTML_LANG[lang]:
        errors.append(f"html lang {parser.html_lang!r} != {HTML_LANG[lang]!r}")

    if not parser.title or not parser.title.strip():
        errors.append("missing title")

    metas_by_name = {m.get("name", ""): m.get("content", "") for m in parser.metas if m.get("name")}
    metas_by_property = {
        m.get("property", ""): m.get("content", "") for m in parser.metas if m.get("property")
    }
    descriptions = [m.get("content", "") for m in parser.metas if m.get("name") == "description"]
    if len(descriptions) != 1:
        errors.append(f"expected one meta description, found {len(descriptions)}")
    else:
        description = descriptions[0]
        if not description.strip():
            errors.append("empty meta description")
        if len(description) > 155:
            errors.append(f"meta description is {len(description)} chars")

    if metas_by_name.get("robots", "").find("noindex") != -1:
        errors.append("indexable page has noindex")
    if metas_by_property.get("og:url") != href:
        errors.append(f"og:url {metas_by_property.get('og:url')!r} != {href!r}")
    if not metas_by_property.get("og:image"):
        errors.append("missing og:image")
    elif not metas_by_property["og:image"].startswith(origin):
        errors.append("og:image is not on the canonical origin")
    if not metas_by_property.get("og:title"):
        errors.append("missing og:title")
    if not metas_by_property.get("og:type"):
        errors.append("missing og:type")
    if metas_by_name.get("twitter:card") != "summary_large_image":
        errors.append("unexpected twitter:card")
    if not metas_by_name.get("twitter:title"):
        errors.append("missing twitter:title")
    if not metas_by_name.get("twitter:description"):
        errors.append("missing twitter:description")
    if not metas_by_name.get("twitter:image"):
        errors.append("missing twitter:image")

    canonicals = [link for link in parser.links if link.get("rel") == "canonical"]
    if len(canonicals) != 1:
        errors.append(f"expected one canonical, found {len(canonicals)}")
    elif canonicals[0].get("href") != href:
        errors.append(f"canonical {canonicals[0].get('href')!r} != {href!r}")

    alternates = {
        link.get("hreflang", ""): link.get("href", "")
        for link in parser.links
        if link.get("rel") == "alternate" and link.get("hreflang")
    }
    expected = {
        HTML_LANG[lang]: href,
        HTML_LANG[other_lang]: url_for_path(other_origin, path),
        "x-default": url_for_path(LANGS["sv"], path),
    }
    if alternates != expected:
        errors.append(f"hreflang mismatch: {alternates!r} != {expected!r}")

    if parser.h1_count != 1:
        errors.append(f"expected one h1, found {parser.h1_count}")

    if "127.0.0.1" in raw or "?lang=" in raw:
        errors.append("prerendered HTML contains a local origin or lang query")
    for old in OLD_HOSTS:
        if old in raw:
            errors.append(f"prerendered HTML contains old host {old}")

    json_ld = [raw_script for attrs, raw_script in parser.scripts if attrs.get("type") == "application/ld+json"]
    if not json_ld:
        errors.append("missing JSON-LD")
    else:
        for block in json_ld:
            try:
                import json

                json.loads(block)
            except Exception as exc:  # noqa: BLE001
                errors.append(f"invalid JSON-LD: {exc}")

    if "<noscript>" in raw:
        errors.append("contains no-JS fallback that duplicates the prerendered page")

    for anchor in parser.anchors:
        link_href = anchor.get("href", "")
        if not link_href or not link_href.startswith("/"):
            if link_href.startswith("https://trewhitt.") or link_href.startswith("http://trewhitt."):
                errors.append(f"apex internal link {link_href}")
            continue
        if link_href.startswith(ASSET_PREFIXES):
            continue
        clean = link_href.split("#", 1)[0].split("?", 1)[0]
        if not clean or clean == "/":
            continue
        if not file_for_path(tree, clean).exists() and not (tree / clean.lstrip("/")).exists():
            errors.append(f"broken internal link {link_href}")

    return {
        "title": parser.title or "",
        "description": descriptions[0] if len(descriptions) == 1 else "",
    }, errors, path


def check_tree(out: Path, lang: str) -> list[str]:
    tree = out / lang
    origin = LANGS[lang]
    other_origin = LANGS["sv"] if lang == "en" else LANGS["en"]
    other_lang = "sv" if lang == "en" else "en"
    errors: list[str] = []

    robots_path = tree / "robots.txt"
    if not robots_path.exists():
        errors.append("missing robots.txt")
    else:
        robots = robots_path.read_text(encoding="utf-8")
        if f"Sitemap: {origin}/sitemap.xml" not in robots:
            errors.append(f"robots.txt missing Sitemap: {origin}/sitemap.xml")

    sitemap_path = tree / "sitemap.xml"
    if not sitemap_path.exists():
        errors.append("missing sitemap.xml")
        return errors

    root = ET.parse(sitemap_path).getroot()
    urls = root.findall("sm:url", SITEMAP_NS)
    if not urls:
        errors.append("sitemap has no URLs")
        return errors

    titles: dict[str, str] = {}
    descriptions: dict[str, str] = {}
    for entry in urls:
        loc = entry.findtext("sm:loc", default="", namespaces=SITEMAP_NS).strip()
        if not loc.startswith(origin):
            errors.append(f"sitemap URL not on {origin}: {loc}")
            continue
        lastmod = entry.findtext("sm:lastmod", default="", namespaces=SITEMAP_NS).strip()
        try:
            date.fromisoformat(lastmod)
        except ValueError:
            errors.append(f"invalid lastmod {lastmod!r} for {loc}")

        path = path_for_url(loc)
        expected_alt = {
            HTML_LANG[lang]: loc,
            HTML_LANG[other_lang]: url_for_path(other_origin, path),
            "x-default": url_for_path(LANGS["sv"], path),
        }
        alternates = {
            link.get("hreflang"): link.get("href")
            for link in entry.findall("x:link", SITEMAP_NS)
            if link.get("rel") == "alternate"
        }
        if alternates != expected_alt:
            errors.append(f"sitemap hreflang mismatch for {loc}: {alternates!r}")

        meta, page_errors, _ = check_page(tree, lang, loc)
        errors.extend(f"{loc}: {error}" for error in page_errors)
        if meta.get("title"):
            previous = titles.get(meta["title"])
            if previous and previous != loc:
                errors.append(f"duplicate title {meta['title']!r} on {previous} and {loc}")
            titles[meta["title"]] = loc
        if meta.get("description"):
            previous = descriptions.get(meta["description"])
            if previous and previous != loc:
                errors.append(f"duplicate description on {previous} and {loc}")
            descriptions[meta["description"]] = loc

    not_found = tree / "404.html"
    if not not_found.exists():
        errors.append("missing 404.html")
    else:
        raw = not_found.read_text(encoding="utf-8")
        parser = PageParser()
        parser.feed(raw)
        robots = [m.get("content", "") for m in parser.metas if m.get("name") == "robots"]
        if not any("noindex" in value for value in robots):
            errors.append("404.html missing noindex")
        if any(link.get("rel") == "canonical" for link in parser.links):
            errors.append("404.html must not have a canonical")
        if any(link.get("hreflang") for link in parser.links):
            errors.append("404.html must not have hreflang links")

    return [f"[{lang}] {error}" for error in errors]


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--out", required=True, type=Path)
    args = parser.parse_args()

    out = args.out.resolve()
    errors: list[str] = []
    for lang in LANGS:
        errors.extend(check_tree(out, lang))

    if errors:
        for error in errors:
            print(f"ERROR: {error}", file=sys.stderr)
        print(f"SEO verification failed with {len(errors)} error(s).", file=sys.stderr)
        return 1

    print("SEO verification passed for en and sv trees.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
