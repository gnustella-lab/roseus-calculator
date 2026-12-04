//! The expression display: editing, key handling and solve wiring.

use std::cell::RefCell;
use std::rc::Rc;

use gtk::prelude::*;

use crate::equation::MathEquation;

/// Callback invoked after each solve.
type SolveHandler = Rc<RefCell<Option<Box<dyn Fn(SolveOutcome)>>>>;

/// Result of evaluating the buffer, ready to render.
#[derive(Clone, Debug)]
pub struct SolveOutcome {
    /// Text to show in the display, or the error message.
    pub text: String,
    /// True when the expression failed to evaluate.
    pub is_error: bool,
    /// `(expression, answer)` when the solve produced a usable result.
    pub history_entry: Option<(String, String)>,
}

#[derive(Clone)]
pub struct MathDisplay {
    pub widget: gtk::Box,
    pub source_view: sourceview::View,
    pub buffer: sourceview::Buffer,
    pub info_view: gtk::TextView,
    pub spinner: gtk::Spinner,
    pub equation: Rc<RefCell<MathEquation>>,
    error_tag: gtk::TextTag,
    on_solve: SolveHandler,
    suppress_change: Rc<std::cell::Cell<bool>>,
}

impl MathDisplay {
    pub fn new(equation: Rc<RefCell<MathEquation>>) -> MathDisplay {
        let widget = gtk::Box::new(gtk::Orientation::Vertical, 0);
        widget.add_css_class("display-container");

        let buffer = sourceview::Buffer::new(None);
        let source_view = sourceview::View::with_buffer(&buffer);
        source_view.set_accepts_tab(false);
        source_view.set_left_margin(14);
        source_view.set_right_margin(14);
        source_view.set_pixels_above_lines(8);
        source_view.set_pixels_below_lines(2);
        source_view.set_justification(gtk::Justification::Right);
        source_view.set_height_request(45);
        source_view.set_width_request(20);
        source_view.set_cursor_visible(true);
        source_view.set_wrap_mode(gtk::WrapMode::WordChar);
        source_view.set_input_hints(
            gtk::InputHints::NO_EMOJI
                | gtk::InputHints::NO_SPELLCHECK
                | gtk::InputHints::INHIBIT_OSK,
        );
        source_view.set_extra_menu(Option::<&gio::MenuModel>::None);

        // Underline tag for the offending token range.
        let error_tag = gtk::TextTag::new(Some("error"));
        error_tag.set_underline(gtk::pango::Underline::Error);
        buffer.tag_table().add(&error_tag);

        let scrolled = gtk::ScrolledWindow::new();
        scrolled.set_hexpand(true);
        scrolled.set_vscrollbar_policy(gtk::PolicyType::Never);
        scrolled.set_child(Some(&source_view));
        scrolled.add_css_class("display-scrolled");
        widget.append(&scrolled);

        let info_box = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        let spinner = gtk::Spinner::new();
        spinner.set_margin_start(12);
        spinner.set_visible(false);
        info_box.append(&spinner);

        let info_view = gtk::TextView::new();
        info_view.set_wrap_mode(gtk::WrapMode::Word);
        info_view.set_can_focus(false);
        info_view.set_editable(false);
        info_view.set_cursor_visible(false);
        info_view.set_left_margin(12);
        info_view.set_right_margin(12);
        info_view.set_hexpand(true);
        info_view.add_css_class("info-view");
        info_box.append(&info_view);
        widget.append(&info_box);

        let display = MathDisplay {
            widget,
            source_view,
            buffer,
            info_view,
            spinner,
            equation,
            error_tag,
            on_solve: Rc::new(RefCell::new(None)),
            suppress_change: Rc::new(std::cell::Cell::new(false)),
        };

        display.install_key_controller();
        display.install_change_handler();
        display.refresh_status();
        display
    }

    pub fn connect_solve<F: Fn(SolveOutcome) + 'static>(&self, callback: F) {
        *self.on_solve.borrow_mut() = Some(Box::new(callback));
    }

    pub fn text(&self) -> String {
        self.buffer
            .text(&self.buffer.start_iter(), &self.buffer.end_iter(), false)
            .to_string()
    }

    pub fn set_text(&self, text: &str) {
        self.suppress_change.set(true);
        self.buffer.set_text(text);
        self.suppress_change.set(false);
    }

    /// Replace the buffer contents and keep focus in the editor.
    pub fn replace_and_focus(&self, text: &str) {
        self.set_text(text);
        let end = self.buffer.end_iter();
        self.buffer.place_cursor(&end);
        self.source_view.grab_focus();
    }

    fn install_change_handler(&self) {
        let equation = self.equation.clone();
        let suppress = self.suppress_change.clone();
        let info_view = self.info_view.clone();
        let status_cache = Rc::new(RefCell::new(String::new()));

        self.buffer.connect_changed(move |buffer| {
            if suppress.get() {
                return;
            }
            let text = buffer
                .text(&buffer.start_iter(), &buffer.end_iter(), false)
                .to_string();
            {
                let mut model = equation.borrow_mut();
                model.text = text;
                model.cursor = buffer.cursor_position() as usize;
            }

            // Live preview: show the running value under the expression without
            // touching what the user typed.
            let preview = equation.borrow_mut().evaluate_preview();
            let status = match preview {
                Some(value) => value,
                None => equation.borrow().base_label.clone(),
            };
            if *status_cache.borrow() != status {
                info_view.buffer().set_text(&status);
                *status_cache.borrow_mut() = status;
            }
        });
    }

    fn install_key_controller(&self) {
        let controller = gtk::EventControllerKey::new();
        controller.set_propagation_phase(gtk::PropagationPhase::Capture);

        let display = self.clone();
        controller.connect_key_pressed(move |_, keyval, _keycode, state| {
            display.handle_key(keyval, state)
        });
        self.source_view.add_controller(controller);
    }

    fn handle_key(&self, keyval: gdk::Key, state: gdk::ModifierType) -> glib::Propagation {
        let ctrl = state.contains(gdk::ModifierType::CONTROL_MASK);
        let alt = state.contains(gdk::ModifierType::ALT_MASK);

        match keyval {
            gdk::Key::Escape if !ctrl && !alt => {
                self.clear();
                glib::Propagation::Stop
            }
            gdk::Key::Delete if ctrl => {
                self.clear();
                glib::Propagation::Stop
            }
            gdk::Key::Return | gdk::Key::KP_Enter => {
                self.solve();
                glib::Propagation::Stop
            }
            gdk::Key::equal | gdk::Key::KP_Equal if !ctrl => {
                // `=` belongs to the syntax when the line defines a function or
                // assigns a variable; otherwise it requests the answer.
                if looks_like_definition(self.text().trim()) {
                    glib::Propagation::Proceed
                } else {
                    self.solve();
                    glib::Propagation::Stop
                }
            }
            gdk::Key::BackSpace if ctrl => {
                self.insert("ans");
                glib::Propagation::Stop
            }
            _ => glib::Propagation::Proceed,
        }
    }

    pub fn clear(&self) {
        self.equation.borrow_mut().clear();
        self.set_text("");
        self.set_status("");
        self.source_view.grab_focus();
    }

    /// Evaluate the buffer, show the answer and report the outcome.
    pub fn solve(&self) {
        let text = self.text();
        if text.trim().is_empty() {
            return;
        }

        self.spinner.set_visible(true);

        let outcome = {
            let mut model = self.equation.borrow_mut();
            model.text = text.clone();
            model.solve()
        };

        self.spinner.set_visible(false);

        if outcome.error.is_some() {
            self.mark_error(outcome.error_start, outcome.error_end);
            self.set_status(&outcome.status);
        } else {
            let base_label = self.equation.borrow().base_label.clone();
            self.clear_error();
            self.set_status(&base_label);
            self.replace_and_focus(&outcome.text);
        }

        let history_entry = if outcome.error.is_none() {
            Some((text, outcome.text.clone()))
        } else {
            None
        };

        let payload = SolveOutcome {
            text: outcome.text.clone(),
            is_error: outcome.error.is_some(),
            history_entry,
        };

        if let Some(callback) = self.on_solve.borrow().as_ref() {
            callback(payload);
        }
    }

    fn mark_error(&self, start: usize, end: usize) {
        self.clear_error();
        let text = self.text();
        let char_count = text.chars().count();
        let start = start.min(char_count);
        let end = end.min(char_count).max(start);
        if start == end {
            return;
        }
        let start_iter = self.buffer.iter_at_offset(byte_offset(&text, start));
        let end_iter = self.buffer.iter_at_offset(byte_offset(&text, end));
        self.buffer
            .apply_tag(&self.error_tag, &start_iter, &end_iter);
    }

    fn clear_error(&self) {
        self.buffer.remove_tag(
            &self.error_tag,
            &self.buffer.start_iter(),
            &self.buffer.end_iter(),
        );
    }

    pub fn set_status(&self, status: &str) {
        self.info_view.buffer().set_text(status);
        if status.is_empty() {
            self.widget.remove_css_class("error");
        } else {
            self.widget.add_css_class("error");
        }
    }

    pub fn refresh_status(&self) {
        let status = {
            let model = self.equation.borrow();
            if model.status.is_empty() {
                model.base_label.clone()
            } else {
                model.status.clone()
            }
        };
        self.set_status(&status);
    }

    /// Insert text at the cursor, replacing any selection.
    pub fn insert(&self, text: &str) {
        self.buffer.insert_at_cursor(text);
        self.source_view.grab_focus();
    }

    pub fn grab_focus(&self) {
        self.source_view.grab_focus();
    }
}

/// Byte offset of the `index`-th character.
fn byte_offset(text: &str, index: usize) -> i32 {
    text.char_indices()
        .nth(index)
        .map(|(offset, _)| offset as i32)
        .unwrap_or(text.len() as i32)
}

/// True when the text is a function definition or variable assignment, so `=`
/// is syntax rather than a solve request.
fn looks_like_definition(text: &str) -> bool {
    let Some(position) = text.find('=') else {
        return false;
    };
    let left = text[..position].trim();
    if left.is_empty() {
        return false;
    }
    let valid_characters = left
        .chars()
        .all(|character| character.is_alphanumeric() || "_() ;".contains(character));
    let starts_with_name = left
        .chars()
        .next()
        .map(|character| character.is_alphabetic() || character == '_')
        .unwrap_or(false);
    valid_characters && starts_with_name
}
