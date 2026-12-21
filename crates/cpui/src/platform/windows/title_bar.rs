//! Integrated title bar geometry on Windows.
//!
//! Matches Windows 11 standard caption buttons (`46x32` DIPs on the top-right) while CPUI's
//! sizing frame (`frame.rs`) preserves the native border/shadow/corners and `caption.rs` routes
//! `HTMAXBUTTON` on the maximize button so Windows 11 Snap Layouts open on hover.

use winit::window::Window;

use crate::window::{TitleBarButton, TitleBarInsets, TitleBarLayout};

const CAPTION_BUTTON_WIDTH: f32 = 46.0;
const CAPTION_HEIGHT: f32 = 32.0;

/// The Windows caption button layout for `window`, empty in full screen.
pub(crate) fn title_bar_layout(window: &Window, resizable: bool) -> TitleBarLayout {
    if window.fullscreen().is_some() {
        return TitleBarLayout::default();
    }
    let mut right = vec![TitleBarButton::Minimize];
    if resizable {
        right.push(TitleBarButton::Maximize);
    }
    right.push(TitleBarButton::Close);
    TitleBarLayout {
        left: Vec::new(),
        right,
        button_width: CAPTION_BUTTON_WIDTH,
        height: CAPTION_HEIGHT,
        margin_x: 0.0,
        windows_style: true,
    }
}

/// Insets reserved for the Windows caption buttons of an integrated title bar.
pub(crate) fn title_bar_insets(window: &Window, resizable: bool) -> TitleBarInsets {
    title_bar_layout(window, resizable).insets()
}
