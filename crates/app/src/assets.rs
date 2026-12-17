//! The icons, from arke-ui, plus the colored place icon, which draws a plain folder as the file
//! list does (`explorer::kind_icon`).

pub(crate) use arke_ui::assets::{Assets, Icon, RING_TRACK, ring_arc};
use arke_ui::file_art::FolderArt;
use gpui::{AnyElement, Hsla, IntoElement, ParentElement, Pixels, Styled, div, svg};

use crate::theme;

/// The padlock File Explorer puts on a BitLocker drive that is locked (#623): a small lock on a
/// rounded patch of the surface colour, over the drive icon's bottom-right corner. `icon` is the
/// size of the drive icon `visual` was drawn at.
pub(crate) fn with_lock_badge(visual: AnyElement, icon: Pixels) -> AnyElement {
    let size = (icon * 0.62).max(theme::scaled_px(9.));
    let layer = |path: Icon, color: gpui::Rgba| {
        svg()
            .absolute()
            .top_0()
            .left_0()
            .size(size)
            .path(path.path())
            .text_color(color)
    };
    div()
        .relative()
        .flex_none()
        .child(visual)
        .child(
            div()
                .absolute()
                .right(gpui::px(-3.))
                .bottom(gpui::px(-3.))
                .size(size)
                .child(layer(Icon::LinkBadgeFill, theme::surface()))
                .child(layer(Icon::Lock, theme::text())),
        )
        .into_any_element()
}

/// [`tinted`] for a drive's icon: with the lock when the drive at `root` is a locked BitLocker
/// drive.
pub(crate) fn drive_icon(
    icon: Icon,
    size: Pixels,
    color: impl Into<Hsla>,
    root: &std::path::Path,
) -> AnyElement {
    let visual = tinted(icon, size, color);
    if crate::locked_drives::is_locked(root) {
        with_lock_badge(visual, size)
    } else {
        visual
    }
}

/// A place icon in its own color, like the known folders in File Explorer and Files: a soft
/// tinted fill under the line, both from [`theme::place_tint`]. A plain folder is the amber
/// folder; any other icon is a plain line in `color`. For the sidebar, Home and Ctrl+T; menus and
/// settings keep one-color line icons.
pub(crate) fn tinted(icon: Icon, size: Pixels, color: impl Into<Hsla>) -> AnyElement {
    let modern_folder = match icon {
        Icon::Folder => Some(FolderArt::Default),
        Icon::KfDocuments => Some(FolderArt::Documents),
        Icon::KfDownload => Some(FolderArt::Downloads),
        Icon::KfPictures => Some(FolderArt::Pictures),
        Icon::KfMusic => Some(FolderArt::Music),
        Icon::KfVideos => Some(FolderArt::Videos),
        Icon::KfDesktop => Some(FolderArt::Favorites),
        Icon::Cloud => Some(FolderArt::Cloud),
        _ => None,
    };
    if let Some(art) = modern_folder {
        return crate::file_icons::folder(art, size);
    }
    let layer = |icon: Icon, color: Hsla| {
        svg()
            .absolute()
            .top_0()
            .left_0()
            .size(size)
            .path(icon.path())
            .text_color(color)
    };
    match (theme::place_tint(icon), icon.tint_layer()) {
        (Some((line, fill)), Some(under)) => div()
            .relative()
            .size(size)
            .flex_none()
            .child(layer(under, fill.into()))
            .child(layer(icon, line.into()))
            .into_any_element(),
        _ => svg()
            .path(icon.path())
            .size(size)
            .flex_none()
            .text_color(color)
            .into_any_element(),
    }
}
