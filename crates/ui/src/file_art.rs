// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! File and folder icons: MintSheet v2 static SVGs in light and dark themes.
//!
//! Each icon was preprocessed from `modern-file-icons/final/svg` into static `light` and `dark`
//! SVGs under `assets/modern/` so `resvg`/`usvg` renders them directly without CSS variables.

use std::fmt::Write as _;

use arke_core::file_look::{Art, Look};

use crate::theme;

/// A folder artwork variant from the MintSheet v2 icon set.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[expect(missing_docs, reason = "each variant is named after its SVG file")]
pub enum FolderArt {
    Default,
    Open,
    Empty,
    Documents,
    Downloads,
    Pictures,
    Music,
    Videos,
    Code,
    Favorites,
    Locked,
    Cloud,
    BackLayer,
    FrontLayer,
}

macro_rules! modern_files {
    ($($variant:ident => $file:literal),* $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        enum FileArt {
            $($variant),*
        }

        impl FileArt {
            const fn svg(self, dark: bool) -> &'static str {
                match (self, dark) {
                    $(
                        (Self::$variant, false) => include_str!(concat!("../assets/modern/light/", $file, ".svg")),
                        (Self::$variant, true) => include_str!(concat!("../assets/modern/dark/", $file, ".svg")),
                    )*
                }
            }
        }

        #[cfg(test)]
        const MODERN_FILES: &[FileArt] = &[$(FileArt::$variant),*];
    };
}

modern_files![
    Audio => "file-audio",
    Cert => "file-cert",
    Code => "file-code",
    Css => "file-css",
    Csv => "file-csv",
    Default => "file-default",
    Dll => "file-dll",
    Doc => "file-doc",
    Ebook => "file-epub",
    Exe => "file-exe",
    Font => "file-font",
    Gif => "file-gif",
    Html => "file-html",
    Image => "file-image",
    Iso => "file-iso",
    Js => "file-js",
    Json => "file-json",
    Link => "file-link",
    Log => "file-log",
    Md => "file-md",
    Pdf => "file-pdf",
    Playlist => "file-playlist",
    Png => "file-png",
    Ppt => "file-ppt",
    Psd => "file-psd",
    Py => "file-py",
    Sh => "file-sh",
    Sql => "file-sql",
    Subtitle => "file-subtitle",
    Svg => "file-svg",
    Ts => "file-ts",
    Txt => "file-txt",
    Video => "file-video",
    Xls => "file-xls",
    Yaml => "file-yaml",
    Zip => "file-zip",
];

macro_rules! modern_folders {
    ($($variant:ident => $file:literal),* $(,)?) => {
        /// Returns the static SVG string for `art` in the requested theme (`dark`).
        #[must_use]
        pub const fn folder_svg(art: FolderArt, dark: bool) -> &'static str {
            match (art, dark) {
                $(
                    (FolderArt::$variant, false) => include_str!(concat!("../assets/modern/light/", $file, ".svg")),
                    (FolderArt::$variant, true) => include_str!(concat!("../assets/modern/dark/", $file, ".svg")),
                )*
            }
        }

        #[cfg(test)]
        const MODERN_FOLDERS: &[FolderArt] = &[$(FolderArt::$variant),*];
    };
}

modern_folders![
    Default => "folder",
    Open => "folder-open",
    Empty => "folder-empty",
    Documents => "folder-documents",
    Downloads => "folder-downloads",
    Pictures => "folder-pictures",
    Music => "folder-music",
    Videos => "folder-videos",
    Code => "folder-code",
    Favorites => "folder-favorites",
    Locked => "folder-locked",
    Cloud => "folder-cloud",
    BackLayer => "folder-back-layer",
    FrontLayer => "folder-front-layer",
];

/// A letter's width and vector strokes on a 7-unit-high grid (zero font dependency).
const fn letter(c: char) -> Option<(f32, &'static str)> {
    Some(match c {
        '0' | 'O' => (4.2, "M0 2.1a2.1 2.1 0 0 1 4.2 0V4.9a2.1 2.1 0 0 1-4.2 0z"),
        '1' => (1.7, "M0 1.3 1.7 0V7"),
        '2' => (4., "M.1 1.9C.2-.6 3.9-.6 3.9 1.9C3.9 3.7 0 4.7 0 7H4"),
        '3' => (4., "M.1 0H3.7L1.8 2.7C4.6 2.5 4.7 7 2 7C.9 7 .2 6.4 0 5.5"),
        '4' => (4.2, "M3.1 7V0L0 4.9H4.2"),
        '5' => (4., "M3.7 0H.6L.3 3.1C4.7 1.9 4.9 7 2 7C.9 7 .2 6.5 0 5.6"),
        '6' => (4.1, "M3.3 0C1.2 1 0 2.8 0 4.9a2.05 2.05 0 1 0 .3-1.1"),
        '7' => (3.9, "M0 0H3.9L1.5 7"),
        '8' => (4., "M2 3.3a1.7 1.65 0 1 1 .01 0M2 3.3a2.1 1.85 0 1 0 .01 0"),
        '9' => (4.1, "M.8 7C2.9 6 4.1 4.2 4.1 2.1a2.05 2.05 0 1 0-.3 1.1"),
        'A' => (4.2, "M0 7 2.1 0 4.2 7M.8 4.8H3.4"),
        'B' => (
            4.,
            "M0 0V7H2.2a1.85 1.85 0 0 0 0-3.7H0M0 3.3H2a1.65 1.65 0 0 0 0-3.3H0",
        ),
        'C' => (4., "M4 1.5A2.05 2.05 0 0 0 0 2.1V4.9A2.05 2.05 0 0 0 4 5.5"),
        'D' => (
            4.1,
            "M0 0V7H1.6A2.5 2.5 0 0 0 4.1 4.5V2.5A2.5 2.5 0 0 0 1.6 0z",
        ),
        'E' => (3.6, "M3.6 0H0V7H3.6M0 3.5H3.1"),
        'F' => (3.5, "M3.5 0H0V7M0 3.6H3"),
        'G' => (
            4.1,
            "M4 1.5A2.05 2.05 0 0 0 0 2.1V4.9A2.05 2.05 0 0 0 4.1 4.9V3.8H2.5",
        ),
        'H' => (4., "M0 0V7M4 0V7M0 3.5H4"),
        'I' => (0.1, "M0 0V7"),
        'J' => (3., "M3 0V5.3A1.5 1.6 0 0 1 0 5.3"),
        'K' => (4., "M0 0V7M3.8 0 0 4.2M1.4 2.7 4 7"),
        'L' => (3.4, "M0 0V7H3.4"),
        'M' => (5., "M0 7V0L2.5 4.2 5 0V7"),
        'N' => (4., "M0 7V0L4 7V0"),
        'P' => (4., "M0 7V0H2a2 2 0 0 1 0 4.1H0"),
        'Q' => (
            4.4,
            "M0 2.1a2.1 2.1 0 0 1 4.2 0V4.9a2.1 2.1 0 0 1-4.2 0zM2.7 5.2 4.4 7.3",
        ),
        'R' => (4.1, "M0 7V0H2a1.95 1.95 0 0 1 0 3.9H0M2.1 3.9 4.1 7"),
        'S' => (
            4.,
            "M3.8 1.4C3.5-.4.2-.5.2 1.8C.2 3.8 4 3.1 4 5.2C4 7.5.2 7.5 0 5.5",
        ),
        'T' => (4., "M0 0H4M2 0V7"),
        'U' => (4.1, "M0 0V4.9a2.05 2.05 0 0 0 4.1 0V0"),
        'V' => (4.2, "M0 0 2.1 7 4.2 0"),
        'W' => (5.8, "M0 0 1.4 7 2.9 1.6 4.4 7 5.8 0"),
        'X' => (4., "M0 0 4 7M4 0 0 7"),
        'Y' => (4., "M0 0 2 3.4 4 0M2 3.4V7"),
        'Z' => (3.9, "M0 0H3.8L0 7H3.9"),
        '+' => (3.4, "M0 3.7H3.4M1.7 2V5.4"),
        '#' => (4.2, "M1.6.4.9 6.6M3.4.4 2.7 6.6M.2 2.4H4.2M0 4.7H4"),
        '<' => (2.8, "M2.8 1.2 0 3.5 2.8 5.8"),
        '>' => (2.8, "M0 1.2 2.8 3.5 0 5.8"),
        '/' => (2.6, "M2.6 0 0 7"),
        _ => return None,
    })
}

const GLYPH_SPACING: f32 = 1.9;

fn text_width(text: &str, height: f32) -> f32 {
    let (count, sum) = text
        .chars()
        .filter_map(letter)
        .fold((0u8, 0.0f32), |(n, w), (lw, _)| (n + 1, w + lw));
    (sum + GLYPH_SPACING * f32::from(count.saturating_sub(1))) * height / 7.
}

fn badge_accent_hex(color: u32, art: Art, dark: bool) -> String {
    if color == 0 {
        return match (art, dark) {
            (Art::Csv, false) => "#059669".to_owned(),
            (Art::Csv, true) => "#34D399".to_owned(),
            (_, false) => "#475569".to_owned(),
            (_, true) => "#94A3B8".to_owned(),
        };
    }
    let (_, chroma, hue) = theme::to_oklch(gpui::rgb(color));
    let lightness = if dark { 0.74 } else { 0.50 };
    let rgb = theme::oklch(lightness, chroma.clamp(0.06, 0.16), hue);
    let byte = |v: f32| (v * 255.).round().clamp(0., 255.) as u8;
    format!("#{:02X}{:02X}{:02X}", byte(rgb.r), byte(rgb.g), byte(rgb.b))
}

fn render_ext_badge(ext: &str, color: u32, art: Art, dark: bool) -> String {
    let accent = badge_accent_hex(color, art, dark);
    let (sheet, fold) = if dark {
        (
            r##"<path d="M 7.9 2.5 H 20.0 L 26.5 9.0 V 27.1 A 2.4 2.4 0 0 1 24.1 29.5 H 7.9 A 2.4 2.4 0 0 1 5.5 27.1 V 4.9 A 2.4 2.4 0 0 1 7.9 2.5 Z" stroke-width="1.15" stroke-linejoin="round" fill="#FFFFFF" fill-opacity="0.075" stroke="#FFFFFF" stroke-opacity="0.15"/>"##,
            r##"<path d="M 20.0 2.5 V 7.4 A 1.6 1.6 0 0 0 21.6 9.0 H 26.5 Z" stroke-width="1.1" stroke-linejoin="round" fill="#FFFFFF" fill-opacity="0.13" stroke="#FFFFFF" stroke-opacity="0.15"/>"##,
        )
    } else {
        (
            r##"<path d="M 7.9 2.5 H 20.0 L 26.5 9.0 V 27.1 A 2.4 2.4 0 0 1 24.1 29.5 H 7.9 A 2.4 2.4 0 0 1 5.5 27.1 V 4.9 A 2.4 2.4 0 0 1 7.9 2.5 Z" stroke-width="1.15" stroke-linejoin="round" fill="#F1F5F9" stroke="#0F172A" stroke-opacity="0.15"/>"##,
            r##"<path d="M 20.0 2.5 V 7.4 A 1.6 1.6 0 0 0 21.6 9.0 H 26.5 Z" stroke-width="1.1" stroke-linejoin="round" fill="#0F172A" fill-opacity="0.08" stroke="#0F172A" stroke-opacity="0.15"/>"##,
        )
    };
    let char_count = ext.chars().count().min(3);
    let (pill_x, pill_w, max_text_w, max_h, stroke_w) = if char_count >= 3 {
        (8.4f32, 15.2f32, 11.4f32, 5.6f32, 1.45f32)
    } else {
        (9.8f32, 12.4f32, 8.8f32, 6.1f32, 1.65f32)
    };
    let unit_w = text_width(ext, 1.0).max(0.1);
    let height = (max_text_w / unit_w).min(max_h);
    let scale = height / 7.;
    let total_w = text_width(ext, height);
    let mut x = 16.0 - total_w / 2.0;
    let y = 18.4 - height / 2.0;

    let mut out = String::with_capacity(900);
    let _ = write!(
        out,
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32" fill="none">{sheet}{fold}<rect x="{pill_x:.1}" y="12.6" width="{pill_w:.1}" height="11.6" rx="2.2" fill="{accent}" fill-opacity="0.18"/><g fill="none" stroke="{accent}" stroke-width="{stroke_w:.2}" stroke-linecap="round" stroke-linejoin="round">"#
    );
    for (lw, strokes) in ext.chars().filter_map(letter) {
        let _ = write!(
            out,
            r#"<path transform="translate({x:.2} {y:.2}) scale({scale:.3})" d="{strokes}"/>"#
        );
        x += (lw + GLYPH_SPACING) * scale;
    }
    out.push_str("</g></svg>");
    out
}

fn select_file_art(look: &Look) -> FileArt {
    match look.art {
        Art::Doc => FileArt::Doc,
        Art::Sheet => FileArt::Xls,
        Art::Slides => FileArt::Ppt,
        Art::Pdf => FileArt::Pdf,
        Art::Text => FileArt::Txt,
        Art::Log => FileArt::Log,
        Art::Markdown => FileArt::Md,
        Art::Csv => FileArt::Csv,
        Art::Ebook => FileArt::Ebook,
        Art::Photo => match look.label.as_str() {
            "PNG" => FileArt::Png,
            "GIF" => FileArt::Gif,
            _ => FileArt::Image,
        },
        Art::Raw => FileArt::Image,
        Art::Vector => FileArt::Svg,
        Art::Layers => FileArt::Psd,
        Art::Video => FileArt::Video,
        Art::Subtitle => FileArt::Subtitle,
        Art::Audio => FileArt::Audio,
        Art::Playlist => FileArt::Playlist,
        Art::Archive => FileArt::Zip,
        Art::Disk => FileArt::Iso,
        Art::Code => match look.label.as_str() {
            "PY" | "NB" => FileArt::Py,
            "JS" | "JSX" => FileArt::Js,
            "TS" | "TSX" => FileArt::Ts,
            "HTML" => FileArt::Html,
            "CSS" | "SCSS" | "LESS" => FileArt::Css,
            "SQL" => FileArt::Sql,
            _ => FileArt::Code,
        },
        Art::Data => match look.label.as_str() {
            "JSON" => FileArt::Json,
            _ => FileArt::Yaml,
        },
        Art::Config | Art::Registry => FileArt::Yaml,
        Art::Script => FileArt::Sh,
        Art::App | Art::Installer | Art::Android => FileArt::Exe,
        Art::Library => FileArt::Dll,
        Art::Font => FileArt::Font,
        Art::Link => FileArt::Link,
        Art::Database => FileArt::Sql,
        Art::Key => FileArt::Cert,
        Art::Mail
        | Art::Calendar
        | Art::Contact
        | Art::Torrent
        | Art::Partial
        | Art::Model
        | Art::Cad
        | Art::Unknown
        | Art::Blank => FileArt::Default,
    }
}

/// `look`'s icon as a static SVG for the current theme.
#[must_use]
pub fn svg(look: &Look, small: bool) -> String {
    svg_themed(look, small, theme::icons_are_dark())
}

/// `look`'s icon as a static SVG for `dark` (dark theme when `true`, light theme when `false`).
#[must_use]
pub fn svg_themed(look: &Look, _small: bool, dark: bool) -> String {
    let keep_bespoke = matches!(look.art, Art::Markdown)
        || (look.art == Art::Code && matches!(look.label.as_str(), "PY" | "JS" | "TS"));
    if !keep_bespoke
        && matches!(
            look.art,
            Art::Text
                | Art::Log
                | Art::Csv
                | Art::Code
                | Art::Data
                | Art::Config
                | Art::Registry
                | Art::Script
                | Art::Unknown
        )
    {
        let mut badge = String::new();
        for ch in look.short.as_str().chars().take(3) {
            badge.push(ch);
        }
        if !badge.is_empty() && badge.chars().all(|c| letter(c).is_some()) {
            return render_ext_badge(&badge, look.color, look.art, dark);
        }
    }
    select_file_art(look).svg(dark).to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use arke_core::filetype::kind_for_extension;

    const ARTS: &[Art] = &[
        Art::Doc,
        Art::Sheet,
        Art::Slides,
        Art::Pdf,
        Art::Text,
        Art::Log,
        Art::Markdown,
        Art::Csv,
        Art::Ebook,
        Art::Photo,
        Art::Raw,
        Art::Vector,
        Art::Layers,
        Art::Video,
        Art::Subtitle,
        Art::Audio,
        Art::Playlist,
        Art::Archive,
        Art::Disk,
        Art::Code,
        Art::Data,
        Art::Config,
        Art::Script,
        Art::App,
        Art::Installer,
        Art::Library,
        Art::Android,
        Art::Font,
        Art::Link,
        Art::Database,
        Art::Mail,
        Art::Calendar,
        Art::Contact,
        Art::Torrent,
        Art::Key,
        Art::Partial,
        Art::Registry,
        Art::Model,
        Art::Cad,
        Art::Unknown,
        Art::Blank,
    ];

    fn assert_static_svg(svg: &str, name: &str) {
        let trimmed = svg.trim();
        assert!(trimmed.starts_with("<svg "), "{name}: {trimmed}");
        assert!(trimmed.contains(r#"viewBox="0 0 32 32""#), "{name}");
        assert!(trimmed.ends_with("</svg>"), "{name}");
        for forbidden in ["var(", "<style", "rgba(", "class=", "{", "}"] {
            assert!(!trimmed.contains(forbidden), "{name} contains {forbidden}");
        }
    }

    #[test]
    fn every_art_and_modern_asset_is_valid_static_svg_in_both_themes() {
        for &art in ARTS {
            let look = Look {
                art,
                label: arke_core::file_look::Label::new("TEST"),
                short: arke_core::file_look::Label::new("TST"),
                color: 0,
                system_first: false,
            };
            for dark in [false, true] {
                for small in [false, true] {
                    let s = svg_themed(&look, small, dark);
                    assert_static_svg(&s, &format!("{art:?} dark={dark} small={small}"));
                }
            }
        }
        for &file in MODERN_FILES {
            for dark in [false, true] {
                assert_static_svg(file.svg(dark), &format!("{file:?} dark={dark}"));
            }
        }
        for &folder in MODERN_FOLDERS {
            for dark in [false, true] {
                assert_static_svg(folder_svg(folder, dark), &format!("{folder:?} dark={dark}"));
            }
        }
    }

    /// Every icon parses and draws visible pixels with resvg, the renderer GPUI uses.
    #[test]
    fn every_modern_icon_renders_with_resvg() {
        let mut all: Vec<(String, &str)> = Vec::new();
        for dark in [false, true] {
            for &file in MODERN_FILES {
                all.push((format!("{file:?} dark={dark}"), file.svg(dark)));
            }
            for &folder in MODERN_FOLDERS {
                all.push((format!("{folder:?} dark={dark}"), folder_svg(folder, dark)));
            }
        }
        assert_eq!(all.len(), 100);
        for (name, svg) in all {
            let tree =
                resvg::usvg::Tree::from_data(svg.as_bytes(), &resvg::usvg::Options::default())
                    .unwrap_or_else(|e| panic!("{name}: {e}"));
            for side in [16u32, 64] {
                let mut pixmap = resvg::tiny_skia::Pixmap::new(side, side).unwrap();
                let scale = side as f32 / 32.;
                resvg::render(
                    &tree,
                    resvg::tiny_skia::Transform::from_scale(scale, scale),
                    &mut pixmap.as_mut(),
                );
                let visible = pixmap.pixels().iter().filter(|p| p.alpha() > 32).count();
                assert!(
                    visible * 10 > (side * side) as usize,
                    "{name} @{side}: {visible} px"
                );
            }
        }
    }

    #[test]
    fn extension_mappings_hit_distinct_modern_icons() {
        let for_ext = |ext: &str| {
            let look = Look::of(kind_for_extension(ext), ext);
            select_file_art(&look)
        };
        assert_eq!(for_ext("png"), FileArt::Png);
        assert_eq!(for_ext("gif"), FileArt::Gif);
        assert_eq!(for_ext("jpg"), FileArt::Image);
        assert_eq!(for_ext("py"), FileArt::Py);
        assert_eq!(for_ext("js"), FileArt::Js);
        assert_eq!(for_ext("ts"), FileArt::Ts);
        assert_eq!(for_ext("html"), FileArt::Html);
        assert_eq!(for_ext("css"), FileArt::Css);
        assert_eq!(for_ext("json"), FileArt::Json);
        assert_eq!(for_ext("yaml"), FileArt::Yaml);
        assert_eq!(for_ext("sql"), FileArt::Sql);
        assert_eq!(for_ext("ps1"), FileArt::Sh);
        assert_eq!(for_ext("md"), FileArt::Md);
        assert_eq!(for_ext("pdf"), FileArt::Pdf);
        assert_eq!(for_ext("zip"), FileArt::Zip);
        assert_eq!(for_ext("exe"), FileArt::Exe);
        assert_eq!(for_ext("dll"), FileArt::Dll);
        assert_eq!(for_ext("iso"), FileArt::Iso);
        assert_eq!(for_ext("pem"), FileArt::Cert);
        assert_eq!(for_ext("lnk"), FileArt::Link);
    }

    #[test]
    fn text_extensions_render_up_to_three_char_badges_with_resvg() {
        for ext in [
            "md",
            "py",
            "js",
            "ts",
            "txt",
            "log",
            "csv",
            "ini",
            "cfg",
            "conf",
            "env",
            "json",
            "yaml",
            "toml",
            "xml",
            "html",
            "css",
            "sql",
            "rs",
            "go",
            "c",
            "cpp",
            "cs",
            "java",
            "sh",
            "ps1",
            "bat",
            "reg",
            "dat",
            "sketchbook",
        ] {
            let look = Look::of(kind_for_extension(ext), ext);
            assert!(
                look.short.as_str().chars().count() <= 3,
                "{ext}: short label {:?}",
                look.short
            );
            for dark in [false, true] {
                let svg = svg_themed(&look, false, dark);
                assert_static_svg(&svg, &format!("{ext} dark={dark}"));
                let tree =
                    resvg::usvg::Tree::from_data(svg.as_bytes(), &resvg::usvg::Options::default())
                        .unwrap_or_else(|e| panic!("{ext} dark={dark}: {e}"));
                for side in [16u32, 64] {
                    let mut pixmap = resvg::tiny_skia::Pixmap::new(side, side).unwrap();
                    let scale = side as f32 / 32.;
                    resvg::render(
                        &tree,
                        resvg::tiny_skia::Transform::from_scale(scale, scale),
                        &mut pixmap.as_mut(),
                    );
                    let visible = pixmap.pixels().iter().filter(|p| p.alpha() > 32).count();
                    assert!(
                        visible * 10 > (side * side) as usize,
                        "{ext} dark={dark} @{side}: {visible} px"
                    );
                }
            }
        }
    }
}
