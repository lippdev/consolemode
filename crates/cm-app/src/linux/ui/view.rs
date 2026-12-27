//! The Linux window reuses the console's typography, gradients, controller
//! hints and motion. Its settings list is deliberately limited to Linux actions.

use std::time::Instant;

use cm_linux::launcher::Target;
use cm_ui::{Glyph, Ui, color, glyph, motion};
use gpui::{
    AnimationExt, Context, Div, FontWeight, Hsla, ImageSource, MouseButton, ObjectFit, ScrollDelta, ScrollEvent,
    Window, div, img, linear_color_stop, linear_gradient, prelude::*, relative, rgb, size,
};

use super::{CONFIRM_SECONDS, Choice, Key, Model, Panel, Phase, ROWS, Row, Settings};
use crate::i18n::{t, tf};

// Material Symbols Rounded, bundled by cm-ui. Works without a system emoji font.
const WAVE: char = '\u{e766}';
const REMOVE_CIRCLE: char = '\u{e15c}';
const PAGE: usize = 9;
const TILE: f32 = 137.;
const FOCUSED: f32 = 196.;

fn tint(rgb24: u32, opacity: f32) -> Hsla {
    let mut value: Hsla = rgb(rgb24).into();
    value.a = opacity;
    value
}

fn label(id: &str, choices: &[Choice]) -> String {
    if id.is_empty() {
        return t("Não mudar").into();
    }
    choices
        .iter()
        .find(|c| c.id == id)
        .map(|c| c.label.clone())
        .unwrap_or_else(|| format!("{id} · {}", t("Indisponível")))
}

fn title(ui: &Ui, value: impl Into<String>, size: f32) -> Div {
    let value: String = value.into();
    div()
        .font_family(cm_ui::LAUNCHER_TITLE_FONT)
        .font_weight(FontWeight::BOLD)
        .text_size(ui.u(size))
        .line_height(ui.u(size * 1.35))
        .truncate()
        .child(value)
}

fn body(ui: &Ui, value: impl Into<String>) -> Div {
    let value: String = value.into();
    div().text_size(ui.u(26.)).line_height(ui.u(35.)).text_color(color::mute()).child(value)
}

fn button(ui: &Ui, id: &'static str, label: &'static str, icon: char, primary: bool) -> gpui::Stateful<Div> {
    let fg = if primary { color::button_ink() } else { color::ink() };
    div()
        .id(id)
        .flex_none()
        .h(ui.u(70.))
        .px(ui.u(36.))
        .rounded_full()
        .flex()
        .items_center()
        .gap(ui.u(14.))
        .cursor_pointer()
        .shadow(ui.raised(ui.lift_sm(), 0.22))
        .text_size(ui.u(27.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(fg)
        .bg(if primary { color::accent() } else { color::white(0.10) })
        .hover(move |s| s.bg(if primary { color::ink() } else { color::white(0.2) }))
        .child(ui.icon(icon, 30., fg))
        .child(label)
}

fn page_start(selected: usize, len: usize) -> usize {
    selected.saturating_sub(PAGE - 2).min(len.saturating_sub(PAGE))
}

impl Render for Panel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.first_paint {
            self.first_paint = false;
            eprintln!("Linux: first render");
        }
        let viewport = window.viewport_size();
        cm_ui::set_device_scale(window.scale_factor());
        // Keep navigation and confirmation in the visible area even on 32:9 displays.
        let scale = (f32::from(viewport.width) / 1920.).min(f32::from(viewport.height) / 1020.).max(0.01);
        let ui = Ui { scale, design: size(1920., 1020.) };
        let mut root = div()
            .id("console")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::keyboard))
            .on_key_up(cx.listener(Self::key_up))
            .size_full()
            .relative()
            .overflow_hidden()
            .font_family(cm_ui::FONT)
            .text_color(color::ink())
            .flex()
            .items_center()
            .justify_center()
            .bg(color::stage());
        let editing = self.draft.is_some();
        if !editing && self.previous != self.selected && !motion::reduced() {
            let layer = self.background(&ui, self.selected);
            root = root.child(self.background(&ui, self.previous)).child(layer.with_animation(
                ("linux-backdrop", self.transition),
                motion::in_out(motion::BACKDROP),
                |el, t| el.opacity(t),
            ));
        } else {
            root = root.child(self.background(&ui, if editing { 0 } else { self.selected }));
        }
        let mut content = div().relative().flex_none().w(ui.u(1920.)).h(ui.u(1020.));
        if let (Phase::Ready, Some(model)) = (self.phase, self.model.as_ref()) {
            content = content
                .child(self.header(&ui, model, cx))
                .child(if let Some(settings) = &self.draft {
                    self.settings(&ui, model, settings, cx)
                } else {
                    self.home(&ui, model, cx)
                })
                .child(self.footer(&ui, cx));
            if let Some(text) = &self.notice {
                content = content.child(
                    div()
                        .absolute()
                        .bottom(ui.u(120.))
                        .left(ui.u(94.))
                        .max_w(ui.u(1730.))
                        .max_h(ui.u(107.))
                        .overflow_hidden()
                        .px(ui.u(25.))
                        .py(ui.u(14.))
                        .bg(color::panel_solid())
                        .rounded(ui.u(20.))
                        .text_size(ui.u(24.))
                        .line_height(ui.u(32.))
                        .shadow(ui.lift_md())
                        .child(text.clone()),
                );
            }
        } else {
            content = content.child(self.progress(&ui, cx));
            if matches!(self.phase, Phase::Confirm(_)) {
                self.display_prompt.rendered.get_or_insert_with(Instant::now);
            }
        }
        root.child(content)
    }
}

impl Panel {
    fn exit_hint(&self) -> String {
        let chord = if self.playstation { "Create + Options" } else { "View + Menu" };
        tf("Segure {0} por 1 s para encerrar a sessão.", &[&chord])
    }

    fn background(&self, ui: &Ui, index: usize) -> Div {
        let welcome = index == 0;
        let accent = if welcome { 0x2fbd88 } else { 0x3d8ad8 };
        let mut layer = div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .overflow_hidden()
            .bg(linear_gradient(
                138.,
                linear_color_stop(tint(if welcome { 0x102723 } else { 0x182b40 }, 1.), 0.),
                linear_color_stop(color::stage(), 1.),
            ))
            .child(ui.light(1280., 300., 950., tint(accent, 0.26)))
            .child(ui.light(380., 340., 500., tint(accent, 0.17)));
        if let Some(hero) = self.card(index).and_then(|card| card.hero.clone()) {
            layer = layer.child(
                img(ImageSource::from(hero))
                    .absolute()
                    .left_0()
                    .top_0()
                    .size_full()
                    .object_fit(ObjectFit::Cover)
                    .opacity(0.86),
            );
        } else if let Some(cover) = self.card(index).and_then(|card| card.cover.clone()) {
            layer = layer.child(
                img(ImageSource::from(cover))
                    .absolute()
                    .right(ui.u(152.))
                    .top(ui.u(218.))
                    .size(ui.u(650.))
                    .object_fit(ObjectFit::Contain)
                    .opacity(0.14),
            );
        }
        layer
            .child(div().absolute().top_0().left_0().size_full().bg(linear_gradient(
                90.,
                linear_color_stop(color::black(0.56), 0.),
                linear_color_stop(color::black(0.05), 0.88),
            )))
            .child(div().absolute().top_0().left_0().size_full().bg(linear_gradient(
                180.,
                linear_color_stop(color::black(0.09), 0.27),
                linear_color_stop(color::shade(0.93), 1.),
            )))
            .child(ui.vignette())
    }

    fn header(&self, ui: &Ui, model: &Model, cx: &mut Context<Self>) -> Div {
        let editing = self.draft.is_some();
        let mut tabs = div().flex().items_center().gap(ui.u(27.)).child(ui.bumper(if self.controller.is_none() {
            "Tab"
        } else if self.playstation {
            "L1"
        } else {
            "LB"
        }));
        for (id, session, text) in [("home", false, t("Início")), ("session", true, t("Sessão"))] {
            tabs = tabs.child(
                div()
                    .id(id)
                    .cursor_pointer()
                    .px(ui.u(6.))
                    .py(ui.u(9.))
                    .text_size(ui.u(31.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(if editing == session { color::ink() } else { color::dim() })
                    .hover(|s| s.text_color(color::ink()))
                    .child(text)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if this.phase == Phase::Ready && this.draft.is_some() != session {
                            this.edit(session, cx);
                        }
                    })),
            );
        }
        if self.controller.is_some() {
            tabs = tabs.child(ui.bumper(if self.playstation { "R1" } else { "RB" }));
        }
        let mut status = div().flex().items_center().gap(ui.u(18.)).text_color(color::mute()).text_size(ui.u(23.));
        if let Some(pad) = &self.controller {
            status = status
                .child(ui.icon(glyph::SPORTS_ESPORTS, 34., color::accent()))
                .child(div().max_w(ui.u(280.)).truncate().child(pad.clone()));
        }
        let linux = format!("Linux  ·  {}", t("experimental"));
        status = status
            .child(div().max_w(ui.u(320.)).truncate().child(match model.backend.as_str() {
                "kscreen-doctor" => "KDE Plasma · Wayland",
                "xrandr" => "X11",
                _ => "",
            }))
            .child(
                div()
                    .rounded_full()
                    .px(ui.u(19.))
                    .py(ui.u(6.))
                    .bg(color::accent_alpha(0.13))
                    .text_color(color::accent())
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(linux),
            )
            .child(
                div()
                    .id("quit")
                    .cursor_pointer()
                    .size(ui.u(54.))
                    .rounded_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(color::white(0.08))
                    .hover(|s| s.bg(color::white(0.20)))
                    .child(ui.icon(glyph::POWER, 32., color::ink()))
                    .on_click(cx.listener(|this, _, _, cx| this.request_quit(cx))),
            );
        div()
            .absolute()
            .top(ui.u(40.))
            .left(ui.u(94.))
            .right(ui.u(94.))
            .flex()
            .items_center()
            .justify_between()
            .child(tabs)
            .child(status)
    }

    fn home(&self, ui: &Ui, model: &Model, cx: &mut Context<Self>) -> Div {
        let len = model.add_index() + 1;
        let first = page_start(self.selected, len);
        let end = (first + PAGE).min(len);
        let mut tiles = div().id("tiles").flex().items_start().gap(ui.u(17.)).on_scroll(cx.listener(
            |this, e: &ScrollEvent, _, cx| {
                // A wheel notch selects one card. Accumulate smaller touchpad movements.
                let delta = match e.delta {
                    ScrollDelta::Lines(p) => {
                        if p.x.abs() > p.y.abs() {
                            p.x
                        } else {
                            -p.y
                        }
                    }
                    ScrollDelta::Pixels(p) => f32::from(if p.x.abs() > p.y.abs() { p.x } else { -p.y }) / 80.,
                };
                this.wheel += delta.clamp(-1., 1.);
                if this.wheel.abs() >= 1. {
                    let to = if this.wheel > 0. { this.selected + 1 } else { this.selected.saturating_sub(1) };
                    this.wheel = 0.;
                    this.select(to, cx);
                }
            },
        ));
        for index in first..end {
            let selected = index == self.selected;
            let side = if selected { FOCUSED } else { TILE };
            let card = self.card(index);
            let mut tile = div()
                .relative()
                .size(ui.u(side))
                .flex()
                .items_center()
                .justify_center()
                .rounded(ui.u(side * 0.16))
                .overflow_hidden()
                .bg(linear_gradient(
                    140.,
                    linear_color_stop(tint(if index == 0 { 0x337e66 } else { 0x365775 }, 1.), 0.),
                    linear_color_stop(tint(if index == 0 { 0x0e2c23 } else { 0x101e2c }, 1.), 1.),
                ))
                .shadow(ui.raised(ui.lift_md(), 0.18));
            if let Some(c) = card {
                if let Some(art) = &c.cover {
                    let game = matches!(c.target, Target::Game(_));
                    tile = tile.child(
                        img(ImageSource::from(art.clone()))
                            .size(relative(if game { 1. } else { 0.62 }))
                            .rounded(ui.u(side * 0.16))
                            .object_fit(if game { ObjectFit::Cover } else { ObjectFit::Contain }),
                    );
                } else if c.custom {
                    let initials = c.name.chars().filter(|c| c.is_alphanumeric()).take(2).collect::<String>();
                    tile = if initials.is_empty() {
                        tile.child(ui.icon(glyph::APPS, side * 0.53, color::ink()))
                    } else {
                        tile.child(title(ui, initials.to_uppercase(), side * 0.34))
                    };
                } else {
                    let icon =
                        if matches!(c.target, Target::Program { .. }) { glyph::APPS } else { glyph::SPORTS_ESPORTS };
                    tile = tile.child(ui.icon(icon, side * 0.53, color::ink()));
                }
            } else if index == model.add_index() {
                tile = tile
                    .bg(color::white(0.04))
                    .border_dashed()
                    .border(ui.u(3.))
                    .border_color(color::white(0.4))
                    .child(ui.icon(glyph::ADD, side * 0.42, color::mute()));
            } else {
                tile = tile.child(ui.icon(WAVE, side * 0.51, color::ink()));
            }
            let tile = if self.previous != self.selected && (selected || self.previous == index) && !motion::reduced() {
                let ui = *ui;
                let key = self.transition * PAGE + index % PAGE;
                tile.with_animation(("linux-tile", key), motion::out(motion::FOCUS), move |el, t| {
                    let weight = if selected { t } else { 1. - t };
                    let side = TILE + (FOCUSED - TILE) * weight;
                    el.size(ui.u(side)).rounded(ui.u(side * 0.16))
                })
                .into_any_element()
            } else {
                tile.into_any_element()
            };
            let frame = div()
                .id(("launcher", index))
                .flex_none()
                .p(ui.u(6.))
                .cursor_pointer()
                .rounded(ui.u(side * 0.20))
                .border(ui.u(3.5))
                .border_color(if selected { color::focus() } else { color::white(0.) })
                .hover(|s| s.bg(color::white(0.13)))
                .child(tile)
                .on_click(cx.listener(move |this, _, window, cx| {
                    if this.phase != Phase::Ready || this.draft.is_some() {
                        return;
                    }
                    if this.selected == index {
                        this.press(Key::Accept, window, cx);
                    } else {
                        this.select(index, cx);
                    }
                }));
            tiles = tiles.child(frame);
        }
        let mut home = div().absolute().top(ui.u(150.)).left(ui.u(86.)).right(ui.u(86.)).child(tiles);
        for (show, prev, icon) in [(first > 0, true, glyph::CHEVRON_LEFT), (end < len, false, glyph::CHEVRON_RIGHT)] {
            if !show {
                continue;
            }
            let arrow = div()
                .id(if prev { "previous" } else { "next" })
                .absolute()
                .top(ui.u(50.))
                .when(prev, |d| d.left(ui.u(-62.)))
                .when(!prev, |d| d.right(ui.u(-62.)))
                .size(ui.u(60.))
                .rounded_full()
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_center()
                .hover(|s| s.bg(color::white(0.14)))
                .child(ui.icon(icon, 50., color::ink()))
                .on_click(cx.listener(move |this, _, _, cx| this.select(if prev { first - 1 } else { end }, cx)));
            home = home.child(arrow);
        }
        let card = self.card(self.selected);
        let (action, icon, caption) = if self.adding() {
            (
                t("Escolher app"),
                glyph::FOLDER,
                t("Escolha um executável para adicionar ao Início. Ele só será aberto ao jogar.").to_owned(),
            )
        } else if card.is_some() {
            let hint = if self.controller.is_some() {
                self.exit_hint()
            } else {
                t("Volte ao Console Mode para encerrar a sessão e restaurar o desktop.").to_owned()
            };
            (t("Jogar"), glyph::PLAY_ARROW, hint)
        } else {
            (t("Configurar sessão"), glyph::TUNE, t("Escolha o que cada tela faz durante a sessão.").to_owned())
        };
        let name =
            if self.adding() { t("Adicionar app") } else { card.map(|c| c.name.as_str()).unwrap_or(t("Boas-vindas")) };
        let heading = if name.chars().count() > 35 { 59. } else { 80. };
        let mut meta = div().flex().items_center();
        for (i, (key, value)) in [
            (t("Tela de jogo"), label(&model.settings.display, &model.screens)),
            (t("Áudio"), label(&model.settings.sink, &model.sinks)),
            (
                t("Jogos recentes"),
                model.cards.iter().filter(|c| matches!(c.target, Target::Game(_))).count().to_string(),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            meta = meta.child(ui.meta(i == 0, key, div().max_w(ui.u(515.)).truncate().child(value)));
        }
        let mut actions = div().flex().items_center().gap(ui.u(18.)).mt(ui.u(38.)).child(
            button(ui, "primary", action, icon, true)
                .on_click(cx.listener(|this, _, window, cx| this.press(Key::Accept, window, cx))),
        );
        if card.is_some() {
            actions = actions.child(
                button(ui, "configure", t("Configurar sessão"), glyph::TUNE, false)
                    .on_click(cx.listener(|this, _, _, cx| this.edit(true, cx))),
            );
        }
        if self.removable().is_some() {
            actions = actions.child(
                button(ui, "remove-app", t("Remover do Início"), REMOVE_CIRCLE, false)
                    .on_click(cx.listener(|this, _, window, cx| this.press(Key::Remove, window, cx))),
            );
        }
        let hero = div()
            .absolute()
            .top(ui.u(264.))
            .left(ui.u(10.))
            .right(ui.u(10.))
            .child(title(ui, name, heading))
            .child(div().mt(ui.u(26.)).child(meta))
            .child(actions)
            .child(div().mt(ui.u(24.)).child(body(ui, caption)));
        home.child(hero)
    }

    fn settings(&self, ui: &Ui, model: &Model, settings: &Settings, cx: &mut Context<Self>) -> Div {
        let modes = model.mode_choices(settings);
        let detail = match self.row {
            Row::Mode | Row::Exclusive if !model.has_screen(settings) => {
                t("Escolha a tela de jogo em Sessão antes de jogar").to_owned()
            }
            Row::Mode if !settings.exclusive => format!("{} → {}", t("Outras telas"), t("Desligar na sessão")),
            Row::Display | Row::Exclusive | Row::Mode => {
                t("Uma nova tela ou resolução sempre pede confirmação. Sem resposta, o PC volta ao estado anterior.")
                    .to_owned()
            }
            _ => t("Ao encerrar, o Console Mode restaura a saída anterior.").to_owned(),
        };
        let summary = div()
            .w(ui.u(545.))
            .flex_none()
            .child(title(ui, t("Sessão"), 64.))
            .child(div().mt(ui.u(26.)).child(body(ui, t("Pressione as setas para mudar e salve antes de jogar."))))
            .child(div().mt(ui.u(25.)).child(body(ui, detail)));
        let mut list = div().flex_1().min_w_0().flex().flex_col().gap(ui.u(10.));
        for (index, row) in ROWS.into_iter().enumerate() {
            let (icon, name, value) = match row {
                Row::Display => (glyph::TV, t("Tela de jogo"), Some(label(&settings.display, &model.screens))),
                Row::Exclusive => (
                    glyph::DESKTOP_OFF,
                    t("Outras telas"),
                    Some(if settings.exclusive { t("Desligar na sessão").into() } else { t("Deixar ligadas").into() }),
                ),
                Row::Mode => (glyph::ASPECT_RATIO, t("Imagem"), Some(label(&settings.mode, modes))),
                Row::Sound => (glyph::SPEAKER, t("Saída de áudio"), Some(label(&settings.sink, &model.sinks))),
                Row::Scan => (glyph::SYSTEM_UPDATE, t("Atualizar dispositivos"), None),
                Row::Save => (glyph::CHECK_CIRCLE, t("Salvar"), None),
            };
            let selected = self.row == row;
            let unavailable =
                (row == Row::Exclusive && !model.has_screen(settings)) || (row == Row::Mode && modes.is_empty());
            let mut option = div()
                .id(("setting", index))
                .h(ui.u(90.))
                .px(ui.u(28.))
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_between()
                .gap(ui.u(18.))
                .rounded(ui.u(22.))
                .bg(color::white(if selected { 0.16 } else { 0.06 }))
                .text_color(if unavailable { color::dim() } else { color::ink() })
                .border(ui.u(3.))
                .border_color(if selected { color::focus() } else { color::white(0.) })
                .hover(|s| s.bg(color::white(0.14)))
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .items_center()
                        .gap(ui.u(16.))
                        .text_size(ui.u(28.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(ui.icon(icon, 33., color::accent()))
                        .child(name),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if this.phase == Phase::Ready {
                        this.change(row, true, cx);
                    }
                }));
            if unavailable {
                option = option.child(div().text_size(ui.u(25.)).child(t("Indisponível")));
            } else if let Some(value) = value {
                option = option.child(
                    div()
                        .flex()
                        .min_w_0()
                        .items_center()
                        .gap(ui.u(12.))
                        .child(
                            div()
                                .id(("decrement", index))
                                .flex_none()
                                .rounded_full()
                                .p(ui.u(7.))
                                .hover(|s| s.bg(color::white(0.15)))
                                .child(ui.icon(glyph::CHEVRON_LEFT, 31., color::ink()))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    cx.stop_propagation();
                                    if this.phase == Phase::Ready {
                                        this.change(row, false, cx);
                                    }
                                })),
                        )
                        .child(div().truncate().min_w_0().text_size(ui.u(25.)).text_color(color::mute()).child(value))
                        .child(ui.icon(glyph::CHEVRON_RIGHT, 31., color::ink())),
                );
            } else {
                option = option.child(ui.icon(glyph::CHEVRON_RIGHT, 31., color::ink()));
            }
            list = list.child(option);
        }
        div()
            .absolute()
            .top(ui.u(176.))
            .left(ui.u(94.))
            .right(ui.u(94.))
            .flex()
            .gap(ui.u(104.))
            .child(summary)
            .child(list)
    }

    fn footer(&self, ui: &Ui, cx: &mut Context<Self>) -> Div {
        let editing = self.draft.is_some();
        let accept = if editing {
            t("Selecionar")
        } else if self.selected == 0 {
            t("Configurar sessão")
        } else if self.adding() {
            t("Escolher app")
        } else {
            t("Jogar")
        };
        let mut actions = div().flex().items_center().gap(ui.u(40.));
        if self.removable().is_some() {
            let shortcut = if self.controller.is_none() {
                "Del"
            } else if self.playstation {
                "Create"
            } else {
                "View"
            };
            actions = actions.child(
                div()
                    .id("remove-hint")
                    .flex()
                    .items_center()
                    .gap(ui.u(12.))
                    .cursor_pointer()
                    .child(ui.bumper(shortcut))
                    .child(t("Remover do Início"))
                    .on_click(cx.listener(|this, _, window, cx| this.press(Key::Remove, window, cx))),
            );
        }
        for (id, key, text, pad, keyboard) in [
            ("ok", Key::Accept, accept, if self.playstation { "×" } else { "A" }, "↵"),
            ("back", Key::Back, t("Voltar"), if self.playstation { "○" } else { "B" }, "Esc"),
        ] {
            if !editing && self.selected == 0 && key == Key::Back {
                continue;
            }
            let button = if self.controller.is_some() { pad } else { keyboard };
            actions = actions.child(
                ui.hint(Glyph::Text(button), text, None)
                    .id(id)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, window, cx| this.press(key, window, cx))),
            );
        }
        let fullscreen = if self.controller.is_none() {
            "F11"
        } else if self.playstation {
            "△"
        } else {
            "Y"
        };
        div()
            .absolute()
            .bottom(ui.u(46.))
            .left(ui.u(94.))
            .right(ui.u(94.))
            .flex()
            .items_center()
            .justify_between()
            .text_size(ui.u(24.))
            .child(
                ui.hint(Glyph::Text(fullscreen), t("tela cheia"), None)
                    .id("fullscreen")
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, window, cx| this.press(Key::Fullscreen, window, cx))),
            )
            .child(actions)
    }

    fn progress(&self, ui: &Ui, cx: &mut Context<Self>) -> Div {
        let (heading, detail) = match self.phase {
            Phase::Loading => (t("Verificando os dispositivos…"), None),
            Phase::Picking(_) => (t("Escolher app"), None),
            Phase::ConfirmRemoval => (t("Remover do Início"), self.removable().map(|path| path.display().to_string())),
            Phase::Saving => (t("Em andamento…"), None),
            Phase::Starting => (t("Preparando a sessão"), self.card(self.selected).map(|c| c.name.clone())),
            Phase::Confirm(since) => {
                let seconds = CONFIRM_SECONDS.saturating_sub(since.elapsed().as_secs());
                (
                    t("Está vendo esta tela?"),
                    Some(tf("Se não confirmar em {0} s, o desktop voltará ao estado anterior.", &[&seconds])),
                )
            }
            Phase::Running => (t("Sessão em andamento"), self.card(self.selected).map(|c| c.name.clone())),
            Phase::Restoring => (t("Restaurando o desktop…"), None),
            Phase::Ready => return div(),
        };
        let mut progress = div()
            .absolute()
            .left(ui.u(180.))
            .right(ui.u(180.))
            .top(ui.u(335.))
            .flex()
            .flex_col()
            .items_center()
            .child(title(ui, heading, 54.));
        if self.phase == Phase::ConfirmRemoval {
            progress = progress.child(
                div().mt(ui.u(20.)).child(body(ui, t("Remover este app do Início? O arquivo não será apagado."))),
            );
        }
        if let Some(detail) = detail {
            progress = progress.child(div().mt(ui.u(24.)).max_w_full().truncate().child(body(ui, detail)));
        }
        let mut buttons = div().mt(ui.u(46.)).flex().items_center().gap(ui.u(26.));
        let phase = self.phase;
        let confirm = match phase {
            Phase::Confirm(_) => Some((t("Sim, estou vendo"), glyph::CHECK_CIRCLE)),
            Phase::ConfirmRemoval => Some((t("Remover do Início"), REMOVE_CIRCLE)),
            _ => None,
        };
        if let Some((label, icon)) = confirm {
            buttons = buttons.child(
                button(ui, "confirm", label, icon, true)
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, event: &gpui::MouseDownEvent, _, _| {
                            if this.phase == phase && matches!(phase, Phase::Confirm(_)) {
                                this.display_prompt.begin_click(event.click_count == 1, Instant::now());
                            }
                        }),
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if this.phase == phase {
                            let down = this.display_prompt.mouse_down.take();
                            this.accept(down, window, cx);
                        }
                    })),
            );
        }
        if matches!(
            phase,
            Phase::Starting | Phase::Confirm(_) | Phase::Running | Phase::Picking(_) | Phase::ConfirmRemoval
        ) {
            let (stop, icon) = if phase == Phase::Running {
                (t("Encerrar sessão"), glyph::POWER)
            } else {
                (t("Cancelar"), glyph::CHEVRON_LEFT)
            };
            buttons = buttons.child(button(ui, "stop", stop, icon, false).on_click(cx.listener(
                move |this, _, window, cx| {
                    if this.phase == phase {
                        this.press(Key::Back, window, cx);
                    }
                },
            )));
        }
        progress = progress.child(buttons);
        if self.phase == Phase::Running && self.controller.is_some() {
            progress = progress.child(div().mt(ui.u(36.)).child(body(ui, self.exit_hint())));
        } else if let Some((label, _)) = confirm {
            let (yes, no) = match (self.controller.is_some(), self.playstation) {
                (false, _) => ("↵", "Esc"),
                (true, true) => ("×", "○"),
                (true, false) => ("A", "B"),
            };
            progress = progress.child(
                div()
                    .mt(ui.u(36.))
                    .gap(ui.u(40.))
                    .flex()
                    .text_size(ui.u(23.))
                    .child(ui.hint(Glyph::Text(yes), label, None))
                    .child(ui.hint(Glyph::Text(no), t("Cancelar"), None)),
            );
        }
        progress
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selected_card_is_always_visible_within_one_fixed_width_page() {
        for len in [1, 2, PAGE, PAGE + 1, 100] {
            for selected in 0..len {
                let start = page_start(selected, len);
                assert!(start <= selected && selected < start + PAGE);
                assert!(start + PAGE <= len.max(PAGE));
            }
        }
    }
}
