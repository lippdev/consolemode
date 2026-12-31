//! The system browser owns sign-in and final submission. This screen never posts
//! an issue or asks for credentials. Consent applies to one draft at a time.
use std::{fs::File, io::{Read, Seek, SeekFrom}, path::Path, sync::Arc};

use cm_core::{feedback as public, update::REPOSITORY};
use cm_ui::{Glyph, Ui, color, glyph, motion};
use unicode_segmentation::UnicodeSegmentation;
use gpui::{AnimationExt, Context, FontWeight, div, prelude::*};

use crate::{feedback_text::{Editor, LIMIT, copy_text}, home::Console, i18n::{n, t, tf}, input::Pad, settings::focusable, sound::Sound};

/// A handle only. The core validates it and builds the HTTPS URL.
pub(crate) const KO_FI_HANDLE: &str = "lippdev";

pub fn donation_url() -> Option<String> { public::ko_fi_url(KO_FI_HANDLE) }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind { Problem, Suggestion }

impl Kind {
    fn label(self) -> &'static str {
        match self {
            Self::Problem => t("Relatar um problema"),
            Self::Suggestion => t("Sugerir uma melhoria"),
        }
    }

    fn prompt(self) -> &'static str {
        match self {
            Self::Problem => t("O que aconteceu?"),
            Self::Suggestion => t("O que você gostaria de melhorar?"),
        }
    }

    fn questions(self, message: &str) -> String {
        let follow_up = match self {
            Self::Problem => format!("**{}**\n\n\n**{}**", t("Como reproduzir o problema?"), t("O que você esperava que acontecesse?")),
            Self::Suggestion => format!("**{}**", t("Como essa mudança ajudaria você?")),
        };
        format!("**{}**\n\n{message}\n\n{follow_up}", self.prompt())
    }
}

// These are complete reports on their own for people using only a controller.
// "Other" instead focuses the editor and requires a description.
const ISSUES: &[&str] = &[
    n("O jogo ou iniciador não abre"),
    n("O jogo abre na tela errada"),
    n("A tela fica preta ou sem sinal"),
    n("As telas não voltam ao encerrar a sessão"),
    n("O áudio sai no dispositivo errado"),
    n("O controle não responde"),
    n("O menu da sessão não abre"),
    n("Meus jogos não aparecem no Início"),
    n("O app trava ou fecha sozinho"),
    n("A atualização falha"),
    n("A TV não liga ou não muda de entrada"),
    n("Um texto aparece cortado ou incorreto"),
];

enum Log {
    Off,
    Reading(Arc<()>),
    Ready(Vec<String>),
    Empty,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Focus { Issue, Message, Events, Submit }

struct Delivery {
    url: String,
    copy_message: bool,
}

struct SubmittedDraft {
    issue: Option<usize>,
    text: String,
    details: String,
}

pub(crate) struct Draft {
    kind: Kind,
    submitted: Option<SubmittedDraft>,
    environment: String,
    log: Log,
    focus: Focus,
    issue: Option<usize>,
    picker: Option<usize>,
    scroll: gpui::ScrollHandle,
    editor: Editor,
}

impl Draft {
    fn new(kind: Kind, windows: &str) -> Self {
        Self { kind, submitted: None, environment: public::environment(env!("CARGO_PKG_VERSION"), windows, crate::i18n::code()),
            log: Log::Off, focus: if kind == Kind::Problem { Focus::Issue } else { Focus::Message },
            issue: None, picker: None, scroll: Default::default(), editor: Editor::default() }
    }

    fn details(&self) -> String {
        match (self.kind, &self.log) {
            (Kind::Problem, Log::Ready(events)) => format!("{}\n{}", self.environment, events.join("\n")),
            _ => self.environment.clone(),
        }
    }

    fn preset(&self) -> Option<&'static str> {
        self.issue.filter(|_| self.kind == Kind::Problem).and_then(|k| ISSUES.get(k)).map(|src| t(src))
    }

    fn begin_handoff(&mut self) {
        self.submitted = Some(SubmittedDraft {
            issue: self.issue, text: self.editor.text().to_owned(), details: self.details(),
        });
    }

    /// Only dismiss the exact draft that was opened. A new draft has no
    /// submission, and two different long messages can have the same URL.
    fn finish_handoff(&mut self, opened: bool) -> bool {
        let Some(sent) = self.submitted.take() else { return false };
        opened && !self.editor.composing() && self.issue == sent.issue
            && self.editor.text() == sent.text && self.details() == sent.details
    }

    fn delivery(&self) -> Option<Delivery> {
        if self.editor.composing() || matches!(self.log, Log::Reading(_)) { return None; }
        let preset = self.preset();
        let text = self.editor.text().trim();
        if preset.is_none() && !text.chars().any(|c| !c.is_whitespace() && !matches!(c, '\u{200b}'..='\u{200f}' | '\u{feff}')) {
            return None;
        }
        let details = self.details();
        let compose = |label: &str, message: &str| {
            let title = format!("[{}] {label}", env!("CARGO_PKG_VERSION"));
            let body = match (preset, message.is_empty()) {
                (Some(issue), false) => format!("{issue}\n\n{message}"),
                (Some(issue), true) => issue.to_string(),
                (None, _) => message.to_string(),
            };
            public::draft_url(&title, &self.kind.questions(&body), &details)
        };
        let summary = text.lines().next().unwrap_or("").graphemes(true).take(64).collect::<String>();
        let label = preset.unwrap_or(self.kind.label());
        if let Some(url) = compose(preset.unwrap_or(&summary), text)
            .or_else(|| if preset.is_none() { compose(label, text) } else { None }) {
            return Some(Delivery { url, copy_message: false });
        }
        // Never drop an event, truncate the message, or write to the clipboard
        // while typing. The user explicitly chooses "Copy and continue".
        let url = compose(label, t("Cole sua mensagem aqui."))?;
        Some(Delivery { url, copy_message: true })
    }

    fn choose(&mut self, index: usize) {
        self.picker = None;
        self.issue = Some(index.min(ISSUES.len()));
        self.focus = if self.preset().is_some() { Focus::Submit } else { Focus::Message };
    }

    fn move_focus(&mut self, forward: bool, wrap: bool) {
        if let Some(selected) = self.picker {
            let count = ISSUES.len() + 1;
            let next = (selected + if forward { 1 } else { count - 1 }) % count;
            self.picker = Some(next);
            self.scroll.scroll_to_item(next);
            return;
        }
        let order: &[Focus] = match self.kind {
            Kind::Problem => &[Focus::Issue, Focus::Message, Focus::Events, Focus::Submit],
            Kind::Suggestion => &[Focus::Message, Focus::Submit],
        };
        let i = order.iter().position(|&f| f == self.focus).unwrap_or(0);
        let next = if forward { i + 1 } else { i.wrapping_sub(1) };
        if let Some(&focus) = order.get(next) { self.focus = focus; }
        else if wrap { self.focus = if forward { order[0] } else { Focus::Submit }; }
    }

    fn finish_log(&mut self, ticket: &Arc<()>, events: Vec<String>) {
        // Turning the switch off or closing and reopening a draft invalidates this read.
        if matches!(&self.log, Log::Reading(active) if Arc::ptr_eq(active, ticket)) {
            self.log = if events.is_empty() { Log::Empty } else { Log::Ready(events) };
        }
    }
}

fn read_events(path: &Path) -> Vec<String> {
    const LIMIT: u64 = 64 * 1024;
    let read = || -> std::io::Result<Vec<String>> {
        let mut file = File::open(path)?;
        let offset = file.metadata()?.len().saturating_sub(LIMIT);
        file.seek(SeekFrom::Start(offset))?;
        let mut data = Vec::new();
        file.take(LIMIT).read_to_end(&mut data)?;
        let log = String::from_utf8_lossy(&data);
        let complete = if offset == 0 { &*log } else { log.split_once('\n').map_or("", |(_, remaining)| remaining) };
        Ok(public::recent_events(complete))
    };
    read().unwrap_or_default()
}

/// The main layout scales with width. Reserve space for the window controls
/// and the full preview on very wide displays or short, resized windows.
fn dialog_ui(ui: &Ui) -> Ui {
    let height = ui.design.height * ui.scale;
    let scale = ui.scale.min((height - 32.).max(1.) / 875.);
    Ui { scale, ..*ui }
}

impl Console {
    pub(crate) fn open_support(&mut self, donate: bool, cx: &mut Context<Self>) {
        let url = if donate { donation_url() } else { Some(format!("https://github.com/{REPOSITORY}")) };
        if let Some(url) = url { return self.open_web_page(url, cx); }
        self.show_toast(t("Não foi possível abrir o navegador. Verifique o navegador padrão do Windows."), cx);
    }

    pub(crate) fn open_feedback(&mut self, kind: Kind, cx: &mut Context<Self>) {
        self.feedback = Some(Draft::new(kind, &cm_platform::describe_windows()));
        self.vol_anim += 1;
        cx.notify();
    }

    fn toggle_events(&mut self, cx: &mut Context<Self>) {
        let Some(draft) = self.feedback.as_mut() else { return };
        if draft.kind != Kind::Problem { return; }
        if matches!(draft.log, Log::Ready(_) | Log::Reading(_)) {
            draft.log = Log::Off;
        } else {
            let ticket = Arc::new(());
            draft.log = Log::Reading(ticket.clone());
            let path = self.paths.data_dir.join("consolemode2.log");
            cx.spawn(async move |this, cx| {
                let events = cx.background_executor().spawn(async move { read_events(&path) }).await;
                let _ = this.update(cx, |c, cx| {
                    if let Some(draft) = &mut c.feedback {
                        draft.finish_log(&ticket, events);
                        cx.notify();
                    }
                });
            }).detach();
        }
        cx.notify();
    }

    pub(crate) fn message(&self) -> Option<&Editor> {
        let draft = self.feedback.as_ref()?;
        (draft.focus == Focus::Message).then_some(&draft.editor)
    }

    pub(crate) fn active_message(&mut self) -> Option<&mut Editor> {
        let draft = self.feedback.as_mut()?;
        (draft.focus == Focus::Message).then_some(&mut draft.editor)
    }

    pub(crate) fn focus_message(&mut self) -> Option<&mut Editor> {
        let draft = self.feedback.as_mut()?;
        draft.picker = None;
        draft.focus = Focus::Message;
        Some(&mut draft.editor)
    }

    pub(crate) fn feedback_key(&mut self, e: &gpui::KeyDownEvent, window: &mut gpui::Window, cx: &mut Context<Self>) -> bool {
        if let Some(editor) = self.active_message() && editor.key(e, cx) {
            window.notify_text_input_changed(self.focus_handle());
            cx.notify();
            return true;
        }
        if e.keystroke.key == "tab" && let Some(draft) = &mut self.feedback {
            draft.move_focus(!e.keystroke.modifiers.shift, true);
            cx.notify();
            return true;
        }
        false
    }

    fn toggle_picker(&mut self, cx: &mut Context<Self>) {
        let Some(draft) = &mut self.feedback else { return };
        if draft.editor.composing() { return; }
        draft.focus = Focus::Issue;
        if draft.picker.take().is_none() {
            let index = draft.issue.unwrap_or(0);
            draft.picker = Some(index);
            draft.scroll.scroll_to_item(index);
        }
        cx.notify();
    }

    fn continue_feedback(&mut self, cx: &mut Context<Self>) {
        if self.opening_browser { return; }
        let Some(draft) = &mut self.feedback else { return };
        let Some(delivery) = draft.delivery() else { return };
        if delivery.copy_message && std::env::var_os("CM2_NO_OPEN").is_none() && !copy_text(draft.editor.text(), cx) {
            return self.show_toast(t("Não foi possível copiar sua mensagem. O texto continua aqui. Tente de novo."), cx);
        }
        draft.begin_handoff();
        self.sounds.play(Sound::Confirm);
        self.open_browser(delivery.url, cx, |c, opened, _| {
            if c.feedback.as_mut().is_some_and(|draft| draft.finish_handoff(opened)) {
                c.feedback = None;
            }
        });
    }

    pub(crate) fn feedback_press(&mut self, button: Pad, cx: &mut Context<Self>) {
        let Some(draft) = self.feedback.as_mut() else { return };
        if draft.editor.composing() { return; }
        match button {
            Pad::Up | Pad::Left => draft.move_focus(false, false),
            Pad::Down | Pad::Right => draft.move_focus(true, false),
            Pad::B if draft.picker.is_some() => draft.picker = None,
            Pad::B => {
                self.feedback = None;
                self.sounds.play(Sound::Back);
            }
            Pad::X if draft.kind == Kind::Problem && draft.picker.is_none() => return self.toggle_events(cx),
            Pad::A => match draft.focus {
                Focus::Issue => {
                    if let Some(index) = draft.picker { draft.choose(index); }
                    else { return self.toggle_picker(cx); }
                }
                Focus::Message => draft.move_focus(true, false),
                Focus::Events => return self.toggle_events(cx),
                Focus::Submit => return self.continue_feedback(cx),
            },
            _ => return,
        }
        cx.notify();
    }

    fn issue_picker(&self, draft: &Draft, ui: &Ui, cx: &mut Context<Self>) -> gpui::AnyElement {
        let mut button = focusable(ui, div().id("feedback-issue"), draft.focus == Focus::Issue)
            .relative().bg(color::white(0.07)).px(ui.u(18.)).py(ui.u(14.)).flex().items_center().gap(ui.u(12.))
            .child(div().flex_1().child(draft.preset().unwrap_or_else(|| if draft.issue.is_some() { t("Outro problema") } else { t("Escolher um problema") })))
            .child(ui.icon(if draft.picker.is_some() { glyph::EXPAND_LESS } else { glyph::EXPAND_MORE }, 34., color::ink()))
            .when(draft.picker.is_none(), |el| el.on_mouse_down(gpui::MouseButton::Left,
                cx.listener(|this, _, _, cx| this.toggle_picker(cx))));
        if let Some(selected) = draft.picker {
            let items = ISSUES.iter().map(|s| t(s)).chain([t("Outro problema")]).enumerate().map(|(k, label)| {
                let focused = k == selected;
                let ink = if focused { color::button_ink() } else { color::ink() };
                div().id(("feedback-issue-option", k)).flex_shrink_0().flex().items_center().gap(ui.u(10.))
                    .px(ui.u(14.)).py(ui.u(10.)).rounded(ui.u(10.)).cursor_pointer().text_color(ink)
                    .when(focused, |el| el.bg(ui.focus_fill(1., 0.88)))
                    .when(!focused, |el| el.hover(|s| s.bg(color::white(0.1))))
                    .child(div().w(ui.u(30.)).flex_shrink_0().children((draft.issue == Some(k)).then(|| ui.icon(glyph::CHECK, 24., ink))))
                    .child(div().flex_1().child(label))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(draft) = &mut this.feedback { draft.choose(k); }
                        cx.notify();
                    }))
            }).collect::<Vec<_>>();
            let entries = div().id("feedback-issues-scroll").flex_1().min_h_0().mr(ui.u(10.)).overflow_y_scroll()
                .track_scroll(&draft.scroll).flex().flex_col().gap(ui.u(2.)).children(items);
            let scroll = draft.scroll.clone();
            let bar = gpui::canvas(|_, _, _| (), move |bounds, _, window, _| {
                let max = scroll.max_offset().y;
                if max <= gpui::px(0.) { return; }
                let h = bounds.size.height;
                let thumb = h * (h / (h + max));
                let y = bounds.top() + (h - thumb) * (-scroll.offset().y / max).clamp(0., 1.);
                let rect = gpui::Bounds::new(gpui::point(bounds.left(), y), gpui::size(bounds.size.width, thumb));
                window.paint_quad(gpui::fill(rect, color::white(0.38)));
            }).absolute().top(ui.u(10.)).bottom(ui.u(10.)).right(ui.u(7.)).w(ui.u(5.));
            let menu = div().id("feedback-issues").occlude().relative().w(ui.u(826.)).h(ui.u(394.))
                .p(ui.u(8.)).rounded(ui.u(16.)).bg(color::panel_solid())
                .border(ui.u(1.)).border_color(color::white(0.18)).shadow(ui.raised(ui.lift_lg(), 0.14))
                .text_size(ui.u(24.)).line_height(ui.u(32.)).flex().flex_col()
                .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                    if let Some(draft) = &mut this.feedback { draft.picker = None; }
                    cx.notify();
                })).child(entries).child(bar);
            button = button.child(div().absolute().left(ui.u(-3.)).bottom(ui.u(-9.)).size_0()
                .child(gpui::deferred(gpui::anchored().anchor(gpui::Anchor::TopLeft)
                    .snap_to_window_with_margin(gpui::Edges::all(ui.u(18.))).child(menu)).with_priority(2)));
        }
        button.into_any_element()
    }

    pub(crate) fn feedback_view(&self, ui: &Ui, cx: &mut Context<Self>) -> gpui::AnyElement {
        let Some(draft) = &self.feedback else { return div().into_any_element() };
        let ui = &dialog_ui(ui);
        let problem = draft.kind == Kind::Problem;
        let delivery = draft.delivery();
        let copy = delivery.as_ref().is_some_and(|d| d.copy_message);
        let placeholder = match (draft.kind, draft.issue) {
            (Kind::Suggestion, _) => t("Conte o que gostaria de fazer no Console Mode."),
            (Kind::Problem, None) => t("Escolha um problema ou escreva uma descrição."),
            (Kind::Problem, Some(i)) if i < ISSUES.len() => t("Se quiser, conte quando isso aconteceu e o que você tentou fazer."),
            _ => t("Descreva o que aconteceu e o que você esperava."),
        };
        let mut form = div().flex().flex_col().gap(ui.u(16.)).flex_1().min_w_0();
        if problem { form = form.child(self.issue_picker(draft, ui, cx)); }
        if draft.picker.is_none() {
            form = form.child(div().flex().items_center().justify_between().gap(ui.u(12.))
                .child(div().flex_1().font_weight(FontWeight::SEMIBOLD).child(draft.kind.prompt()))
                .child(div().text_color(color::mute()).text_size(ui.u(21.)).child(format!("{} / {LIMIT}", draft.editor.count()))))
                .child(div().flex_1().min_h_0()
                    .child(draft.editor.view(draft.focus == Focus::Message, placeholder, ui, self.focus_handle().clone(), cx)));
        }
        let mut side = div().w(ui.u(550.)).flex_shrink_0().flex().flex_col().gap(ui.u(12.));
        if problem {
            let caption = match draft.log {
                Log::Reading(_) => t("Lendo os eventos recentes…"),
                Log::Empty => t("Nenhum evento disponível. O relato seguirá sem registros."),
                _ => t("Até 5 eventos do app, sem caminhos, links ou nomes de dispositivos."),
            };
            side = side.child(focusable(ui, div().id("feedback-log"), draft.focus == Focus::Events)
                .flex().items_center().gap(ui.u(16.)).px(ui.u(16.)).py(ui.u(10.))
                .child(div().flex_1().min_w_0()
                    .child(div().font_weight(FontWeight::SEMIBOLD).child(t("Incluir eventos recentes")))
                    .child(div().text_color(color::mute()).text_size(ui.u(22.)).line_height(ui.u(30.)).child(caption)))
                .child(ui.toggle(matches!(draft.log, Log::Ready(_) | Log::Reading(_))))
                .on_click(cx.listener(|this, _, _, cx| this.toggle_events(cx))));
        }
        let mut preview = div().flex_1().px(ui.u(20.)).py(ui.u(14.)).rounded(ui.u(14.)).bg(color::black(0.24))
            .text_color(color::mute()).text_size(ui.u(22.)).line_height(ui.u(30.))
            .child(div().mb(ui.u(7.)).font_weight(FontWeight::SEMIBOLD).text_color(color::accent()).child(t("Dados incluídos no rascunho")));
        for line in draft.details().lines() { preview = preview.child(div().child(line.to_owned())); }
        side = side.child(preview);
        let action_label = if draft.submitted.is_some() {
            ui.lifted(tf("Abrindo {0}", &[&"GitHub"]))
        } else {
            let label = if copy { t("Copiar texto e continuar") } else { t("Continuar no GitHub") };
            ui.hint(Glyph::Text("A"), label, None)
        };
        let mut action = focusable(ui, div().id("feedback-open"), draft.focus == Focus::Submit)
            .px(ui.u(24.)).py(ui.u(14.)).child(action_label);
        if delivery.is_some() && !self.opening_browser {
            action = action.on_click(cx.listener(|this, _, _, cx| this.continue_feedback(cx)));
        } else {
            action = action.opacity(0.45).cursor(gpui::CursorStyle::Arrow);
        }
        let close = div().id("feedback-cancel").cursor_pointer().px(ui.u(18.)).py(ui.u(14.)).rounded(ui.u(18.))
            .hover(|s| s.bg(color::white(0.09))).child(ui.hint(Glyph::Text("B"), t("Cancelar"), None))
            .on_click(cx.listener(|this, _, _, cx| this.feedback_press(Pad::B, cx)));
        let note = if draft.editor.rejected { tf("Limite de {0} caracteres.", &[&LIMIT]) }
            else if copy { t("O texto é longo para o link. Copie e cole sua mensagem no GitHub.").to_owned() }
            else { String::new() };
        let card = div().relative().w(ui.u(1490.)).max_w_full().p(ui.u(40.)).rounded(ui.u(26.))
            .bg(color::panel_solid()).border(ui.u(1.)).border_color(color::white(0.12)).shadow(ui.raised(ui.lift_lg(), 0.18))
            .flex().flex_col().gap(ui.u(20.)).text_size(ui.u(25.)).line_height(ui.u(34.))
            .child(div().flex().items_center().gap(ui.u(18.)).text_size(ui.u(40.)).line_height(ui.u(52.)).font_weight(FontWeight::BOLD)
                .child(ui.icon(glyph::FEEDBACK, 42., color::accent())).child(draft.kind.label()))
            .child(div().text_color(color::mute()).child(t("Você pode revisar e editar o rascunho no GitHub. Depois de publicado, ele fica visível para todos.")))
            .child(div().flex().gap(ui.u(32.)).h(ui.u(if problem { 466. } else { 310. })).child(form).child(side))
            .child(div().flex().items_center().gap(ui.u(20.)).child(close)
                .child(div().flex_1().text_color(color::accent()).text_size(ui.u(22.)).line_height(ui.u(29.)).child(note))
                .child(action));
        let shift = ui.u(motion::dist(15.));
        div().id("feedback").absolute().top_0().left_0().size_full().flex().items_center().justify_center()
            .bg(color::shade(0.6)).occlude()
            .child(card.with_animation(("feedback", self.vol_anim), motion::out(motion::SMALL),
                move |el, progress| el.opacity(progress).top(shift * (1. - progress))))
            .into_any_element()
    }
}

#[cfg(test)]
pub(crate) fn check_localized_drafts() {
    for kind in [Kind::Problem, Kind::Suggestion] {
        let mut draft = Draft::new(kind, "Windows 11 (build 26100.12345, x86_64)");
        assert!(draft.delivery().is_none());
        draft.log = Log::Ready(vec!["23:59  display.restore_failed".to_owned(); public::RECENT_EVENTS]);
        assert!(draft.delivery().is_none(), "logs alone are never a report");
        for i in 0..=ISSUES.len() {
            if i < ISSUES.len() && kind == Kind::Problem {
                draft.choose(i);
            } else {
                draft.issue = None;
                draft.editor.insert("🎮");
            }
            let delivery = draft.delivery().expect("the localized draft must fit the browser URL budget");
            if let Some(preset) = draft.preset() {
                let expected = public::draft_url(
                    &format!("[{}] {preset}", env!("CARGO_PKG_VERSION")),
                    &kind.questions(preset),
                    &draft.details(),
                ).unwrap();
                assert_eq!(delivery.url, expected);
            }
            assert!(!delivery.copy_message);
            assert!(delivery.url.len() <= public::MAX_URL_BYTES);
            let expected = if kind == Kind::Problem { public::RECENT_EVENTS } else { 0 };
            assert_eq!(delivery.url.matches("display.restore_failed").count(), expected);
        }
        draft.editor.insert(&"漢".repeat(1000));
        let delivery = draft.delivery().expect("localized fallback");
        assert!(delivery.copy_message);
        assert!(delivery.url.len() <= public::MAX_URL_BYTES);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn browser_completion_only_closes_the_unchanged_original_draft() {
        let mut draft = Draft::new(Kind::Problem, "Windows");
        draft.choose(0);
        draft.begin_handoff();
        assert!(!draft.finish_handoff(false));
        assert!(draft.submitted.is_none());
        assert!(draft.delivery().is_some());
        draft.begin_handoff();
        draft.choose(1);
        assert!(!draft.finish_handoff(true));
        draft.begin_handoff();
        draft.log = Log::Ready(vec!["09:00  ui.ready".into()]);
        assert!(!draft.finish_handoff(true));
        draft.begin_handoff();
        assert!(draft.finish_handoff(true));
        assert!(!draft.finish_handoff(true));
        let mut other = Draft::new(Kind::Problem, "Windows");
        other.choose(1);
        assert!(!other.finish_handoff(true));
    }

    #[test]
    fn editing_a_copied_message_while_the_browser_starts_preserves_the_new_text() {
        let mut draft = Draft::new(Kind::Suggestion, "Windows");
        draft.editor.insert(&"起動".repeat(450));
        let delivery = draft.delivery().unwrap();
        assert!(delivery.copy_message);
        draft.begin_handoff();
        draft.editor.insert("追記");
        assert_eq!(delivery.url, draft.delivery().unwrap().url);
        assert!(!draft.finish_handoff(true));
        assert!(draft.editor.text().ends_with("追記"));
    }

    #[test]
    fn support_offers_the_creators_ko_fi_alongside_the_github_star() {
        assert_eq!(donation_url().as_deref(), Some("https://ko-fi.com/lippdev"));
        let categories = crate::settings::system();
        let support = categories.iter().flat_map(|category| &category.sections)
            .find(|section| section.title == "Apoie o projeto").unwrap();
        for title in ["Dar uma estrela no GitHub", "Apoiar pelo Ko-fi"] {
            assert!(support.rows.iter().any(|row| row.title == title && row.value.is_interactive()), "{title}");
        }
    }

    #[test]
    fn feedback_fits_short_windows_without_shrinking_standard_displays() {
        for (width, height) in [(1280., 720.), (1600., 450.), (3440., 1440.), (5120., 1440.)] {
            let ui = Ui::for_viewport(gpui::size(gpui::px(width), gpui::px(height)));
            let dialog = dialog_ui(&ui);
            assert!(dialog.scale * 875. + 32. <= height + 0.01);
            if width == 1280. { assert_eq!(dialog.scale, ui.scale); }
        }
    }

    #[test]
    fn only_the_active_opt_in_can_attach_events() {
        let mut draft = Draft::new(Kind::Problem, "Windows 11 (build 26100.42, x86_64)");
        draft.choose(1);
        let first = Arc::new(());
        let active = Arc::new(());
        let events = vec!["13:45  hdr.enable_failed".to_string()];
        assert!(!draft.delivery().unwrap().url.contains("hdr.enable_failed"));
        draft.log = Log::Reading(active.clone());
        draft.finish_log(&first, events.clone());
        assert!(draft.delivery().is_none());
        draft.finish_log(&active, events.clone());
        assert!(draft.delivery().unwrap().url.contains("hdr.enable_failed"));
        draft.log = Log::Off;
        draft.finish_log(&active, events);
        assert!(!draft.delivery().unwrap().url.contains("hdr.enable_failed"));
    }

    #[test]
    fn missing_events_leave_an_editable_report_and_reopening_starts_clean() {
        let mut report = Draft::new(Kind::Problem, "Windows");
        let pending = Arc::new(());
        report.editor.insert("Test");
        report.log = Log::Reading(pending.clone());
        report.finish_log(&pending, Vec::new());
        assert!(matches!(report.log, Log::Empty));
        assert!(report.delivery().is_some());
        let mut reopened = Draft::new(Kind::Problem, "Windows");
        reopened.finish_log(&pending, vec!["00:01  ui.ready".to_owned()]);
        assert!(matches!(reopened.log, Log::Off));
        assert!(reopened.delivery().is_none());
        assert!(reopened.editor.text().is_empty());
    }

    #[test]
    fn a_log_line_cannot_inject_details_or_an_extra_issue_parameter() {
        let mut report = Draft::new(Kind::Problem, "Windows (build HOST, Private)");
        let events = public::recent_events("12:05  sessão: HDR não ligou: C:\\Users\\TestUser\\Private &body=secret\n12:06  無関係な行");
        report.log = Log::Ready(events);
        report.choose(0);
        let url = report.delivery().unwrap().url;
        assert_eq!(url.matches('&').count(), 1);
        assert!(url.contains("hdr.enable_failed"));
        for private in ["TestUser", "Private", "secret", "HOST"] { assert!(!url.contains(private)); }
    }

    #[test]
    fn a_specific_preset_or_a_message_is_required_even_if_events_are_attached() {
        let mut draft = Draft::new(Kind::Problem, "Windows");
        draft.log = Log::Ready(vec!["08:11  audio.switch_failed".into()]);
        draft.editor.insert(" \n\u{200b}");
        assert!(draft.delivery().is_none());
        draft.choose(1);
        let url = draft.delivery().unwrap().url;
        assert!(url.contains("audio.switch_failed"));
        assert!(draft.focus == Focus::Submit);
        draft.choose(ISSUES.len());
        assert_eq!(draft.issue, Some(ISSUES.len()));
        assert!(draft.preset().is_none());
        assert!(draft.delivery().is_none());
        assert!(draft.focus == Focus::Message);
        draft.editor.insert("My screen goes black &labels=bad# 🎮\nThen it reconnects.");
        let url = draft.delivery().unwrap().url;
        assert!(url.contains("black"));
        assert!(url.contains("reconnects"));
        assert_eq!(url.matches('&').count(), 1);
        assert!(!url.contains('#'));
    }

    #[test]
    fn preset_and_written_details_arrive_together_in_the_draft() {
        let mut draft = Draft::new(Kind::Problem, "Windows");
        draft.choose(1);
        let title_and_category = draft.delivery().unwrap().url.split_once("&body=").unwrap().0.to_owned();
        draft.editor.insert("Playnite & Steam\nTV 4K 🎮");
        let delivery = draft.delivery().unwrap();
        assert!(!delivery.copy_message);
        assert!(delivery.url.starts_with(&title_and_category));
        assert!(delivery.url.contains("Playnite%20%26%20Steam%0ATV%204K%20%F0%9F%8E%AE"));
        assert_eq!(delivery.url.matches('&').count(), 1);
    }

    #[test]
    fn controller_can_report_without_a_keyboard_and_reach_the_final_option() {
        let mut draft = Draft::new(Kind::Problem, "Windows");
        draft.picker = Some(0);
        draft.move_focus(false, false);
        assert_eq!(draft.picker, Some(ISSUES.len()));
        draft.move_focus(true, false);
        assert_eq!(draft.picker, Some(0));
        draft.choose(0);
        assert!(draft.delivery().is_some_and(|d| !d.copy_message));
        draft.move_focus(false, false);
        assert!(draft.focus == Focus::Events);
        draft.move_focus(false, false);
        assert!(draft.focus == Focus::Message);
    }

    #[test]
    fn suggestions_require_text_and_long_messages_survive_the_clipboard_fallback() {
        let mut draft = Draft::new(Kind::Suggestion, "Windows");
        assert!(draft.delivery().is_none());
        let long = "起動後、画面が真っ暗になります。".repeat(60);
        draft.editor.insert(&long);
        let delivery = draft.delivery().unwrap();
        assert!(delivery.copy_message);
        assert_eq!(draft.editor.text(), long);
        assert!(delivery.url.len() <= public::MAX_URL_BYTES);
        assert!(!delivery.url.contains("%E8%B5%B7"));
    }

    #[test]
    fn no_file_or_an_unreadable_tail_can_leak_into_a_draft() {
        let unique = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let p = std::env::temp_dir().join(format!("cm2-feedback-{}-{unique}.log", std::process::id()));
        assert!(read_events(&p).is_empty());
        std::fs::write(&p, [vec![0xff; 70000], b"\n07:15  first render\n".to_vec()].concat()).unwrap();
        let events = read_events(&p);
        std::fs::remove_file(p).unwrap();
        assert_eq!(events, ["07:15  ui.ready"]);
    }
}
