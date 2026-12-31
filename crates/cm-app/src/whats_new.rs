//! What's new. Show once after an upgrade, or on demand from System → Updates.
//! The installed version selects the content. Startup never needs the network.
use std::{path::Path, time::{Duration, Instant}};

use cm_core::{release_notes::{self, Notice, Saved}, update::REPOSITORY};
use cm_ui::{Glyph, Ui, color, glyph, motion};
use gpui::{AnimationExt, Context, Div, FontWeight, SharedString, canvas, div, linear_color_stop, linear_gradient, prelude::*, rgb};

use crate::{
    home::{Console, View},
    i18n::{n, t, tf},
    input::Pad,
    sound::Sound,
};

#[path = "changelog_art.rs"]
mod art;
#[path = "update_tour.rs"]
mod guide;
use guide::Stop;

const CURRENT: &str = env!("CARGO_PKG_VERSION");
const BETA_5: &str = "2.0.0-beta.5";
const PER_PAGE: usize = 3;
const ROW: f32 = 146.;
const FOOTER: f32 = 118.;
const HEIGHT: f32 = art::HEIGHT + ROW * PER_PAGE as f32 + FOOTER + 22.;

pub fn save_for_next_start(data_dir: &Path, u: &cm_core::update::Update) {
    let saved = Saved { version: u.version.clone(), notes: u.notes.clone(), page_url: u.page_url.clone() };
    if let Ok(text) = serde_json::to_string_pretty(&saved) { let _ = std::fs::write(data_dir.join(release_notes::FILE), text); }
}

fn load_notes(data_dir: &Path) -> Option<Saved> {
    let file = data_dir.join(release_notes::FILE);
    if file.metadata().ok()?.len() > 512 * 1024 { return None; }
    let text = std::fs::read_to_string(file).ok()?;
    let saved: Saved = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
    (saved.version == CURRENT).then_some(saved)
}

/// Some 1.7 profiles predate lastRunVersion. A migration is still an upgrade.
fn previous_version<'a>(last: &'a str, imported: &str) -> &'a str {
    if last.is_empty() && imported == "1.7" { "1.7.0" } else { last }
}

fn version_label(version: &str) -> String {
    let Some((base, serial)) = version.split_once("-beta.") else { return version.to_owned() };
    format!("{} {} {serial}", base.strip_suffix(".0").unwrap_or(base), t("Beta"))
}

struct Entry {
    icon: char,
    tint: u32,
    heading: SharedString,
    body: SharedString,
    stop: Option<Stop>,
}

impl Entry {
    fn new(icon: char, tint: u32, heading: &'static str, body: &'static str) -> Self {
        Self { icon, tint, heading: t(heading).into(), body: t(body).into(), stop: None }
    }

    fn at(self, stop: Stop) -> Self { Self { stop: Some(stop), ..self } }
}

fn entries(notice: &Notice) -> Vec<Entry> {
    const MINT: u32 = 0x8df0c6;
    const BLUE: u32 = 0x95c7ff;
    const LILAC: u32 = 0xcbb6ff;
    match notice.version.as_str() {
        BETA_5 => vec![
            Entry::new(glyph::TRANSLATE, MINT, n("Mais opções de idioma"),
                n("Em Sistema → Idioma, escolha japonês, coreano, chinês simplificado ou chinês tradicional.")).at(Stop::Language),
            Entry::new(glyph::FEEDBACK, BLUE, n("Relate problemas pelo controle"),
                n("Escolha um dos 12 problemas ou escreva o que aconteceu. Você decide se inclui os eventos recentes.")).at(Stop::Feedback),
            Entry::new(glyph::ASPECT_RATIO, MINT, n("Tela cheia sem bordas"),
                n("Em Sistema → Aparência, escolha como abrir o app. O Console Mode lembra sua escolha.")).at(Stop::Window),
            Entry::new(glyph::SPORTS_ESPORTS, LILAC, n("Jogos da Steam no Início"),
                n("Corrigimos uma falha que podia fechar o app ao carregar seus jogos recentes da Steam.")).at(Stop::Steam),
            Entry::new(glyph::APPS, MINT, n("Seu iniciador padrão"),
                n("No menu do iniciador, escolha qual app abrir com o WakeOn e o atalho 1 Click.")).at(Stop::Launcher),
            Entry::new(glyph::TV, BLUE, n("Mais segurança ao trocar de tela"),
                n("O app verifica o modo de vídeo e mantém o backup se não conseguir restaurar a tela ou o áudio.")).at(Stop::Displays),
            Entry::new(glyph::SYSTEM_UPDATE, LILAC, n("Atualizações sem interromper a partida"),
                n("Se você começar uma sessão durante o download, a instalação fica para depois.")).at(Stop::Updates),
        ],
        release_notes::BETA_WELCOME => vec![Entry::new(glyph::SPORTS_ESPORTS, MINT, n("Boas-vindas ao Console Mode 2.0 Beta!"),
            n("Recriamos o app em Rust com uma nova interface para controle. No Início, você pode mostrar jogos recentes da Steam. Em Sessão, escolha tela, HDR e áudio. Durante o jogo, segure Menu ou Options para ajustar o volume, trocar de janela ou fechá-la. Obrigado por testar a beta!"))],
        version => {
            // A future version with no curated spread still shows its actual
            // changelog. An unnumbered draft must never be passed off as shipped.
            let language = crate::i18n::code();
            let embedded = if language == "pt-BR" { include_str!("../../../CHANGELOG.md") }
                else { include_str!("../../../CHANGELOG.en-US.md") };
            let local = release_notes::version_section(embedded, version)
                .map(|section| release_notes::highlights(section, language)).unwrap_or_default();
            // Outside English and Portuguese the downloaded release may have a
            // translated summary that is absent from the bundled English file.
            let prefer_download = !matches!(language, "pt-BR" | "en-US") && !notice.items.is_empty();
            let notes = if local.is_empty() || prefer_download { &notice.items } else { &local };
            if notes.is_empty() {
                return vec![Entry { icon: glyph::SYSTEM_UPDATE, tint: MINT, stop: None,
                    heading: tf("Atualizado para a versão {0}", &[&version]).into(),
                    body: t("Veja o que mudou nas notas desta versão.").into() }];
            }
            notes.iter().map(|body| Entry { icon: glyph::CHECK, tint: MINT, heading: "".into(), body: body.clone().into(), stop: None }).collect()
        }
    }
}

/// One owner for the dialog and its animation state. The page position can
/// reverse mid-transition without restarting from the previous endpoint.
pub(crate) struct Changelog {
    notice: Notice,
    entries: Vec<Entry>,
    page: usize,
    from: f32,
    switched: Instant,
    generation: usize,
    closing: bool,
    automatic: bool,
    guided: bool,
    guide_cursor: usize,
}

impl Changelog {
    fn new(notice: Notice, automatic: bool, generation: usize) -> Self {
        Self { entries: entries(&notice), notice, automatic, generation, page: 0, from: 0., guided: false, guide_cursor: 0,
            switched: Instant::now(), closing: false }
    }

    fn for_update(notice: Notice, previous: &str) -> Self {
        let mut dialog = Self::new(notice, true, 0);
        dialog.guided = dialog.has_guide() && release_notes::beta_upgrade(previous, &dialog.notice.version);
        dialog
    }

    fn has_guide(&self) -> bool { !self.entries.is_empty() && self.entries.iter().all(|e| e.stop.is_some()) }

    fn pages(&self) -> usize {
        if self.guided { self.entries.len() } else { self.entries.len().div_ceil(PER_PAGE) }
    }

    /// Spread seven highlights over 3, 2 and 2 rows instead of leaving one on its own.
    fn summary_rows(&self, page: usize) -> std::ops::Range<usize> {
        let count = self.entries.len();
        let pages = count.div_ceil(PER_PAGE).max(1);
        let start = |i: usize| (i * count).div_ceil(pages);
        start(page)..start(page + 1)
    }

    fn switch_layout(&mut self) {
        if !self.has_guide() || self.closing { return; }
        if self.guided {
            self.guide_cursor = self.page;
            self.page = self.page * self.entries.len().div_ceil(PER_PAGE) / self.entries.len();
        } else {
            let rows = self.summary_rows(self.page);
            self.page = if rows.contains(&self.guide_cursor) { self.guide_cursor } else { rows.start };
        }
        self.guided = !self.guided;
        self.from = self.page as f32;
    }

    fn position(&self) -> f32 {
        let progress = (self.switched.elapsed().as_secs_f32() * 1000. / motion::TAB as f32).min(1.);
        // Quadratic ease-out leaves about 60 ms to fade the previous text and
        // 140 ms for the next. Reversals start at the current position.
        self.from + (self.page as f32 - self.from) * (progress * (2. - progress))
    }

    fn go_to(&mut self, page: usize) -> bool {
        if page >= self.pages() || page == self.page || self.closing { return false; }
        self.from = self.position();
        self.page = page;
        self.switched = Instant::now();
        true
    }
}

impl Console {
    pub(crate) fn prepare_welcome(&mut self) {
        self.pending_support = crate::support::invite_due(&self.config);
        let saved = load_notes(&self.paths.data_dir);
        let last = previous_version(&self.config.last_run_version, &self.config.imported_from);
        let (notice, record) = release_notes::decide(last, CURRENT, saved.as_ref(), crate::i18n::code(), REPOSITORY);
        self.pending_tour_step = (!self.config.tour_done).then_some(0);
        if let Some(notice) = notice {
            crate::startup_log(&format!("novidades: versão {} (antes {})", notice.version, last));
            let dialog = Changelog::for_update(notice, last);
            if dialog.guided { self.pending_tour_step = None; }
            self.pending_whats_new = Some(dialog);
        } else if self.config.last_run_version != record {
            self.config.last_run_version = record;
            self.save_config();
        }
    }

    pub(crate) fn has_pending_welcome(&self) -> bool {
        self.pending_support || self.pending_whats_new.is_some() || self.pending_tour_step.is_some()
    }

    /// The invitation precedes both tours. Defer recording the update until
    /// the user gets past the invitation and can see the release notes.
    pub(crate) fn show_pending_welcome(&mut self, visible: bool, cx: &mut Context<Self>) {
        if !visible || self.intro.is_some() || self.running.is_some() || self.custom_editor.is_some()
            || self.feedback.is_some() || self.whats_new.is_some() || self.view != View::Home || self.tab != 0 { return; }
        if self.show_pending_support(cx) { return; }
        if let Some(dialog) = self.pending_whats_new.take() {
            self.show_changes(dialog, cx);
        } else if self.pending_tour_step.is_some() {
            self.start_tour(cx);
        }
    }

    pub(crate) fn review_changes(&mut self, cx: &mut Context<Self>) {
        // Re-read with the current language, including after an in-app switch.
        let saved = load_notes(&self.paths.data_dir);
        let notice = release_notes::notice(CURRENT, saved.as_ref(), crate::i18n::code(), REPOSITORY);
        self.pending_whats_new = None;
        self.show_changes(Changelog::new(notice, false, 0), cx);
    }

    fn show_changes(&mut self, mut dialog: Changelog, cx: &mut Context<Self>) {
        // A deferred tour may have been prepared before a language change.
        if dialog.has_guide() { dialog.entries = entries(&dialog.notice); }
        if self.config.last_run_version != CURRENT {
            // Some beta profiles predate the tour flag. Commit both decisions
            // together, only once the update is actually visible.
            if dialog.has_guide() && release_notes::beta_upgrade(&self.config.last_run_version, CURRENT) {
                self.config.tour_done = true;
            }
            self.config.last_run_version = CURRENT.into();
            self.save_config();
        }
        self.vol_anim += 1;
        dialog.generation = self.vol_anim;
        self.whats_new = Some(dialog);
        cx.notify();
    }

    /// An external play command may arrive even while the modal owns input.
    pub(crate) fn defer_welcome_for_session(&mut self) {
        if let View::Tour { step } = self.view {
            // Only resume a first visit. A manual replay can always be
            // requested again from Welcome. Drop the tour's preview pane.
            self.pending_tour_step = (!self.config.tour_done).then_some(step);
            self.tab = 0;
            self.nav = Default::default();
        }
        if let Some(dialog) = self.whats_new.take() && dialog.automatic && !dialog.closing {
            self.pending_whats_new = Some(dialog);
        }
    }

    fn close_changes(&mut self, cx: &mut Context<Self>) {
        let Some(dialog) = self.whats_new.as_mut() else { return };
        if dialog.closing { return; }
        dialog.closing = true;
        let generation = dialog.generation;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(motion::MODAL_OUT)).await;
            let _ = this.update(cx, |c, cx| {
                if c.whats_new.as_ref().is_some_and(|d| d.generation == generation && d.closing) {
                    let dialog = c.whats_new.take().unwrap();
                    if dialog.automatic && c.pending_tour_step.is_some() && c.view == View::Home && c.running.is_none() {
                        c.start_tour(cx);
                    }
                    cx.notify();
                }
            });
        }).detach();
        cx.notify();
    }

    pub(crate) fn whats_new_press(&mut self, p: Pad, cx: &mut Context<Self>) -> bool {
        if self.view != View::Home { return false; }
        let Some(dialog) = self.whats_new.as_mut() else { return false };
        if dialog.closing { return true; }
        let page = dialog.page;
        match p {
            Pad::B | Pad::Menu => { self.sounds.play(Sound::Back); self.close_changes(cx); }
            Pad::A if page + 1 == dialog.pages() => { self.sounds.play(Sound::Confirm); self.close_changes(cx); }
            Pad::A | Pad::Right | Pad::Down | Pad::RB | Pad::Left | Pad::Up | Pad::LB => {
                let next = if matches!(p, Pad::Left | Pad::Up | Pad::LB) { page.saturating_sub(1) } else { page + 1 };
                if dialog.go_to(next) { self.sounds.play(Sound::Move); cx.notify(); }
            }
            Pad::X if dialog.has_guide() => {
                dialog.switch_layout();
                self.sounds.play(Sound::Tab);
                cx.notify();
            }
            Pad::Y if dialog.guided => {
                if let Some(stop) = dialog.entries[page].stop { self.visit_update_stop(stop, cx); }
            }
            // The summary keeps a link to the full release alongside the tour.
            Pad::X | Pad::Y if p == Pad::X || dialog.has_guide() => {
                let url = dialog.notice.url.clone();
                self.open_web_page(url, cx);
            }
            _ => {}
        }
        true
    }

    pub(crate) fn whats_new_view(&self, ui: &Ui, window: &gpui::Window, title_bar: f32, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        let dialog = self.whats_new.as_ref()?;
        if self.view != View::Home { return None; }
        let ui = &fit(ui, title_bar);
        let page = if motion::reduced() || cx.reduce_motion() { dialog.page as f32 } else { dialog.position() };
        if (page - dialog.page as f32).abs() > 0.0001 { window.request_animation_frame(); }
        let content = if dialog.guided { self.update_guide(ui, dialog, page, cx) } else { dialog.content(ui, page) };
        let footer = dialog.controls(ui, cx);
        let card = div().relative().flex_none().w(ui.u(art::WIDTH)).h(ui.u(HEIGHT)).rounded(ui.u(32.))
            .bg(linear_gradient(155., linear_color_stop(rgb(0x192633), 0.), linear_color_stop(rgb(0x111822), 1.)))
            .shadow(ui.raised(ui.lift_lg(), 0.2))
            .child(banner(ui, &dialog.notice.version, dialog.guided))
            .child(content.with_animation(if dialog.guided { "guide-body" } else { "summary-body" },
                motion::out(motion::SMALL), |el, t| el.opacity(t)))
            .child(footer);
        let closing = dialog.closing;
        let (name, duration) = if closing { ("changes-out", motion::MODAL_OUT) } else { ("changes-in", motion::MODAL_IN) };
        let travel = ui.u(motion::dist(if closing { 12. } else { 20. }));
        let modal = div().id("changelog").absolute().top_0().left_0().size_full().occlude()
            .on_mouse_down(gpui::MouseButton::Right, cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.whats_new_press(Pad::B, cx);
            }))
            .bg(color::shade(0.78)).pt(gpui::px(title_bar)).flex().items_center().justify_center()
            .child(card.with_animation((name, dialog.generation), motion::out(duration), move |el, t| {
                el.top(travel * if closing { t } else { 1. - t })
            }));
        Some(modal.with_animation((if closing { "shade-out" } else { "shade-in" }, dialog.generation),
            motion::out(duration), move |el, t| el.opacity(if closing { 1. - t } else { t })).into_any_element())
    }
}

/// The design normally follows width. Leave room for the native window strip
/// and fit the entire footer even in a very shallow ultrawide window.
fn fit(ui: &Ui, title_bar: f32) -> Ui {
    let height = (ui.design.height * ui.scale - title_bar).max(1.);
    Ui { scale: ui.scale.min(height / (HEIGHT + 86.)), ..*ui }
}

fn banner(ui: &Ui, version: &str, guided: bool) -> Div {
    let mut font = crate::i18n::ui_font();
    font.family = cm_ui::LAUNCHER_TITLE_FONT.into();
    font.weight = FontWeight::BOLD;
    div().relative().w_full().h(ui.u(art::HEIGHT)).rounded_t(ui.u(32.)).overflow_hidden()
        .bg(linear_gradient(90., linear_color_stop(rgb(0x10232d), 0.42), linear_color_stop(rgb(0x0a2939), 1.)))
        .child(canvas(|_, _, _| (), |bounds, _, window, _| art::paint(bounds, window))
            .absolute().top_0().left_0().size_full())
        .child(div().absolute().top_0().left(ui.u(120.)).w(ui.u(900.)).h_full()
            .bg(linear_gradient(90., linear_color_stop(rgb(0x10232d), 0.55),
                linear_color_stop(crate::intro::c(0x10232d, 0.), 0.94))))
        .child(div().absolute().left(ui.u(120.)).top(ui.u(44.)).h(ui.u(46.))
            .flex().items_center().gap(ui.u(19.)).text_size(ui.u(28.)).line_height(ui.u(38.)).font_weight(FontWeight::SEMIBOLD)
            .child("Console Mode")
            .child(div().w(ui.u(2.)).h(ui.u(23.)).bg(color::white(0.24)))
            .child(div().text_color(rgb(0x9df7d1)).child(version_label(version))))
        .child(div().absolute().left(ui.u(58.)).top(ui.u(99.)).font(font)
            .text_size(ui.u(if guided { 54. } else { 65. })).line_height(ui.u(84.))
            .child(if guided { t("Tour das novidades") } else { t("Novidades") }))
        .child(div().absolute().bottom_0().left_0().w_full().h(ui.u(2.)).bg(color::white(0.06)))
}

impl Changelog {
    fn content(&self, ui: &Ui, position: f32) -> Div {
        // Keep the plates and rules still. Only one page of text exists on
        // screen at any instant, including halfway through a reversal.
        let page = position.round() as usize;
        let offset = (page as f32 - position) * 2.;
        let opacity = (1. - offset.abs()).clamp(0., 1.);
        let rows = self.summary_rows(page);
        let height = ROW * PER_PAGE as f32 / rows.len().max(1) as f32;
        let lines = self.entries[rows].iter().enumerate().map(|(i, entry)| {
            let mut text = div().relative().left(ui.u(24. * offset)).opacity(opacity).flex_1().min_w_0().flex().flex_col().gap(ui.u(4.));
            if !entry.heading.is_empty() {
                text = text.child(div().text_size(ui.u(31.)).line_height(ui.u(39.)).font_weight(FontWeight::SEMIBOLD)
                    .child(entry.heading.clone()));
            }
            text = text.child(div().text_size(ui.u(26.)).line_height(ui.u(34.)).text_color(color::mute())
                .when(entry.heading.is_empty(), |el| el.line_clamp(4))
                .child(entry.body.clone()));
            let tint = entry.tint;
            div().relative().w_full().h(ui.u(height))
                .flex().items_center().gap(ui.u(30.))
                .when(i != 0, |row| row.child(div().absolute().top_0().left(ui.u(110.)).right_0().h(ui.u(1.5)).bg(color::white(0.10))))
                .child(div().size(ui.u(80.)).flex_shrink_0().rounded(ui.u(23.)).flex().items_center().justify_center()
                    .bg(linear_gradient(140., linear_color_stop(crate::intro::c(tint, 0.19), 0.),
                        linear_color_stop(crate::intro::c(tint, 0.055), 1.)))
                    .border(ui.u(1.5)).border_color(crate::intro::c(tint, 0.14))
                    .child(ui.icon(entry.icon, 43., rgb(tint).into()).opacity(opacity)))
                .child(text)
        });
        div().relative().w_full().px(ui.u(60.)).h(ui.u(ROW * PER_PAGE as f32)).mt(ui.u(12.)).mb(ui.u(10.))
            .overflow_hidden().children(lines)
    }

    fn controls(&self, ui: &Ui, cx: &mut Context<Console>) -> Div {
        let pages = self.pages();
        let last = self.page + 1 == pages;
        let go = |button| cx.listener(move |this, _: &gpui::ClickEvent, _, cx| { this.whats_new_press(button, cx); });
        let arrow = |forward: bool, disabled: bool| {
            let symbol = if forward { glyph::CHEVRON_RIGHT } else { glyph::CHEVRON_LEFT };
            div().id(if forward { "wn-right" } else { "wn-left" }).size(ui.u(58.)).rounded_full()
                .flex().items_center().justify_center().child(ui.icon(symbol, 35., color::ink()))
                .when(disabled, |el| el.opacity(0.26))
                .when(!disabled, |el| el.cursor_pointer().hover(|s| s.bg(color::white(0.1)))
                    .on_click(go(if forward { Pad::Right } else { Pad::Left })))
        };
        let close = div().id("wn-close").cursor_pointer().flex().items_center().gap(ui.u(12.))
            .px(ui.u(18.)).h(ui.u(64.)).rounded_full().hover(|s| s.bg(color::white(0.09)))
            .child(ui.pad_button(Glyph::Text("B"))).child(if self.guided { t("Pular") } else { t("Fechar") }).on_click(go(Pad::B));
        let secondary = if self.guided { t("Resumo") } else if self.has_guide() { t("Tour guiado") } else { "GitHub" };
        let controls = div().flex().items_center().gap(ui.u(10.)).child(close)
            .child(div().id("wn-layout").cursor_pointer().flex()
                .items_center().gap(ui.u(12.)).px(ui.u(18.)).h(ui.u(64.)).rounded_full()
                .hover(|s| s.bg(color::white(0.09))).child(ui.pad_button(Glyph::Text("X"))).child(secondary).on_click(go(Pad::X)));
        let primary = div().id("wn-continue").cursor_pointer().rounded_full().h(ui.u(68.)).min_w(ui.u(224.))
            .px(ui.u(30.)).flex().items_center().justify_center().gap(ui.u(14.))
            .bg(rgb(0x9df7d1)).hover(|s| s.bg(rgb(0xbaffdf))).active(|s| s.bg(rgb(0x80dcb8)))
            .text_color(rgb(0x102a27)).font_weight(FontWeight::SEMIBOLD)
            .child(div().size(ui.u(34.)).rounded_full().bg(rgb(0x14352e)).text_color(rgb(0xc2ffe6))
                .text_size(ui.u(18.)).line_height(ui.u(24.)).font_weight(FontWeight::BOLD).flex().items_center().justify_center().child("A"))
            .child(if last { t("Concluir") } else { t("Próximo") }).on_click(go(Pad::A));
        div().relative().w_full().h(ui.u(FOOTER)).flex().items_center().justify_between()
            .pl(ui.u(42.)).pr(ui.u(60.)).border_t(ui.u(1.5)).border_color(color::white(0.09))
            .text_size(ui.u(26.)).line_height(ui.u(34.)).font_weight(FontWeight::MEDIUM)
            .child(controls)
            .when(pages > 1, |el| el.child(div().absolute().left(ui.u((art::WIDTH - 260.) / 2.)).w(ui.u(260.)).h_full()
                .flex().items_center().justify_center().gap(ui.u(10.))
                .child(arrow(false, self.page == 0))
                .child(div().flex().items_center().gap(ui.u(12.)).text_color(color::mute())
                    .child(div().text_color(color::ink()).font_weight(FontWeight::BOLD).child((self.page + 1).to_string()))
                    .child(div().text_color(color::dim()).child("/")).child(pages.to_string()))
                .child(arrow(true, last))))
            .child(div().flex().items_center().gap(ui.u(20.))
                .when(!self.guided && self.has_guide(), |el| el.child(div().id("wn-github")
                    .cursor_pointer().flex().items_center().gap(ui.u(12.)).px(ui.u(18.)).h(ui.u(64.)).rounded_full()
                    .hover(|s| s.bg(color::white(0.09))).child(ui.pad_button(Glyph::Text("Y")))
                    .child("GitHub").on_click(go(Pad::Y))))
                .child(primary))
    }
}

#[cfg(test)]
pub(crate) fn check_localized_changes() {
    let language = crate::i18n::code();
    let notice = release_notes::notice(BETA_5, None, language, REPOSITORY);
    let items = entries(&notice);
    assert_eq!(items.len(), 7, "{language}");
    for item in items {
        assert!(!item.heading.is_empty() && !item.body.is_empty(), "{language}");
        assert!(item.body.chars().count() <= 140, "{language}: {}", item.body);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_legacy_import_without_a_recorded_version_counts_as_an_update_only_once() {
        let show = |last: &str, source: &str| {
            release_notes::decide(previous_version(last, source), BETA_5, None, "en-US", REPOSITORY).0.is_some()
        };
        assert!(!show("", ""));
        assert!(show("", "1.7"));
        assert!(show("1.7.1", "1.7"));
        assert!(show("2.0.0-beta.4", ""));
        assert!(!show(BETA_5, "1.7"));
        assert!(!show("2.0.0-beta.6", ""));
        assert!(!show("2.0.0", ""));
    }

    #[test]
    fn review_keeps_only_readable_matching_notes_and_does_not_consume_them() {
        use std::{fs, time::{SystemTime, UNIX_EPOCH}};
        let id = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let dir = std::env::temp_dir().join(format!("cm2-notes-{}-{id}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let file = dir.join(release_notes::FILE);
        assert!(load_notes(&dir).is_none());
        for invalid in [String::from("{"), String::from(r#"{"version":"0.1.0","notes":"stale"}"#), " ".repeat(512 * 1024 + 1)] {
            fs::write(&file, invalid).unwrap();
            assert!(load_notes(&dir).is_none());
        }
        let notes = Saved { version: CURRENT.into(), notes: "- Item".into(), page_url: "file:///C:/temp".into() };
        fs::write(&file, format!("\u{feff}{}", serde_json::to_string(&notes).unwrap())).unwrap();
        for _ in 0..2 {
            let saved = load_notes(&dir).unwrap();
            assert_eq!(saved, notes);
            let note = release_notes::notice(CURRENT, Some(&saved), "en-US", REPOSITORY);
            assert_eq!(note.url, release_notes::release_url(REPOSITORY, CURRENT));
        }
        fs::remove_file(file).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn previous_betas_get_the_seven_stops_while_other_updates_keep_the_summary() {
        let notice = release_notes::notice(BETA_5, None, "pt-BR", REPOSITORY);
        for previous in ["2.0.0-beta.1", "2.0.0-beta.2", "2.0.0-beta.3", "2.0.0-beta.4"] {
            let dialog = Changelog::for_update(notice.clone(), previous);
            assert!(dialog.guided && dialog.automatic);
            assert_eq!((dialog.page, dialog.pages()), (0, 7));
            assert_eq!(dialog.entries.iter().filter_map(|e| e.stop).collect::<Vec<_>>(),
                [Stop::Language, Stop::Feedback, Stop::Window, Stop::Steam, Stop::Launcher, Stop::Displays, Stop::Updates]);
        }
        for previous in ["1.7.1", "2.0.0-alpha.2"] {
            let dialog = Changelog::for_update(notice.clone(), previous);
            assert!(!dialog.guided);
            assert_eq!(dialog.pages(), 3);
        }
        let future = release_notes::notice("97.1.0-beta.2", None, "pt-BR", REPOSITORY);
        let mut dialog = Changelog::for_update(future, "97.1.0-beta.1");
        dialog.switch_layout();
        assert!(!dialog.guided && !dialog.has_guide());
    }

    #[test]
    fn switching_to_the_summary_and_back_respects_the_selected_stop_and_page() {
        let notice = release_notes::notice(BETA_5, None, "pt-BR", REPOSITORY);
        let mut dialog = Changelog::new(notice, false, 0);
        dialog.switch_layout();
        assert!(dialog.guided && !dialog.automatic);
        assert!(dialog.go_to(4));
        dialog.switch_layout();
        assert_eq!((dialog.page, dialog.pages(), dialog.position()), (1, 3, 1.));
        dialog.switch_layout();
        assert_eq!((dialog.page, dialog.pages(), dialog.position()), (4, 7, 4.));
        dialog.switch_layout();
        assert!(dialog.go_to(0));
        dialog.switch_layout();
        assert_eq!(dialog.page, 0);
        assert!(!dialog.go_to(7));
        dialog.closing = true;
        dialog.switch_layout();
        assert!(dialog.guided && !dialog.go_to(1));
    }

    #[test]
    fn every_tour_stop_returns_to_the_same_highlight_in_the_balanced_summary() {
        let notice = release_notes::notice(BETA_5, None, "pt-BR", REPOSITORY);
        let mut dialog = Changelog::for_update(notice, "2.0.0-beta.4");
        assert_eq!([dialog.summary_rows(0), dialog.summary_rows(1), dialog.summary_rows(2)], [0..3, 3..5, 5..7]);
        for i in 0..dialog.entries.len() {
            dialog.go_to(i);
            dialog.switch_layout();
            assert!(dialog.summary_rows(dialog.page).contains(&i));
            dialog.switch_layout();
            assert_eq!(dialog.page, i);
        }
    }

    #[test]
    fn paging_and_immediate_reversal_stay_inside_the_dialog() {
        let note = release_notes::notice(BETA_5, None, "en-US", REPOSITORY);
        let mut dialog = Changelog::new(note.clone(), true, 23);
        assert_eq!((dialog.pages(), dialog.page), (3, 0));
        assert!(!dialog.go_to(0));
        assert!(!dialog.go_to(3));
        for _ in 0..6 {
            assert!(dialog.go_to(1));
            assert!(!dialog.go_to(1));
            assert!(dialog.go_to(0));
            assert!((0.0..=1.0).contains(&dialog.from));
        }
        dialog.closing = true;
        assert!(!dialog.go_to(1));
        let replay = Changelog::new(note, false, 24);
        assert_eq!((replay.page, replay.position()), (0, 0.));
        assert!(!replay.automatic && !replay.closing);
    }

    #[test]
    fn uncurated_releases_can_page_through_their_own_notes() {
        let mut note = release_notes::notice("98.7.6", None, "en-US", REPOSITORY);
        assert_eq!(Changelog::new(note.clone(), false, 0).pages(), 1);
        note.items = (1..=7).map(|n| format!("Change {n}")).collect();
        let dialog = Changelog::new(note, false, 0);
        assert_eq!(dialog.pages(), 3);
        assert_eq!(dialog.entries.last().unwrap().body.as_str(), "Change 7");
        assert_eq!(version_label("2.0.1"), "2.0.1");
        assert!(version_label("2.0.1-beta.3").starts_with("2.0.1 "));
    }

    #[test]
    fn the_banner_and_footer_fit_while_the_modal_is_moving() {
        for (w, h) in [(1280., 720.), (960., 540.), (3440., 1440.), (1600., 450.), (420., 230.), (800., 1200.)] {
            let viewport = Ui::for_viewport(gpui::size(gpui::px(w), gpui::px(h)));
            for bar in [0., 28.] {
                let scale = fit(&viewport, bar).scale;
                assert!(scale > 0. && scale * art::WIDTH <= w);
                assert!(bar + scale * (HEIGHT + 40.) <= h);
            }
        }
    }
}
