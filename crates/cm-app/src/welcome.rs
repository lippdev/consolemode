use std::path::PathBuf;

use cm_platform::steam::Game;
use cm_ui::{Ui, color, glyph};
use gpui::{
    Context, Div, ImageSource, ObjectFit, div, img, linear_color_stop, linear_gradient, prelude::*,
};

use crate::{
    home::{Console, Item, ROW_X, ago},
    i18n::{t, tf},
    input::Pad,
    sound::Sound,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WelcomeTarget {
    Game(usize),
    Session,
    Controller,
}

fn recent_games(items: &[Item], enabled: bool) -> Vec<(usize, &Game)> {
    if !enabled {
        return Vec::new();
    }
    let mut games: Vec<_> = items
        .iter()
        .enumerate()
        .filter_map(|(index, item)| match item {
            Item::Game(game, _) if game.last_played != 0 => Some((index, game)),
            _ => None,
        })
        .collect();
    games.sort_by_key(|(_, game)| std::cmp::Reverse(game.last_played));
    let mut seen = std::collections::HashSet::new();
    games.retain(|(_, game)| seen.insert(game.app_id));
    games.truncate(3);
    games
}

fn next_target(current: Option<WelcomeTarget>, key: Pad, games: usize) -> Option<WelcomeTarget> {
    use WelcomeTarget::{Controller, Game, Session};
    match (current, key) {
        (None, Pad::Down) => Some(if games == 0 { Session } else { Game(0) }),
        (_, Pad::B) | (Some(Game(_)), Pad::Up) => None,
        (Some(Game(i)), Pad::Left) => Some(Game(i.saturating_sub(1))),
        (Some(Game(i)), Pad::Right) if i + 1 < games => Some(Game(i + 1)),
        (Some(Game(i)), Pad::Down) => Some(if i < 2 { Session } else { Controller }),
        (Some(Session), Pad::Right) => Some(Controller),
        (Some(Controller), Pad::Left) => Some(Session),
        (Some(Session), Pad::Up) => (games > 0).then_some(Game(0)),
        (Some(Controller), Pad::Up) => games.checked_sub(1).map(Game),
        _ => current,
    }
}

impl Console {
    pub(crate) fn welcome_press(&mut self, key: Pad, cx: &mut Context<Self>) -> bool {
        if self.welcome_target.is_none() && key != Pad::Down {
            return false;
        }
        if key == Pad::A {
            if let Some(target) = self.welcome_target {
                self.open_welcome_target(target, cx);
            }
            return true;
        }
        if !matches!(key, Pad::Up | Pad::Down | Pad::Left | Pad::Right | Pad::B) {
            return false;
        }
        let games = recent_games(&self.items, self.config.show_steam_games).len();
        let next = next_target(self.welcome_target, key, games);
        if next != self.welcome_target {
            self.welcome_target = next;
            let section = usize::from(games > 0 && matches!(next, Some(WelcomeTarget::Session | WelcomeTarget::Controller)));
            self.welcome_scroll.scroll_to_item(section);
            self.sounds.play(if next.is_some() { Sound::Move } else { Sound::Back });
            cx.notify();
        }
        true
    }

    fn open_welcome_target(&mut self, target: WelcomeTarget, cx: &mut Context<Self>) {
        match target {
            WelcomeTarget::Game(slot) => {
                if let Some(&(index, _)) = recent_games(&self.items, self.config.show_steam_games).get(slot) {
                    self.click_card_focus(index, cx);
                    self.start_launch(cx);
                }
            }
            WelcomeTarget::Session => self.set_tab(1, cx),
            WelcomeTarget::Controller => {
                let opened = std::env::var_os("SystemRoot").is_some_and(|root| {
                    let system = PathBuf::from(root).join("System32");
                    std::process::Command::new(system.join("control.exe"))
                        .arg(system.join("joy.cpl"))
                        .current_dir(&system)
                        .spawn()
                        .is_ok()
                });
                if !opened {
                    self.show_toast(t("Não foi possível abrir o teste de controle do Windows"), cx);
                }
            }
        }
    }

    pub(crate) fn welcome(&self, ui: &Ui, cx: &mut Context<Self>) -> Div {
        let games = recent_games(&self.items, self.config.show_steam_games);
        let mut content = div()
            .id("welcome-panel")
            .absolute()
            .left(ui.u(ROW_X))
            .right(ui.u(96.))
            .top(ui.u(442.))
            .bottom(ui.u(116.))
            .overflow_y_scroll()
            .track_scroll(&self.welcome_scroll)
            .flex()
            .flex_col()
            .gap(ui.u(36.))
            .pb(ui.u(4.));
        let session = self.welcome_session(ui, cx);
        if games.is_empty() {
            content = content.child(session).child(
                div()
                    .flex_none()
                    .flex()
                    .flex_col()
                    .gap(ui.u(17.))
                    .child(heading(ui, t("Jogos recentes")))
                    .child(
                        panel(ui, false)
                            .flex()
                            .items_center()
                            .gap(ui.u(20.))
                            .child(icon_box(ui, glyph::SPORTS_ESPORTS))
                            .child(
                                div()
                                    .min_w_0()
                                    .child(title(ui, t("Nenhum jogo recente para mostrar")))
                                    .child(detail(
                                        ui,
                                        if self.config.show_steam_games {
                                            t("Os jogos da Steam aparecem aqui quando há histórico disponível.")
                                        } else {
                                            t("Ative os jogos da Steam em Sistema → Aparência para ver o histórico aqui.")
                                        },
                                    )),
                            ),
                    ),
            );
        } else {
            let height = (ui.design.height - 880.).clamp(162., 264.);
            let cards = games.iter().enumerate().map(|(slot, (_, game))| {
                let target = WelcomeTarget::Game(slot);
                let focused = self.welcome_target == Some(target);
                let radius = ui.u(20.);
                div()
                    .id(("welcome-game", slot))
                    .relative()
                    .flex_none()
                    .min_w_0()
                    .w(ui.u((ui.design.width - ROW_X - 96. - 48.) / 3.))
                    .h(ui.u(height))
                    .rounded(radius)
                    .overflow_hidden()
                    .bg(color::panel_solid())
                    .border(ui.u(if focused { 3. } else { 1. }))
                    .border_color(if focused { color::focus() } else { color::white(0.19) })
                    .hover(|s| s.border_color(color::focus()))
                    .cursor_pointer()
                    .children(game.hero.as_ref().map(|art| {
                        img(ImageSource::from(art.clone()))
                            .absolute()
                            .top_0()
                            .left_0()
                            .size_full()
                            .object_fit(ObjectFit::Cover)
                            .rounded(radius)
                    }))
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .size_full()
                            .rounded(radius)
                            .bg(linear_gradient(
                                0.,
                                linear_color_stop(color::shade(0.98), 0.),
                                linear_color_stop(color::shade(0.), 0.75),
                            )),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(ui.u(22.))
                            .right(ui.u(22.))
                            .bottom(ui.u(16.))
                            .child(title(ui, game.name.clone()))
                            .child(detail(ui, tf("Jogado {0}", &[&ago(game.last_played, self.now)]))),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| this.open_welcome_target(target, cx)))
            });
            content = content
                .child(
                    div()
                        .flex_none()
                        .flex()
                        .flex_col()
                        .gap(ui.u(17.))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap(ui.u(18.))
                                .child(heading(ui, t("Jogados recentemente")))
                                .child(detail(ui, t("Biblioteca Steam"))),
                        )
                        .child(div().flex().gap(ui.u(24.)).children(cards)),
                )
                .child(session);
        }
        div().absolute().size_full().child(content)
    }

    fn welcome_session(&self, ui: &Ui, cx: &mut Context<Self>) -> Div {
        let session_focus = self.welcome_target == Some(WelcomeTarget::Session);
        let pad_focus = self.welcome_target == Some(WelcomeTarget::Controller);
        let value = |name, value, icon| {
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .gap(ui.u(18.))
                .child(icon_box(ui, icon))
                .child(div().min_w_0().child(detail(ui, name)).child(title(ui, value)))
        };
        div()
            .flex_none()
            .flex()
            .items_start()
            .gap(ui.u(32.))
            .child(
                div()
                    .id("welcome-session")
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(ui.u(17.))
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| this.open_welcome_target(WelcomeTarget::Session, cx)))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(ui.u(12.))
                            .child(heading(ui, t("Sua sessão")))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(ui.u(5.))
                                    .text_size(ui.u(23.))
                                    .text_color(color::accent())
                                    .child(t("Ajustar em Sessão"))
                                    .child(ui.icon(glyph::CHEVRON_RIGHT, 19., color::accent())),
                            ),
                    )
                    .child(
                        panel(ui, session_focus)
                            .flex()
                            .items_center()
                            .gap(ui.u(24.))
                            .child(value(t("Tela de jogo"), self.setup_text(0, 0), glyph::TV))
                            .child(div().flex_none().w(ui.u(1.)).h(ui.u(68.)).bg(color::white(0.19)))
                            .child(value(t("Saída de áudio"), self.setup_text(2, 0), glyph::VOLUME_UP)),
                    ),
            )
            .child(
                div()
                    .id("welcome-controller")
                    .w(ui.u(556.))
                    .flex_none()
                    .flex()
                    .flex_col()
                    .gap(ui.u(17.))
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| this.open_welcome_target(WelcomeTarget::Controller, cx)))
                    .child(heading(ui, t("Controle")))
                    .child(
                        panel(ui, pad_focus)
                            .flex()
                            .items_center()
                            .gap(ui.u(18.))
                            .child(icon_box(ui, glyph::SPORTS_ESPORTS))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .child(title(ui, t("Testar controle")))
                                    .child(detail(ui, t("Abre o teste de controle do Windows."))),
                            )
                            .child(ui.icon(glyph::CHEVRON_RIGHT, 22., color::accent())),
                    ),
            )
    }
}

fn panel(ui: &Ui, focused: bool) -> Div {
    div()
        .min_h(ui.u(132.))
        .px(ui.u(24.))
        .py(ui.u(22.))
        .rounded(ui.u(18.))
        .bg(color::white(if focused { 0.12 } else { 0.065 }))
        .border(ui.u(if focused { 3. } else { 1. }))
        .border_color(if focused { color::focus() } else { color::white(0.16) })
}

fn icon_box(ui: &Ui, icon: char) -> Div {
    div()
        .flex_none()
        .size(ui.u(62.))
        .rounded(ui.u(14.))
        .bg(color::accent_alpha(0.16))
        .flex()
        .items_center()
        .justify_center()
        .child(ui.icon(icon, 30., color::accent()))
}

fn heading(ui: &Ui, text: &str) -> Div {
    div()
        .font_family(cm_ui::LAUNCHER_TITLE_FONT)
        .font_weight(gpui::FontWeight::BOLD)
        .text_size(ui.u(39.))
        .line_height(ui.u(47.))
        .child(text.to_string())
}

fn title(ui: &Ui, text: impl Into<gpui::SharedString>) -> Div {
    div()
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .text_size(ui.u(32.))
        .line_height(ui.u(37.))
        .truncate()
        .child(text.into())
}

fn detail(ui: &Ui, text: impl Into<gpui::SharedString>) -> Div {
    div()
        .text_size(ui.u(24.))
        .line_height(ui.u(29.))
        .text_color(color::mute())
        .child(text.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(app_id: u32, last_played: u64) -> Item {
        Item::Game(Game {
            app_id, last_played, name: format!("Game {app_id}"),
            hero: None, hero_blur: None, logo: None, cover: None,
        }, None)
    }

    #[test]
    fn recent_games_respect_the_preference_and_do_not_follow_custom_row_order() {
        let items = [Item::Welcome, game(1, 52), game(2, 0), game(3, 50), game(1, 55), game(4, 60), game(5, 10)];
        assert!(recent_games(&items, false).is_empty());
        let recent = recent_games(&items, true);
        assert_eq!(recent.iter().map(|(index, _)| *index).collect::<Vec<_>>(), [5, 4, 3]);
        assert!(recent_games(&items[..1], true).is_empty());
        assert!(recent_games(&[game(2, 0)], true).is_empty());
    }

    #[test]
    fn welcome_navigation_enters_and_leaves_without_changing_launcher_selection() {
        use WelcomeTarget::{Controller, Game, Session};
        assert_eq!(next_target(None, Pad::Right, 3), None);
        assert_eq!(next_target(None, Pad::Down, 3), Some(Game(0)));
        assert_eq!(next_target(Some(Game(0)), Pad::Up, 3), None);
        assert_eq!(next_target(Some(Game(2)), Pad::Right, 3), Some(Game(2)));
        assert_eq!(next_target(Some(Game(2)), Pad::Down, 3), Some(Controller));
        assert_eq!(next_target(Some(Controller), Pad::Up, 3), Some(Game(2)));
        assert_eq!(next_target(None, Pad::Down, 0), Some(Session));
        assert_eq!(next_target(Some(Session), Pad::Right, 0), Some(Controller));
        assert_eq!(next_target(Some(Controller), Pad::Up, 0), None);
        assert_eq!(next_target(Some(Session), Pad::B, 3), None);
    }

    #[test]
    fn down_from_the_second_game_reaches_session_with_two_visible_games() {
        assert_eq!(
            next_target(Some(WelcomeTarget::Game(1)), Pad::Down, 2),
            Some(WelcomeTarget::Session)
        );
    }
}
