//! First-run walkthrough. Show the real Home, Session and System pages
//! without activating the focused option. Y on Welcome replays this tour.
use cm_ui::{Glyph, Ui, color, motion};
use gpui::{AnimationExt, Context, FontWeight, div, linear_color_stop, linear_gradient, prelude::*, rgb};

use crate::{home::{Console, Item, View}, i18n::{self, t, tf}, input::Pad, settings::{self, Destination, Nav}, sound::Sound};

#[derive(Clone, Copy)]
pub(crate) enum Scene { Home, Launchers, Session, Shortcuts, System, Steam, Feedback }

pub(crate) const STEPS: [(Scene, &str, &str); 9] = [
    (Scene::Home, "Bem-vindo ao Console Mode 2", "Jogue na TV ou no monitor que preferir. O Console Mode ajusta as telas e o áudio, abre o app que você escolher e restaura os ajustes ao fim da sessão."),
    (Scene::Home, "Três abas", "Início, Sessão e Sistema. Troque de aba com LB e RB no controle, Q e E no teclado, ou clicando no nome dela."),
    (Scene::Launchers, "O que vai abrir", "Escolha a Steam, o Playnite ou outro app. Use A para jogar e Y ou o botão direito do mouse para ver as opções. Use + para adicionar um iniciador."),
    (Scene::Session, "Sua sessão", "Na aba Sessão você escolhe a tela de jogo, quais telas apagam, resolução, HDR, áudio e FPS. Tudo volta ao que era quando a sessão acaba."),
    (Scene::Shortcuts, "Durante o jogo", "Segure ☰ (Menu/Options) para abrir o menu da sessão por cima do jogo: janelas, tela e som, volume, FPS e encerrar a sessão."),
    (Scene::System, "Todas as configurações", "A aba Sistema reúne o resto: controles e atalhos, sons, aparência, inicialização, atualizações e idioma."),
    (Scene::Steam, "Jogos da Steam no Início", "Em Sistema → Aparência → Início, você pode exibir os jogos instalados da Steam logo depois dos iniciadores."),
    (Scene::Feedback, "Feedback e apoio", "Relate um problema ou sugira uma melhoria. Em Apoie o projeto, você também pode dar uma estrela no GitHub ou contribuir pelo Ko-fi."),
    (Scene::Home, "Tudo pronto", "Escolha a tela de jogo na aba Sessão. Depois, volte ao Início, selecione um iniciador e aperte Jogar."),
];

impl Scene {
    fn setting(self, system: &[settings::Category], session: &[settings::Section]) -> Option<Destination> {
        let (category, section, row) = match self {
            Self::Shortcuts => ("Atalhos", "Atalhos do controle", crate::pad_shortcuts::MENU_ROW),
            Self::Steam => ("Aparência", "Início", settings::SHOW_STEAM_GAMES),
            Self::Feedback => (settings::FEEDBACK_CATEGORY, "Feedback", "Relatar um problema"),
            _ => return None,
        };
        Destination::find(system, session, Some(category), section, row)
    }
}

impl Console {
    pub(crate) fn start_tour(&mut self, cx: &mut Context<Self>) {
        let step = self.pending_tour_step.take().unwrap_or(0);
        self.menu_anim += 1;
        self.show_tour_step(step, cx);
    }

    fn show_tour_step(&mut self, step: usize, cx: &mut Context<Self>) {
        use Scene::*;
        let Some(&(scene, _, _)) = STEPS.get(step) else { return self.end_tour(cx) };
        self.view = View::Tour { step };
        self.nav = Nav::default();
        self.tab = match scene { Home | Launchers => 0, Session => 1, _ => 2 };
        if let Some(dest) = scene.setting(&self.system, &self.session) {
            self.focus_destination(dest);
        }
        if self.tab == 0 {
            let index = self.items.iter().position(|item| match scene {
                Launchers => matches!(item, Item::Launcher(_)),
                _ => matches!(item, Item::Welcome),
            });
            if let Some(index) = index { self.click_card_focus(index, cx); }
        }
        self.vol_anim += 1;
        cx.notify();
    }

    fn end_tour(&mut self, cx: &mut Context<Self>) {
        self.view = View::Home;
        self.tab = 0;
        self.nav = Nav::default();
        if let Some(i) = self.items.iter().position(|item| matches!(item, Item::Welcome)) {
            self.click_card_focus(i, cx);
        }
        if !self.config.tour_done {
            self.config.tour_done = true;
            self.save_config();
        }
        self.sounds.play(Sound::Confirm);
        cx.notify();
    }

    pub(crate) fn tour_press(&mut self, p: Pad, cx: &mut Context<Self>) -> bool {
        let View::Tour { step } = self.view else { return false };
        match p {
            Pad::A | Pad::Right | Pad::Down | Pad::RB => self.show_tour_step(step + 1, cx),
            Pad::Left | Pad::Up | Pad::LB if step > 0 => self.show_tour_step(step - 1, cx),
            Pad::B | Pad::Menu => self.end_tour(cx),
            _ => return true,
        }
        if matches!(self.view, View::Tour { .. }) { self.sounds.play(Sound::Move); }
        true
    }

    pub(crate) fn tour_view(&self, base: &Ui, step: usize, title_bar: f32, cx: &mut Context<Self>) -> gpui::AnyElement {
        let (_, title, body) = STEPS[step];
        let last = step + 1 == STEPS.len();
        let height = (base.design.height * base.scale - title_bar).max(1.);
        // At ultrawide aspect ratios the card would hide the row being
        // explained. Dock it opposite the active pane or the launcher rail.
        let shallow = height < base.scale * 930.;
        let dock_left = self.nav.right || self.tab == 1;
        let (width, scale) = if !shallow { (1200., 1.) }
            else if dock_left { (796., 0.76) } else { (1030., 0.89) };
        let ui = Ui { scale: (base.scale * scale).min(height / 590.), ..*base };
        let click = |p| cx.listener(move |this, _: &gpui::ClickEvent, _, cx| { this.tour_press(p, cx); });
        let skip = div().id("tour-skip").cursor_pointer().flex().items_center().gap(ui.u(12.)).px(ui.u(16.)).h(ui.u(60.))
            .rounded_full().hover(|s| s.bg(color::white(0.1))).child(ui.pad_button(Glyph::Text("B")))
            .child(t("Pular")).on_click(click(Pad::B));
        let back = div().id("tour-back").cursor_pointer().flex().items_center().gap(ui.u(12.)).px(ui.u(16.)).h(ui.u(60.))
            .rounded_full().hover(|s| s.bg(color::white(0.1))).child(ui.bumper("LB"))
            .child(t("Voltar")).on_click(click(Pad::LB));
        let next = div().id("tour-next").cursor_pointer().rounded_full().h(ui.u(62.)).px(ui.u(26.))
            .flex().items_center().justify_center().gap(ui.u(14.)).bg(rgb(0x9df7d1))
            .hover(|s| s.bg(rgb(0xbaffdf))).active(|s| s.bg(rgb(0x80dcb8))).text_color(rgb(0x102a27))
            .child(div().size(ui.u(32.)).rounded_full().bg(rgb(0x14352e)).text_color(rgb(0xc2ffe6))
                .text_size(ui.u(17.)).line_height(ui.u(24.)).font_weight(FontWeight::BOLD).flex().items_center().justify_center().child("A"))
            .child(if last { t("Começar") } else { t("Próximo") }).on_click(click(Pad::A));
        let controls = div().flex().items_center().justify_between().text_size(ui.u(24.)).font_weight(FontWeight::SEMIBOLD)
            .child(skip).child(div().flex().items_center().gap(ui.u(18.)).when(step > 0, |el| el.child(back)).child(next));
        let mut heading = i18n::ui_font();
        heading.family = cm_ui::LAUNCHER_TITLE_FONT.into();
        heading.weight = FontWeight::BOLD;
        let progress = div().flex().items_center().gap(ui.u(18.)).text_size(ui.u(21.)).line_height(ui.u(30.)).text_color(rgb(0x9df7d1))
            .font_weight(FontWeight::SEMIBOLD).child(t("Tour do aplicativo"))
            .child(div().flex_1().flex().gap(ui.u(7.)).children((0..STEPS.len()).map(|i|
                div().flex_1().h(ui.u(5.)).rounded_full().bg(crate::intro::c(0x9df7d1, if i <= step { 1. } else { 0.18 })))))
            .child(tf("{0} de {1}", &[&(step + 1), &STEPS.len()]));
        let card = div().relative().w(ui.u(width)).px(ui.u(42.)).py(ui.u(32.)).rounded(ui.u(28.)).flex().flex_col()
            .border(ui.u(1.5)).border_color(color::white(0.14)).shadow(ui.raised(ui.lift_lg(), 0.24))
            .bg(linear_gradient(115., linear_color_stop(rgb(0x1a3134), 0.), linear_color_stop(rgb(0x121b27), 0.8)))
            .child(progress)
            .child(div().mt(ui.u(14.)).font(heading).text_size(ui.u(38.)).line_height(ui.u(50.)).child(t(title)))
            .child(div().mt(ui.u(8.)).text_size(ui.u(27.)).line_height(ui.u(37.)).text_color(rgb(0xd5e0e7)).child(t(body)))
            .child(div().mt(ui.u(24.)).child(controls));
        let d = ui.u(motion::dist(16.));
        div().id("tour-scrim").absolute().top_0().left_0().size_full().occlude()
            .flex().items_end()
            .when(!shallow, |el| el.justify_center().pb(ui.u(76.)))
            .when(shallow, |el| el.px(base.u(42.)).pb(ui.u(36.))
                .when(dock_left, |el| el.justify_start()).when(!dock_left, |el| el.justify_end()))
            .on_mouse_down(gpui::MouseButton::Right, cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.tour_press(Pad::B, cx);
            }))
            .bg(linear_gradient(180., linear_color_stop(color::shade(0.12), 0.22), linear_color_stop(color::shade(0.73), 1.)))
            .child(card.with_animation(("app-tour", self.vol_anim), motion::out(motion::SMALL), move |el, t| el.opacity(t).top(d * (1. - t))))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_tour_highlights_the_shortcut_steam_and_feedback_controls() {
        let system = settings::system();
        let session = settings::session();
        let rows: Vec<_> = STEPS.iter().filter_map(|(scene, _, _)| scene.setting(&system, &session))
            .map(|d| {
                let category = &system[d.category.unwrap()];
                (category.title, category.sections[d.section].rows[d.row].title)
            }).collect();
        assert_eq!(rows, [("Atalhos", crate::pad_shortcuts::MENU_ROW),
            ("Aparência", settings::SHOW_STEAM_GAMES), (settings::FEEDBACK_CATEGORY, "Relatar um problema")]);
    }
}
