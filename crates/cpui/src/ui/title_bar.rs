//! Built-in platform window controls overlay for [`Options::integrated_title_bar`] on Windows and
//! Linux. On macOS, `NSWindow` draws the native traffic lights so `title_bar_layout` is empty.

use cpui_render::Color;

use crate::layout::Place;
use crate::style::Style;
use crate::ui::Kind;
use crate::window::{TitleBarButton, TitleBarLayout};

use super::Ui;

/// Windows 11 native close button hover fill (`#C42B1C`).
const WIN_CLOSE_HOVER: Color = Color::hex(0xC42B1C);
/// Linux desktop close button hover fill (`#E01B24`).
const LINUX_CLOSE_HOVER: Color = Color::hex(0xE01B24);

impl<'a> Ui<'a> {
    /// Draws the OS-managed window control buttons for an integrated title bar on Windows and
    /// Linux, keeping them above the app's title bar content and registering each button as a
    /// title-bar widget (and the maximize button for Windows 11 Snap Layouts).
    pub(crate) fn integrated_title_bar_controls(&mut self) {
        let layout = self.ctx.title_bar_layout.clone();
        if layout.is_empty() {
            return;
        }
        let (window_w, _) = self.renderer.logical_size();
        if !layout.left.is_empty() {
            self.render_caption_group(&layout, &layout.left, 0.0, "left");
        }
        if !layout.right.is_empty() {
            let right_w = layout.right_width();
            let x = (window_w - right_w).max(0.0);
            self.render_caption_group(&layout, &layout.right, x, "right");
        }
    }

    fn render_caption_group(
        &mut self,
        layout: &TitleBarLayout,
        buttons: &[TitleBarButton],
        x: f32,
        side_key: &'static str,
    ) {
        let group_w = buttons.len() as f32 * layout.button_width + layout.margin_x * 2.0;
        let bar_h = layout.height;
        let style = Style::row()
            .w(group_w)
            .h(bar_h)
            .pl(layout.margin_x)
            .pr(layout.margin_x)
            .items_center();

        self.float_layer(Place::At(x, 0.0), style, false, |ui| {
            let group_id = ui.next_id(Kind::Container).with(side_key);
            ui.nested(group_id, |ui| {
                for &btn in buttons {
                    ui.render_caption_button(layout, btn);
                }
            });
        });
    }

    fn render_caption_button(&mut self, layout: &TitleBarLayout, kind: TitleBarButton) {
        let maximized = self.window_maximized();
        let btn_w = layout.button_width;
        let btn_h = if layout.windows_style {
            layout.height
        } else {
            (layout.height - 14.0).max(28.0)
        };
        let radius = if layout.windows_style { 0.0 } else { 6.0 };

        let theme = self.ctx.theme;
        let dark = theme.is_dark();
        let hover_bg = match kind {
            TitleBarButton::Close if layout.windows_style => WIN_CLOSE_HOVER,
            TitleBarButton::Close => LINUX_CLOSE_HOVER,
            _ if dark => Color::hex(0xFFFFFF).alpha(0.09),
            _ => Color::hex(0x000000).alpha(0.06),
        };
        let normal_fg = theme.foreground;
        let close_hover_fg = Color::hex(0xFFFFFF);
        let win_style = layout.windows_style;

        let slot_style = Style::row()
            .w(btn_w)
            .h(btn_h)
            .rounded(radius)
            .items_center()
            .justify_center();

        let (_, resp) = self
            .container(slot_style)
            .hover(move |s| s.bg(hover_bg))
            .children_with_response(|ui| {
                let is_hovered = ui.ctx.hovered() == Some(ui.parent);
                let fg = if kind == TitleBarButton::Close && is_hovered {
                    close_hover_fg
                } else {
                    normal_fg
                };
                render_caption_glyph(ui, kind, maximized, win_style, fg);
            });

        // Register in `title_bar_widgets` so edge-resizing never intercepts corner clicks.
        self.ctx.title_bar_widgets.insert(resp.id);
        if kind == TitleBarButton::Maximize {
            self.ctx.maximize_button = Some(resp.id);
        }

        if resp.clicked() {
            match kind {
                TitleBarButton::Minimize => self.minimize_window(),
                TitleBarButton::Maximize => self.set_window_maximized(!maximized),
                TitleBarButton::Close => self.request_close(),
            }
        }
    }
}

/// Paints crisp OS-native 1px geometric caption glyphs (`—`, `□` / `❐`, `×`) matching UKUI/GTK
/// and Windows 11 window controls.
fn render_caption_glyph(
    ui: &mut Ui<'_>,
    kind: TitleBarButton,
    maximized: bool,
    windows_style: bool,
    fg: Color,
) {
    match kind {
        TitleBarButton::Minimize => {
            ui.canvas(14, 14).pointer_events_none().paint(|p| {
                p.line((2.0, 7.0), (12.0, 7.0), 1.15, fg);
            });
        }
        TitleBarButton::Maximize if !maximized => {
            let corner = if windows_style { 0.5 } else { 2.0 };
            ui.container(Style::row().w(10).h(10).rounded(corner).border(1, fg))
                .children(|_| {});
        }
        TitleBarButton::Maximize => {
            // Restore glyph (❐): front 8x8 square + back top/right edges offset by 2px.
            ui.canvas(14, 14).pointer_events_none().paint(|p| {
                let w = 1.1;
                // Back square top & right edges
                p.line((4.5, 2.5), (11.5, 2.5), w, fg);
                p.line((11.5, 2.5), (11.5, 9.5), w, fg);
                // Front square
                p.line((2.5, 4.5), (9.5, 4.5), w, fg);
                p.line((9.5, 4.5), (9.5, 11.5), w, fg);
                p.line((9.5, 11.5), (2.5, 11.5), w, fg);
                p.line((2.5, 11.5), (2.5, 4.5), w, fg);
            });
        }
        TitleBarButton::Close => {
            ui.canvas(14, 14).pointer_events_none().paint(|p| {
                p.line((2.5, 2.5), (11.5, 11.5), 1.15, fg);
                p.line((11.5, 2.5), (2.5, 11.5), 1.15, fg);
            });
        }
    }
}
