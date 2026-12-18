# -*- coding: utf-8 -*-
"""Preprocess MintSheet v2 final SVGs into static Light/Dark SVGs compatible with usvg/resvg."""

from __future__ import annotations

import argparse
import re
from pathlib import Path
from lxml import etree

DEFAULT_SRC = Path(r"C:\Users\forst\Documents\Codex\2026-10-21\ch\outputs\modern-file-icons\final\svg")
REPO_ROOT = Path(__file__).resolve().parent.parent
OUT_BASE = REPO_ROOT / "crates" / "ui" / "assets" / "modern"

PALETTE = {
    "ms-blue":    {"light": "#2563EB", "dark": "#60A5FA"},
    "ms-cyan":    {"light": "#0891B2", "dark": "#22D3EE"},
    "ms-indigo":  {"light": "#7C3AED", "dark": "#A78BFA"},
    "ms-rose":    {"light": "#E11D48", "dark": "#FB7185"},
    "ms-emerald": {"light": "#059669", "dark": "#34D399"},
    "ms-amber":   {"light": "#D97706", "dark": "#FBBF24"},
    "ms-slate":   {"light": "#475569", "dark": "#94A3B8"},
}

THEME_STATIC = {
    "light": {
        "sheet_fill": "#F1F5F9",
        "sheet_fill_opacity": None,
        "sheet_stroke": "#0F172A",
        "sheet_stroke_opacity": "0.15",
        "fold_fill": "#0F172A",
        "fold_fill_opacity": "0.08",
        "fold_stroke": "#0F172A",
        "fold_stroke_opacity": "0.15",
        "cut": "#FFFFFF",
    },
    "dark": {
        "sheet_fill": "#FFFFFF",
        "sheet_fill_opacity": "0.075",
        "sheet_stroke": "#FFFFFF",
        "sheet_stroke_opacity": "0.15",
        "fold_fill": "#FFFFFF",
        "fold_fill_opacity": "0.13",
        "fold_stroke": "#FFFFFF",
        "fold_stroke_opacity": "0.15",
        "cut": "#0F172A",
    },
}

FOLDER_BACK_PATH = (
    "M 5.6 5.5 H 11.4 C 12.6 5.5 13.4 6.1 14.0 7.0 L 14.8 8.0 "
    "C 15.2 8.6 15.8 8.9 16.6 8.9 H 26.4 "
    "A 2.6 2.6 0 0 1 29.0 11.5 V 23.9 "
    "A 2.6 2.6 0 0 1 26.4 26.5 H 5.6 "
    "A 2.6 2.6 0 0 1 3.0 23.9 V 8.1 "
    "A 2.6 2.6 0 0 1 5.6 5.5 Z"
)

RGBA_RE = re.compile(r"^rgba\(\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*,\s*([0-9.]+)\s*\)$")
SVG_NS = "http://www.w3.org/2000/svg"


def rgba_to_hex_opacity(val: str) -> tuple[str, str] | None:
    m = RGBA_RE.match(val.strip())
    if not m:
        return None
    r, g, b = int(m.group(1)), int(m.group(2)), int(m.group(3))
    a = m.group(4)
    return f"#{r:02X}{g:02X}{b:02X}", a


def resolve_element(el: etree._Element, theme: str, current_c: str | None) -> None:
    # Remove <style> elements
    for child in list(el):
        local = child.tag.split("}")[-1] if isinstance(child.tag, str) else ""
        if local == "style":
            el.remove(child)

    classes = (el.get("class") or "").split()
    next_c = current_c
    for cls in classes:
        if cls in PALETTE:
            next_c = PALETTE[cls][theme]

    st = THEME_STATIC[theme]
    if "ms-sheet" in classes:
        el.set("fill", st["sheet_fill"])
        if st["sheet_fill_opacity"] is not None:
            el.set("fill-opacity", st["sheet_fill_opacity"])
        el.set("stroke", st["sheet_stroke"])
        el.set("stroke-opacity", st["sheet_stroke_opacity"])
    if "ms-fold" in classes:
        el.set("fill", st["fold_fill"])
        el.set("fill-opacity", st["fold_fill_opacity"])
        el.set("stroke", st["fold_stroke"])
        el.set("stroke-opacity", st["fold_stroke_opacity"])

    if "class" in el.attrib:
        del el.attrib["class"]

    for attr in list(el.attrib.keys()):
        val = el.attrib[attr]
        if "var(--c)" in val:
            if not next_c:
                raise ValueError(f"Found var(--c) without active palette class in {etree.tostring(el)}")
            val = val.replace("var(--c)", next_c)
        if "var(--cut)" in val:
            val = val.replace("var(--cut)", st["cut"])

        converted = rgba_to_hex_opacity(val)
        if converted is not None:
            hex_color, opacity = converted
            el.attrib[attr] = hex_color
            if attr == "fill":
                el.set("fill-opacity", opacity)
            elif attr == "stroke":
                el.set("stroke-opacity", opacity)
            else:
                raise ValueError(f"Unexpected rgba attribute {attr}={val}")
        else:
            el.attrib[attr] = val

    for child in el:
        if isinstance(child.tag, str):
            resolve_element(child, theme, next_c)


def apply_custom_overrides(root: etree._Element, filename: str, theme: str) -> None:
    st = THEME_STATIC[theme]
    if filename == "file-md.svg":
        md_blue = "#0088E8" if theme == "light" else "#38BDF8"
        paths = [el for el in root if isinstance(el.tag, str) and el.tag.endswith("path")]
        if len(paths) >= 2:
            # Body sheet and folded corner match MintSheet light/dark theme tokens.
            for el, fill_key, fill_op, stroke_op in (
                (paths[0], "sheet_fill", "sheet_fill_opacity", "sheet_stroke_opacity"),
                (paths[1], "fold_fill", "fold_fill_opacity", "fold_stroke_opacity"),
            ):
                el.set("fill", st[fill_key])
                if st[fill_op] is not None:
                    el.set("fill-opacity", st[fill_op])
                elif "fill-opacity" in el.attrib:
                    del el.attrib["fill-opacity"]
                el.set("stroke", st["sheet_stroke"])
                el.set("stroke-opacity", st[stroke_op])
        for el in root.iter():
            if isinstance(el.tag, str) and el.get("stroke") == "#1E3A8A":
                el.set("stroke", md_blue)
    elif filename == "file-py.svg":
        py_blue = "#3B8CC9" if theme == "light" else "#64B5F6"
        for parent in root.iter():
            for child in list(parent):
                local = child.tag.split("}")[-1] if isinstance(child.tag, str) else ""
                if local == "rect":
                    parent.remove(child)
        for el in root.iter():
            if isinstance(el.tag, str) and el.get("stroke") in ("#D97706", "#FBBF24"):
                el.set("stroke", py_blue)


def transform_svg(svg_text: str, theme: str, filename: str = "") -> str:
    root = etree.fromstring(svg_text.encode("utf-8"))
    resolve_element(root, theme, None)
    if filename:
        apply_custom_overrides(root, filename, theme)
    out = etree.tostring(root, encoding="unicode")
    validate_static_svg(out, theme)
    return out + "\n"


def make_folder_layers(theme: str) -> tuple[str, str]:
    c = PALETTE["ms-blue"][theme]
    back = (
        f'<svg xmlns="{SVG_NS}" viewBox="0 0 32 32" fill="none">'
        f'<path d="{FOLDER_BACK_PATH}" fill="{c}" fill-opacity="0.52"/>'
        f"</svg>\n"
    )
    front = (
        f'<svg xmlns="{SVG_NS}" viewBox="0 0 32 32" fill="none">'
        f'<rect x="3.0" y="11.2" width="26.0" height="15.3" rx="2.6" fill="{c}"/>'
        f"</svg>\n"
    )
    validate_static_svg(back, f"{theme}/folder-back-layer")
    validate_static_svg(front, f"{theme}/folder-front-layer")
    return back, front


def validate_static_svg(svg_text: str, label: str) -> None:
    for forbidden in ("var(", "<style", "rgba(", "class="):
        if forbidden in svg_text:
            raise ValueError(f"{label}: contains forbidden token {forbidden!r}:\n{svg_text}")
    root = etree.fromstring(svg_text.encode("utf-8"))
    if root.tag != f"{{{SVG_NS}}}svg":
        raise ValueError(f"{label}: root is not <svg>")
    if root.get("viewBox") != "0 0 32 32":
        raise ValueError(f"{label}: unexpected viewBox {root.get('viewBox')!r}")


def main() -> None:
    parser = argparse.ArgumentParser(description="Sync and compile MintSheet SVGs for Arke")
    parser.add_argument("--src", type=Path, default=DEFAULT_SRC, help="Source final/svg directory")
    args = parser.parse_args()

    src_files = sorted(args.src.glob("*.svg"))
    if len(src_files) != 48:
        raise RuntimeError(f"Expected 48 SVG files in {args.src}, found {len(src_files)}")

    total = 0
    for theme in ("light", "dark"):
        out_dir = OUT_BASE / theme
        out_dir.mkdir(parents=True, exist_ok=True)
        for src_file in src_files:
            converted = transform_svg(src_file.read_text(encoding="utf-8"), theme, src_file.name)
            (out_dir / src_file.name).write_text(converted, encoding="utf-8")
            total += 1
        back, front = make_folder_layers(theme)
        (out_dir / "folder-back-layer.svg").write_text(back, encoding="utf-8")
        (out_dir / "folder-front-layer.svg").write_text(front, encoding="utf-8")
        total += 2

    print(f"Successfully generated and validated {total} static SVGs under {OUT_BASE}")


if __name__ == "__main__":
    main()
