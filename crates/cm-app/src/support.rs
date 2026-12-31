//! One optional invitation per profile, after the opening and before any tour.
//! The QR code, visible link and browser action use the same fixed HTTPS address.
//! Displaying the card does not contact Ko-fi.
use std::sync::OnceLock;

use cm_core::config::Config;
use cm_ui::{Glyph, Ui, color, motion};
use gpui::{AnimationExt, Bounds, Context, FontWeight, Pixels, Window, canvas, div, fill, linear_color_stop,
    linear_gradient, point, prelude::*, px, rgb, size};
use qrcodegen::{QrCode, QrCodeEcc};

use crate::{feedback::{KO_FI_HANDLE, donation_url}, home::{Console, View}, i18n::{self, t}, input::Pad, sound::Sound};

const WIDTH: f32 = 1380.;
const HEIGHT: f32 = 606.;
const QR: f32 = 344.;
const MINT: u32 = 0x9df7d1;

struct Invite {
    url: String,
    code: QrCode,
}

fn invitation() -> Option<&'static Invite> {
    static INVITE: OnceLock<Option<Invite>> = OnceLock::new();
    INVITE.get_or_init(|| {
        let url = donation_url()?;
        let code = QrCode::encode_text(&url, QrCodeEcc::Medium).ok()?;
        Some(Invite { url, code })
    }).as_ref()
}

pub(crate) fn invite_due(config: &Config) -> bool {
    !config.read_only && !config.support_invite_shown && donation_url().is_some()
}

impl Console {
    /// Only called on a visible, idle Home. Closing the window on this card
    /// must not repeat it or consume the tour waiting behind it.
    pub(crate) fn show_pending_support(&mut self, cx: &mut Context<Self>) -> bool {
        if !std::mem::take(&mut self.pending_support) || !invite_due(&self.config) || invitation().is_none() {
            return false;
        }
        self.config.support_invite_shown = true;
        self.save_config();
        if self.save_failed.get() {
            // Avoid marking an unseen card in a later save or retrying on every tick.
            self.config.support_invite_shown = false;
            return false;
        }
        self.view = View::Support;
        cx.notify();
        true
    }

    pub(crate) fn support_press(&mut self, p: Pad, cx: &mut Context<Self>) {
        if self.view != View::Support { return; }
        match p {
            Pad::X => {
                if self.opening_browser { return; }
                let Some(invite) = invitation() else { return };
                self.sounds.play(Sound::Confirm);
                // Keep the QR until Windows accepts the link. If the user
                // continued meanwhile, don't advance the tour a second time.
                return self.open_browser(invite.url.clone(), cx, |c, opened, cx| {
                    if opened && c.view == View::Support { c.finish_support(cx); }
                });
            }
            Pad::A => self.sounds.play(Sound::Confirm),
            Pad::B | Pad::Menu => self.sounds.play(Sound::Back),
            _ => return,
        }
        self.finish_support(cx);
    }

    fn finish_support(&mut self, cx: &mut Context<Self>) {
        self.view = View::Home;
        self.show_pending_welcome(true, cx);
        cx.notify();
    }

    pub(crate) fn support_view(&self, ui: &Ui, title_bar: f32, cx: &mut Context<Self>) -> gpui::AnyElement {
        let Some(invite) = invitation() else { return div().into_any_element() };
        let available = (ui.design.height * ui.scale - title_bar).max(1.);
        let ui = Ui { scale: ui.scale.min(available / (HEIGHT + 72.)), ..*ui };
        let mut heading = i18n::ui_font();
        heading.family = cm_ui::LAUNCHER_TITLE_FONT.into();
        heading.weight = FontWeight::BOLD;
        let click = |button| cx.listener(move |this, _: &gpui::ClickEvent, _, cx| this.support_press(button, cx));
        let byline = div().flex().items_center().gap(ui.u(18.))
            .child(canvas(|_, _, _| (), |bounds, _, window, _| coffee(bounds, window)).w(ui.u(96.)).h(ui.u(84.)))
            .child(div().text_size(ui.u(30.)).font_weight(FontWeight::SEMIBOLD).text_color(rgb(MINT)).child(KO_FI_HANDLE));
        let label = if self.opening_browser { i18n::tf("Abrindo {0}", &[&"Ko-fi"]) } else { t("Apoiar pelo Ko-fi").to_owned() };
        let actions = div().flex().items_center().gap(ui.u(20.)).text_size(ui.u(27.)).line_height(ui.u(34.))
            .font_weight(FontWeight::SEMIBOLD)
            .child(div().id("support-continue").cursor_pointer().flex().items_center().h(ui.u(72.)).px(ui.u(31.))
                .gap(ui.u(15.)).rounded_full().bg(rgb(MINT)).hover(|s| s.bg(rgb(0xbaffdf))).active(|s| s.bg(rgb(0x80dcb8)))
                .text_color(rgb(0x102a27))
                .child(div().size(ui.u(34.)).rounded_full().bg(rgb(0x14352e)).text_color(rgb(0xc2ffe6))
                    .text_size(ui.u(18.)).line_height(ui.u(24.)).font_weight(FontWeight::BOLD).flex().items_center().justify_center().child("A"))
                .child(t("Continuar")).on_click(click(Pad::A)))
            .child(div().id("support-ko-fi").cursor_pointer().flex().items_center().h(ui.u(72.)).px(ui.u(28.))
                .gap(ui.u(15.)).rounded_full().bg(color::white(0.085)).hover(|s| s.bg(color::white(0.17)))
                .active(|s| s.bg(color::white(0.22))).border(ui.u(1.5)).border_color(color::white(0.14))
                .child(ui.pad_button(Glyph::Text("X"))).child(label).on_click(click(Pad::X)));
        let message = div().w(ui.u(810.)).h_full().py(ui.u(58.)).flex().flex_col().justify_between()
            .child(byline)
            .child(div().flex().flex_col().gap(ui.u(19.))
                .child(div().font(heading).text_size(ui.u(51.)).line_height(ui.u(66.)).child(t("Quer apoiar o projeto?")))
                .child(div().text_size(ui.u(31.)).line_height(ui.u(42.)).text_color(rgb(0xe0e9ed))
                    .child(t("Seu apoio me ajuda a pagar as ferramentas de IA que uso para desenvolver o Console Mode e trazer novas funções pra você.")))
                .child(div().text_size(ui.u(26.)).line_height(ui.u(36.)).text_color(rgb(0xb9ccc9))
                    .child(t("O app é gratuito. Contribua só se quiser."))))
            .child(actions);
        let link = invite.url.trim_start_matches("https://");
        let scan = div().w(ui.u(420.)).flex().flex_col().items_center().gap(ui.u(18.))
            .child(div().text_size(ui.u(25.)).line_height(ui.u(34.)).text_color(rgb(0xd5eee7)).child(t("Aponte a câmera do celular")))
            .child(div().id("support-qr").cursor_pointer().size(ui.u(QR)).rounded(ui.u(24.)).bg(rgb(0xffffff))
                .shadow(ui.raised(ui.lift_lg(), 0.22))
                .child(canvas(|_, _, _| (), move |bounds, _, window, _| draw_code(&invite.code, bounds, window)).size_full())
                .on_click(click(Pad::X)))
            .child(div().id("support-url").cursor_pointer().py(ui.u(3.)).px(ui.u(12.)).rounded(ui.u(10.))
                .text_size(ui.u(28.)).line_height(ui.u(37.)).text_color(rgb(MINT)).font_weight(FontWeight::SEMIBOLD)
                .hover(|s| s.bg(color::white(0.1))).underline().child(link).on_click(click(Pad::X)));
        let card = div().relative().flex_none().w(ui.u(WIDTH)).h(ui.u(HEIGHT)).rounded(ui.u(36.))
            .border(ui.u(1.5)).border_color(color::white(0.12))
            .bg(linear_gradient(112., linear_color_stop(rgb(0x16212b), 0.26), linear_color_stop(rgb(0x104239), 1.)))
            .shadow(ui.raised(ui.lift_lg(), 0.28)).flex().items_center().justify_between().pl(ui.u(70.)).pr(ui.u(46.))
            .child(message).child(scan);
        let travel = ui.u(motion::dist(20.));
        div().id("support-invite").absolute().top_0().left_0().size_full().occlude()
            .bg(color::shade(0.78)).pt(px(title_bar)).flex().items_center().justify_center()
            .on_mouse_down(gpui::MouseButton::Right, cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.support_press(Pad::B, cx);
            }))
            .child(card.with_animation("support-enter", motion::out(motion::MODAL_IN), move |el, t| el.top(travel * (1. - t))))
            .with_animation("support-dim", motion::out(motion::MODAL_IN), |el, t| el.opacity(t)).into_any_element()
    }
}

/// Snap to whole device pixels, preserving at least four blank modules on
/// every side. Draw horizontal runs, keeping the QR sharp at fractional DPI.
fn draw_code(code: &QrCode, bounds: Bounds<Pixels>, window: &mut Window) {
    let dpi = window.scale_factor();
    let n = code.size();
    let side = f32::from(bounds.size.width.min(bounds.size.height)) * dpi;
    let step = (side / (n + 8) as f32).floor();
    if step < 1. { return; }
    let pad = ((side - step * n as f32) / 2.).floor();
    let origin = window.pixel_snap_point(bounds.origin) + point(px(pad / dpi), px(pad / dpi));
    let unit = px(step / dpi);
    for y in 0..n {
        let mut x = 0;
        while x < n {
            if !code.get_module(x, y) { x += 1; continue; }
            let start = x;
            while x < n && code.get_module(x, y) { x += 1; }
            let at = origin + point(unit * start as f32, unit * y as f32);
            window.paint_quad(fill(Bounds::new(at, size(unit * (x - start) as f32, unit)), rgb(0x0b1921)));
        }
    }
}

/// A tiny pixel-art coffee cup, drawn with the card and never fetched.
fn coffee(bounds: Bounds<Pixels>, window: &mut Window) {
    let unit = bounds.size.width / 16.;
    for (y, row) in [
        "    +   +       ",
        "   +   +      * ",
        "    +   +    ***",
        "              * ",
        "  ##########    ",
        "  ##########++  ",
        "  ##rr#rr###  + ",
        "  ##rrrrr###  + ",
        "  ###rrr####++  ",
        "  +###r####+    ",
        "   +######+     ",
        "    ++++++      ",
        " ************   ",
        "  ++++++++++    ",
    ].iter().enumerate() {
        for (x, cell) in row.bytes().enumerate() {
            let ink = match cell { b'#' => 0xf6fff9, b'r' => 0xff6171, b'+' => 0x63b9aa, b'*' => MINT, _ => continue };
            let origin = bounds.origin + point(unit * x as f32, unit * y as f32);
            window.paint_quad(fill(window.pixel_snap_bounds(Bounds::new(origin, size(unit, unit))), rgb(ink)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_invitation_is_independent_of_version_and_previous_tours() {
        for json in [
            "{}",
            r#"{"tourDone":true,"lastRunVersion":"1.7.1","importedFrom":"1.7"}"#,
            r#"{"tourDone":true,"lastRunVersion":"2.0.0-beta.4"}"#,
            r#"{"tourDone":false,"lastRunVersion":"2.0.0-beta.3"}"#,
            r#"{"tourDone":true,"lastRunVersion":"2.0.0-beta.5"}"#,
        ] {
            let mut profile = Config::from_json(json).unwrap();
            assert!(invite_due(&profile), "{json}");
            profile.support_invite_shown = true;
            let mut restored = Config::from_json(&profile.to_json()).unwrap();
            assert!(!invite_due(&restored));
            assert_eq!(restored.tour_done, profile.tour_done);
            assert_eq!(restored.last_run_version, profile.last_run_version);
            restored.last_run_version = "2.0.0".into();
            restored.tour_done = false;
            assert!(!invite_due(&restored));
        }
    }

    #[test]
    fn an_unreadable_profile_does_not_ask_for_support() {
        assert!(!invite_due(&Config { read_only: true, ..Config::default() }));
    }

    #[test]
    fn qr_encodes_only_the_public_creator_link() {
        let invite = invitation().unwrap();
        assert_eq!(invite.url, "https://ko-fi.com/lippdev");
        let expected = QrCode::encode_text("https://ko-fi.com/lippdev", QrCodeEcc::Medium).unwrap();
        assert_eq!(invite.code.size(), expected.size());
        for y in 0..expected.size() {
            for x in 0..expected.size() {
                assert_eq!(invite.code.get_module(x, y), expected.get_module(x, y));
            }
        }
    }
}
