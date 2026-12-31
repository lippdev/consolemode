//! A multiline field for a single draft. Windows/IME offsets are UTF-16,
//! GPUI layouts use UTF-8, and keyboard editing operates on graphemes.
use std::{cell::{Cell, RefCell}, ops::Range, rc::Rc};

use cm_ui::{Ui, color};
use gpui::{Bounds, ClipboardItem, Context, ElementInputHandler, EntityInputHandler,
    HighlightStyle, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels,
    Point, ScrollHandle, StyledText, TextLayout, UTF16Selection, Window, canvas, div,
    fill, point, prelude::*, px, size};
use unicode_segmentation::UnicodeSegmentation;

use crate::home::Console;

pub(crate) const LIMIT: usize = 2000;

#[derive(Default)]
pub(crate) struct Editor {
    text: String,
    anchor: usize,
    head: usize,
    marked: Option<Range<usize>>,
    pub(crate) rejected: bool,
    scroll: ScrollHandle,
    layout: Rc<RefCell<Option<TextLayout>>>,
    reveal: Rc<Cell<bool>>,
}

fn byte_offset(text: &str, utf16: usize) -> usize {
    let mut units = 0;
    for (i, ch) in text.char_indices() {
        units += ch.len_utf16();
        if units > utf16 { return i; }
    }
    text.len()
}

/// GPUI's clipboard writer returns no result. Only discard text after Windows
/// confirms the write, since another app may temporarily own the clipboard.
pub(crate) fn copy_text(text: &str, cx: &mut Context<Console>) -> bool {
    cx.write_to_clipboard(ClipboardItem::new_string(text.to_owned()));
    cx.read_from_clipboard().and_then(|item| item.text()).as_deref() == Some(text)
}

impl Editor {
    pub(crate) fn text(&self) -> &str { &self.text }
    pub(crate) fn count(&self) -> usize { self.text.graphemes(true).count() }
    pub(crate) fn composing(&self) -> bool { self.marked.is_some() }

    fn selection(&self) -> Range<usize> { self.head.min(self.anchor)..self.head.max(self.anchor) }

    fn bytes(&self, range: Range<usize>) -> Range<usize> {
        byte_offset(&self.text, range.start)..byte_offset(&self.text, range.end.max(range.start))
    }

    fn units(&self, bytes: Range<usize>) -> Range<usize> {
        self.text[..bytes.start].encode_utf16().count()..self.text[..bytes.end].encode_utf16().count()
    }

    fn select(&mut self, index: usize, extend: bool) {
        self.head = index;
        if !extend { self.anchor = index; }
        self.reveal.set(true);
    }

    fn reject(&mut self, composing: bool) {
        self.rejected = true;
        // A rejected final commit must not leave the modal waiting for an IME
        // that has already closed. Keep the last valid preedit selected.
        if !composing && let Some(marked) = self.marked.take() {
            self.anchor = marked.start;
            self.select(marked.end, true);
        }
    }

    fn replace(&mut self, range: Option<Range<usize>>, input: &str, composing: bool, selection: Option<Range<usize>>) {
        let range = range.map(|r| self.bytes(r)).or_else(|| self.marked.clone()).unwrap_or_else(|| self.selection());
        // Don't silently truncate a paste or erase the previous selection.
        const BYTE_LIMIT: usize = 64 * 1024;
        if input.len() > BYTE_LIMIT { return self.reject(composing); }
        let mut input = input.replace("\r\n", "\n").replace('\r', "\n").replace('\t', " ");
        input.retain(|c| !c.is_control() || c == '\n');
        let mut next = self.text.clone();
        next.replace_range(range.clone(), &input);
        if next.len() > BYTE_LIMIT || next.graphemes(true).nth(LIMIT).is_some() { return self.reject(composing); }
        self.rejected = false;
        self.text = next;
        self.layout.borrow_mut().take();
        let end = range.start + input.len();
        self.marked = (composing && !input.is_empty()).then_some(range.start..end);
        self.select(end, false);
        if let Some(selected) = selection {
            // The selection supplied by an IME is relative to this composition.
            self.anchor = range.start + byte_offset(&input, selected.start);
            self.head = range.start + byte_offset(&input, selected.end);
        }
    }

    pub(crate) fn insert(&mut self, input: &str) { self.replace(None, input, false, None); }

    fn step(&self, forward: bool) -> usize {
        if forward {
            self.text.grapheme_indices(true).map(|(i, _)| i).find(|&i| i > self.head).unwrap_or(self.text.len())
        } else {
            self.text.grapheme_indices(true).rev().map(|(i, _)| i).find(|&i| i < self.head).unwrap_or(0)
        }
    }

    fn delete(&mut self, forward: bool) {
        if self.selection().is_empty() { self.anchor = self.step(forward); }
        self.insert("");
    }

    fn hit(&self, pos: Point<Pixels>) -> Option<usize> {
        let layout = self.layout.borrow();
        let index = layout.as_ref()?.index_for_position(pos).unwrap_or_else(|i| i).min(self.text.len());
        if index == self.text.len() { return Some(index); }
        Some(self.text.grapheme_indices(true).map(|(i, _)| i).take_while(|&i| i <= index).last().unwrap_or(0))
    }

    fn vertical(&self, down: bool) -> Option<usize> {
        let layout = self.layout.borrow();
        let layout = layout.as_ref()?;
        let caret = layout.position_for_index(self.head)?;
        let line = layout.line_height();
        let next = self.hit(point(caret.x, caret.y + line * if down { 1.5 } else { -0.5 }))?;
        let other = layout.position_for_index(next)?;
        (other.y != caret.y).then_some(next)
    }

    /// Printable characters arrive through EntityInputHandler (including AltGr).
    /// Always consume menu shortcuts while typing. Tab and Esc belong to the form.
    pub(crate) fn key(&mut self, event: &KeyDownEvent, cx: &mut Context<Console>) -> bool {
        if self.composing() { return true; }
        let key = event.keystroke.key.as_str();
        let mods = event.keystroke.modifiers;
        let ctrl = mods.control && !mods.alt;
        match key {
            "escape" | "tab" => return false,
            "a" if ctrl => { self.anchor = 0; self.select(self.text.len(), true); }
            "c" | "x" if ctrl => {
                if !self.selection().is_empty() {
                    let copied = copy_text(&self.text[self.selection()], cx);
                    if key == "x" && copied { self.insert(""); }
                }
            }
            "v" if ctrl => {
                if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) { self.insert(&text); }
            }
            "backspace" | "delete" => self.delete(key == "delete"),
            "enter" => self.insert("\n"),
            "left" | "right" => {
                let right = key == "right";
                let index = if mods.shift || self.selection().is_empty() { self.step(right) }
                    else if right { self.selection().end } else { self.selection().start };
                self.select(index, mods.shift);
            }
            "up" | "down" => {
                if let Some(next) = self.vertical(key == "down") { self.select(next, mods.shift); }
                else { return mods.shift || event.is_held; }
            }
            "home" => self.select(if ctrl { 0 } else { self.text[..self.head].rfind('\n').map_or(0, |i| i+1) }, mods.shift),
            "end" => self.select(if ctrl { self.text.len() } else { self.text[self.head..].find('\n').map_or(self.text.len(), |i| i+self.head) }, mods.shift),
            _ => return true,
        }
        true
    }

    pub(crate) fn view(&self, active: bool, placeholder: &'static str, ui: &Ui, focus: gpui::FocusHandle,
        cx: &mut Context<Console>) -> gpui::AnyElement {
        let empty = self.text.is_empty();
        // A final sentinel gives even an empty last line a real caret position.
        let visible = if empty { placeholder.to_owned() } else { format!("{}\u{200b}", self.text) };
        let highlight = self.marked.clone().unwrap_or_else(|| self.selection());
        let styled = StyledText::new(visible).with_highlights(
            (active && !highlight.is_empty()).then_some((highlight, HighlightStyle {
                background_color: Some(color::accent_alpha(0.36)), ..Default::default()
            })));
        let (layout, last) = (styled.layout().clone(), self.layout.clone());
        let (scroll, reveal, head) = (self.scroll.clone(), self.reveal.clone(), self.head);
        let caret = self.selection().is_empty();
        let caret_width = ui.u(2.5).max(px(1. / cm_ui::device_scale()));
        let entity = cx.entity();
        let overlay = canvas(|_, _, _| (), move |bounds, _, window, cx| {
            *last.borrow_mut() = Some(layout.clone());
            if !active { return; }
            window.handle_input(&focus, ElementInputHandler::new(bounds, entity), cx);
            let Some(pos) = layout.position_for_index(head) else { return };
            let height = layout.line_height();
            if reveal.replace(false) {
                let dy = (bounds.top() - pos.y).max(px(0.)) + (bounds.bottom() - pos.y - height).min(px(0.));
                if dy != px(0.) {
                    scroll.set_offset(point(px(0.), (scroll.offset().y + dy).min(px(0.))));
                    window.request_animation_frame();
                }
            }
            if caret { window.paint_quad(fill(Bounds::new(pos, size(caret_width, height)), color::accent())); }
        }).absolute().top_0().left_0().size_full();
        div().id("feedback-text").relative().size_full().overflow_hidden()
            .p(ui.u(18.)).rounded(ui.u(16.)).border(ui.u(3.)).cursor(gpui::CursorStyle::IBeam)
            .border_color(if active { color::white(0.94) } else { color::white(0.22) })
            .bg(color::black(0.26)).text_color(if empty { color::mute() } else { color::ink() })
            .on_mouse_down(MouseButton::Left, cx.listener(|this, e: &MouseDownEvent, _, cx| {
                if let Some(field) = this.focus_message() {
                    if let Some(index) = field.hit(e.position) { field.select(index, e.modifiers.shift); }
                    cx.notify();
                }
            }))
            .on_mouse_move(cx.listener(|this, e: &MouseMoveEvent, _, cx| {
                if e.pressed_button == Some(MouseButton::Left) && let Some(field) = this.active_message()
                    && let Some(index) = field.hit(e.position) && index != field.head {
                    field.select(index, true);
                    cx.notify();
                }
            }))
            .child(div().relative().size_full().overflow_hidden()
                .child(div().id("feedback-scroll").size_full().overflow_y_scroll().track_scroll(&self.scroll)
                    .child(styled))
                .child(overlay))
            .into_any_element()
    }
}

impl EntityInputHandler for Console {
    fn text_for_range(&mut self, range_utf16: Range<usize>, actual_range: &mut Option<Range<usize>>,
        _: &mut Window, _: &mut Context<Self>) -> Option<String> {
        let field = self.active_message()?;
        let bytes = field.bytes(range_utf16);
        *actual_range = Some(field.units(bytes.clone()));
        Some(field.text[bytes].to_owned())
    }

    fn selected_text_range(&mut self, _: bool, _: &mut Window, _: &mut Context<Self>) -> Option<UTF16Selection> {
        let field = self.active_message()?;
        Some(UTF16Selection { range: field.units(field.selection()), reversed: field.head < field.anchor })
    }

    fn set_selected_text_range(&mut self, range: Range<usize>, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(field) = self.active_message() {
            let bytes = field.bytes(range);
            field.anchor = bytes.start;
            field.select(bytes.end, true);
            window.notify_text_selection_changed(self.focus_handle());
            cx.notify();
        }
    }

    fn text_length_utf16(&mut self, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        Some(self.active_message()?.text.encode_utf16().count())
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        let field = self.message()?;
        Some(field.units(field.marked.clone()?))
    }

    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(field) = self.active_message() {
            field.marked = None;
            window.notify_text_input_changed(self.focus_handle());
            cx.notify();
        }
    }

    fn replace_text_in_range(&mut self, range: Option<Range<usize>>, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(field) = self.active_message() {
            field.replace(range, text, false, None);
            window.notify_text_input_changed(self.focus_handle());
            cx.notify();
        }
    }

    fn replace_and_mark_text_in_range(&mut self, range: Option<Range<usize>>, text: &str,
        selection: Option<Range<usize>>, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(field) = self.active_message() {
            field.replace(range, text, true, selection);
            window.notify_text_input_changed(self.focus_handle());
            cx.notify();
        }
    }

    fn bounds_for_range(&mut self, range: Range<usize>, bounds: Bounds<Pixels>, _: &mut Window,
        _: &mut Context<Self>) -> Option<Bounds<Pixels>> {
        let field = self.active_message()?;
        let layout = field.layout.borrow();
        let Some(layout) = layout.as_ref() else { return Some(bounds) };
        let bytes = field.bytes(range);
        let start = layout.position_for_index(bytes.start)?;
        let end = layout.position_for_index(bytes.end).unwrap_or(start);
        Some(Bounds::new(start, size((end.x - start.x).max(px(1.)), end.y - start.y + layout.line_height())))
    }

    fn character_index_for_point(&mut self, pos: Point<Pixels>, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        let field = self.active_message()?;
        let index = field.hit(pos)?;
        Some(field.units(index..index).start)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ime_selection_is_relative_and_replaces_the_previous_composition() {
        let mut field = Editor::default();
        field.insert("🎮 ");
        field.replace(None, "にほ", true, Some(1..2));
        assert_eq!(field.units(field.selection()), 4..5);
        field.replace(None, "日本", true, Some(2..2));
        field.insert("日本語");
        assert!(!field.composing());
        assert_eq!(field.text(), "🎮 日本語");
        field.replace(Some(3..6), "ㅎ", true, None);
        field.replace(None, "한", true, Some(1..1));
        field.insert("한글");
        assert_eq!(field.text(), "🎮 한글");
        assert_eq!(field.bytes(1..2), 0..4);
        assert_eq!(field.bytes(9..10), field.text.len()..field.text.len());
    }

    #[test]
    fn editing_preserves_graphemes_and_multiline_pastes() {
        let mut field = Editor::default();
        field.insert("遊戲\r\n音频\te\u{301}👨‍👩‍👦");
        assert_eq!(field.count(), 8);
        field.delete(false);
        field.delete(false);
        assert_eq!(field.text(), "遊戲\n音频 ");
        field.select(0, false);
        field.delete(true);
        assert_eq!(field.text(), "戲\n音频 ");
        field.select(field.text.len(), true);
        field.insert("áudio");
        assert_eq!(field.text(), "áudio");
    }

    #[test]
    fn oversize_ime_commit_never_traps_the_editor_in_composition() {
        let mut field = Editor::default();
        field.insert(&"字".repeat(LIMIT - 1));
        field.replace(None, "に", true, None);
        field.insert("日本語");
        assert!(field.rejected && !field.composing());
        assert_eq!(&field.text[field.selection()], "に");
        field.insert("日");
        assert_eq!(field.count(), LIMIT);
        assert!(!field.rejected);
    }

    #[test]
    fn an_oversize_paste_does_not_destroy_the_selection_or_split_characters() {
        let mut field = Editor::default();
        field.insert("画面");
        field.select(0, true);
        field.insert(&"🕹️".repeat(LIMIT + 1));
        assert!(field.rejected);
        assert_eq!(&field.text[field.selection()], "画面");
        field.insert(&"あ".repeat(LIMIT));
        assert_eq!(field.count(), LIMIT);
        assert!(!field.rejected);
    }
}
