//! File and folder icons: MintSheet v2 static SVGs in light and dark themes.
//!
//! Each icon was preprocessed from `modern-file-icons/final/svg` into static `light` and `dark`
//! SVGs under `assets/modern/` so `resvg`/`usvg` renders them directly without CSS variables.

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
    svg_themed(look, small, theme::is_dark())
}

/// `look`'s icon as a static SVG for `dark` (dark theme when `true`, light theme when `false`).
#[must_use]
pub fn svg_themed(look: &Look, _small: bool, dark: bool) -> String {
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
}
