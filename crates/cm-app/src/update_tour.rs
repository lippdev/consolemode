//! The update tour and the illustrated summary share one set of release notes.
//! The preview reads live values. Only "Show in app" navigates, and it never
//! activates a row, starts a launcher, checks for updates or sends a report.
use super::{Changelog, Console, Entry};
use crate::{home::Item, i18n::{self, t}, input::Pad, intro::c,
    settings::{self, Category, Destination, Section, Value}, sound::Sound};
use cm_ui::{Glyph, Ui, color, glyph};
use gpui::{Context, Div, FontWeight, ImageSource, div, img, linear_color_stop, linear_gradient, prelude::*, rgb};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stop { Language, Feedback, Window, Steam, Launcher, Displays, Updates }

impl Stop {
    pub(crate) fn setting(self, system: &[Category], session: &[Section]) -> Option<Destination> {
        let (category, section, row) = match self {
            Self::Language => (Some("Idioma"), "Idioma", "Idioma"),
            Self::Feedback => (Some(settings::FEEDBACK_CATEGORY), "Feedback", "Relatar um problema"),
            Self::Window => (Some("Aparência"), settings::WINDOW_SECTION, settings::WINDOW_MODE),
            Self::Steam => (Some("Aparência"), "Início", settings::SHOW_STEAM_GAMES),
            Self::Displays => (None, "Telas", "Confirmar a imagem em toda sessão"),
            Self::Updates => (Some("Atualizações"), "Software", settings::CHECK_AT_START),
            Self::Launcher => return None,
        };
        Destination::find(system, session, category, section, row)
    }

    fn label(self) -> &'static str {
        match self {
            Self::Steam | Self::Displays | Self::Updates => t("Correção"),
            _ => t("Novidade"),
        }
    }
}

#[derive(Clone, Copy)]
enum Target { Setting(Destination), Launcher(usize) }

impl Console {
    fn update_target(&self, stop: Stop) -> Option<Target> {
        if stop != Stop::Launcher {
            return stop.setting(&self.system, &self.session).map(Target::Setting);
        }
        let current = self.items.iter().position(|i| matches!(i, Item::Launcher(l) if l.is_default(&self.config)));
        current.or_else(|| self.items.iter().position(|i| matches!(i, Item::Launcher(_)))).map(Target::Launcher)
    }

    pub(super) fn visit_update_stop(&mut self, stop: Stop, cx: &mut Context<Self>) {
        let Some(target) = self.update_target(stop) else { return };
        self.whats_new = None;
        match target {
            Target::Setting(dest) => {
                self.focus_destination(dest);
                self.sounds.play(Sound::Confirm);
            }
            Target::Launcher(index) => self.show_default_launcher_option(index, cx),
        }
        cx.notify();
    }

    pub(super) fn update_guide(&self, ui: &Ui, dialog: &Changelog, position: f32, cx: &mut Context<Self>) -> Div {
        let index = position.round() as usize;
        let entry = &dialog.entries[index];
        let Some(stop) = entry.stop else { return dialog.content(ui, position) };
        let target = self.update_target(stop);
        let offset = (index as f32 - position) * 2.;
        let mut face = i18n::ui_font();
        face.family = cm_ui::LAUNCHER_TITLE_FONT.into();
        face.weight = FontWeight::BOLD;
        let tint = entry.tint;
        let accent = rgb(tint);
        let label = div().flex().items_center().gap(ui.u(15.))
            .child(ui.icon(entry.icon, 36., accent.into()))
            .child(div().text_color(accent).text_size(ui.u(22.)).line_height(ui.u(32.))
                .font_weight(FontWeight::SEMIBOLD).child(stop.label().to_uppercase()))
            .child(div().ml(ui.u(6.)).flex().gap(ui.u(7.)).children((0..dialog.entries.len()).map(|i|
                div().w(ui.u(if i == index { 38. } else { 14. })).h(ui.u(6.)).rounded_full()
                    .bg(c(tint, if i <= index { 1. } else { 0.22 })))));
        let mut words = div().w(ui.u(638.)).flex().flex_col().gap(ui.u(17.)).items_start()
            .child(label)
            .child(div().w_full().font(face).text_size(ui.u(39.)).line_height(ui.u(50.)).child(entry.heading.clone()))
            .child(div().w_full().text_size(ui.u(29.)).line_height(ui.u(39.)).text_color(rgb(0xd6e0ea)).child(entry.body.clone()));
        if target.is_some() {
            words = words.child(div().id("guide-destination").cursor_pointer().mt(ui.u(6.))
                .flex().items_center().gap(ui.u(13.)).rounded_full().px(ui.u(22.)).h(ui.u(60.))
                .bg(c(tint, 0.1)).hover(move |s| s.bg(c(tint, 0.20))).active(move |s| s.bg(c(tint, 0.28)))
                .text_size(ui.u(25.)).font_weight(FontWeight::SEMIBOLD).text_color(accent)
                .child(ui.pad_button(Glyph::Text("Y"))).child(t("Ver no app"))
                .child(ui.icon(glyph::CHEVRON_RIGHT, 24., accent.into()))
                .on_click(cx.listener(move |this, _, _, cx| {
                    if this.whats_new.as_ref().is_some_and(|d| d.guided && d.page == index) {
                        this.whats_new_press(Pad::Y, cx);
                    }
                })));
        }
        let mut body = div().relative().left(ui.u(offset * 26.)).opacity((1. - offset.abs()).clamp(0., 1.))
            .size_full().flex().items_center().justify_between().px(ui.u(60.)).child(words);
        if let Some(target) = target { body = body.child(self.preview_destination(ui, entry, target)); }
        div().w_full().h(ui.u(super::ROW * super::PER_PAGE as f32)).mt(ui.u(12.)).mb(ui.u(10.))
            .overflow_hidden().child(body)
    }

    fn preview_destination(&self, ui: &Ui, entry: &Entry, target: Target) -> Div {
        let tint = entry.tint;
        let mut pane = div().w(ui.u(626.)).min_h(ui.u(310.)).px(ui.u(32.)).py(ui.u(28.)).rounded(ui.u(26.))
            .border(ui.u(1.5)).border_color(c(tint, 0.16))
            .bg(linear_gradient(135., linear_color_stop(c(tint, 0.14), 0.), linear_color_stop(c(tint, 0.035), 1.)))
            .flex().flex_col().justify_center().gap(ui.u(22.));
        let path = |text: String| div().text_size(ui.u(25.)).line_height(ui.u(33.)).font_weight(FontWeight::MEDIUM)
            .text_color(rgb(tint)).child(text);
        let focus = |label: &'static str| div().px(ui.u(23.)).py(ui.u(18.)).min_h(ui.u(90.)).w_full()
            .flex().items_center().gap(ui.u(18.)).rounded(ui.u(17.)).bg(color::white(0.08))
            .border(ui.u(2.5)).border_color(color::white(0.9))
            .child(div().flex_1().min_w_0().text_size(ui.u(28.)).line_height(ui.u(36.)).font_weight(FontWeight::SEMIBOLD).child(label));
        let detail = |text: &'static str| div().text_size(ui.u(24.)).line_height(ui.u(32.)).text_color(color::mute()).child(text);
        match target {
            Target::Launcher(i) => {
                let Item::Launcher(launcher) = &self.items[i] else { return pane };
                let mut name = div().flex().items_center().gap(ui.u(17.))
                    .text_size(ui.u(29.)).font_weight(FontWeight::SEMIBOLD);
                if let Some(icon) = launcher.icon.as_ref() {
                    name = name.child(img(ImageSource::Render(icon.clone())).size(ui.u(56.)).flex_none());
                }
                let mut option = focus(t("Usar como iniciador padrão"));
                if launcher.is_default(&self.config) { option = option.child(ui.icon(glyph::CHECK_CIRCLE, 34., rgb(tint).into())); }
                pane.child(path(format!("{}   ›   {}", t("Início"), t("Opções"))))
                    .child(name.child(div().flex_1().min_w_0().truncate().child(launcher.shown_name())))
                    .child(option)
            }
            Target::Setting(dest) => {
                let (parent, section) = match dest.category {
                    Some(i) => {
                        let category = &self.system[i];
                        (format!("{}   ›   {}", t("Sistema"), t(category.title)), &category.sections[dest.section])
                    }
                    None => (t("Sessão").to_string(), &self.session[dest.section]),
                };
                let row = &section.rows[dest.row];
                let breadcrumb = if dest.category.is_some_and(|i| self.system[i].title == section.title) {
                    parent
                } else { format!("{parent}   ›   {}", t(section.title)) };
                let mut selected = focus(t(row.title));
                selected = match &row.value {
                    Value::Toggle(on) => selected.child(ui.toggle(*on)),
                    Value::Choice(..) => {
                        let value = row.value.text().unwrap_or_default();
                        let label = if entry.stop == Some(Stop::Language) { value } else { t(value) };
                        selected.child(div().font(i18n::picker_font(value).unwrap_or_else(i18n::ui_font))
                            .max_w(ui.u(243.)).text_size(ui.u(24.)).line_height(ui.u(31.)).child(label))
                            .child(ui.icon(glyph::EXPAND_MORE, 30., color::mute()))
                    }
                    _ => selected.child(ui.icon(glyph::CHEVRON_RIGHT, 30., color::mute())),
                };
                pane = pane.child(path(breadcrumb)).child(selected);
                match entry.stop {
                    Some(Stop::Language) => pane.child(div().flex().items_center().justify_between()
                        .text_size(ui.u(23.)).line_height(ui.u(35.)).children(i18n::LANGUAGES.iter()
                            .filter(|(code, _)| matches!(*code, "ja-JP" | "ko-KR" | "zh-CN" | "zh-TW"))
                            .map(|&(_, lang)| div().font(i18n::picker_font(lang).unwrap_or_else(i18n::ui_font)).child(lang)))),
                    Some(Stop::Feedback) => pane.child(detail(t("Você pode revisar e editar o rascunho no GitHub. Depois de publicado, ele fica visível para todos."))),
                    _ => pane.child(detail(t(row.desc))),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_settings_resolve_by_name_after_reordering_and_match_the_preview() {
        let mut system = settings::system();
        let session = settings::session();
        system.reverse();
        for (stop, title) in [
            (Stop::Language, "Idioma"), (Stop::Feedback, "Relatar um problema"),
            (Stop::Window, settings::WINDOW_MODE),
            (Stop::Steam, settings::SHOW_STEAM_GAMES), (Stop::Displays, "Confirmar a imagem em toda sessão"),
            (Stop::Updates, settings::CHECK_AT_START),
        ] {
            let d = stop.setting(&system, &session).unwrap();
            let sections = d.category.map_or(&session, |c| &system[c].sections);
            let row = &sections[d.section].rows[d.row];
            assert_eq!(row.title, title);
            assert!(row.value.is_interactive());
        }
        assert!(Stop::Language.setting(&[], &session).is_none());
        assert!(Stop::Displays.setting(&system, &[]).is_none());
    }
}
