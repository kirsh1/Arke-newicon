//! File and folder icons on screen: the pictures of [`crate::file_art`], drawn once per
//! icon, theme, and pixel size and kept.

use std::collections::HashMap;
use std::sync::Arc;

use arke_core::file_look::Look;
use arke_ui::file_art::FolderArt;
use gpui::{AnyElement, App, Global, Pixels, RenderImage, SvgSize, Window, img, prelude::*, size};

use crate::theme;

/// Icons drawn up to this size (at 100% interface scale) take the small form.
const SMALL_UP_TO: f32 = 24.;
/// Drawn icons kept; past it (sizing the icons view with the slider makes many) they are drawn
/// again as needed.
const KEPT: usize = 256;

/// A cached icon: file or folder, theme, and the side in pixels it was drawn at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Key {
    File(Look, bool, bool, i32),
    Folder(FolderArt, bool, i32),
}

#[derive(Default)]
struct Drawn(HashMap<Key, Arc<RenderImage>>);

impl Global for Drawn {}

/// The icon of `look`, `side` wide.
pub(crate) fn icon(look: Look, side: Pixels) -> AnyElement {
    let small = side <= theme::scaled_px(SMALL_UP_TO);
    img(move |window: &mut Window, cx: &mut App| {
        let px = (f32::from(side) * window.scale_factor()).round().max(1.) as i32;
        let dark = theme::icons_are_dark();
        drawn(Key::File(look, small, dark, px), window, cx).map(Ok)
    })
    .size(side)
    .flex_none()
    .into_any_element()
}

/// The folder icon of `art`, `side` wide.
pub(crate) fn folder(art: FolderArt, side: Pixels) -> AnyElement {
    img(move |window: &mut Window, cx: &mut App| {
        let px = (f32::from(side) * window.scale_factor()).round().max(1.) as i32;
        let dark = theme::icons_are_dark();
        drawn(Key::Folder(art, dark, px), window, cx).map(Ok)
    })
    .size(side)
    .flex_none()
    .into_any_element()
}

fn drawn(key: Key, window: &mut Window, cx: &mut App) -> Option<Arc<RenderImage>> {
    if let Some(image) = cx.default_global::<Drawn>().0.get(&key) {
        return Some(Arc::clone(image));
    }
    let px = match key {
        Key::File(_, _, _, px) | Key::Folder(_, _, px) => px,
    };
    let svg_owned;
    let svg_bytes: &[u8] = match key {
        Key::File(look, small, dark, _) => {
            svg_owned = crate::file_art::svg_themed(&look, small, dark);
            svg_owned.as_bytes()
        }
        Key::Folder(art, dark, _) => arke_ui::file_art::folder_svg(art, dark).as_bytes(),
    };
    let renderer = cx.svg_renderer();
    let side = gpui::DevicePixels(px);
    let image = renderer
        .parse_svg(svg_bytes)
        .and_then(|svg| renderer.render_parsed(&svg, SvgSize::ExactSize(size(side, side))))
        .inspect_err(|err| log::warn!("icon {key:?}: {err}"))
        .ok()?;
    let kept = &mut cx.default_global::<Drawn>().0;
    let old = if kept.len() >= KEPT {
        std::mem::take(kept)
    } else {
        HashMap::new()
    };
    kept.insert(key, Arc::clone(&image));
    for (_, image) in old {
        // Also out of GPU memory; what is on screen is drawn again.
        cx.drop_image(image, Some(window));
    }
    Some(image)
}
