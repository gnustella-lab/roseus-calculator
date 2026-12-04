//! The expression display: a GtkSource view plus an info/status line.

use gtk::prelude::*;

use crate::equation::MathEquation;

pub struct MathDisplay {
    pub widget: gtk::Box,
    pub source_view: sourceview::View,
    pub buffer: sourceview::Buffer,
    pub info_view: gtk::TextView,
    pub spinner: gtk::Spinner,
    pub completion_visible: std::rc::Rc<std::cell::Cell<bool>>,
}

// All fields are refcounted GObjects (or an Rc), so cloning is cheap and
// shares the same underlying widgets. This mirrors how Vala passes objects.
impl Clone for MathDisplay {
    fn clone(&self) -> Self {
        MathDisplay {
            widget: self.widget.clone(),
            source_view: self.source_view.clone(),
            buffer: self.buffer.clone(),
            info_view: self.info_view.clone(),
            spinner: self.spinner.clone(),
            completion_visible: self.completion_visible.clone(),
        }
    }
}

impl MathDisplay {
    pub fn new(equation: &std::cell::RefCell<MathEquation>) -> MathDisplay {
        let widget = gtk::Box::new(gtk::Orientation::Vertical, 0);
        widget.add_css_class("mathdisplay");

        let buffer = sourceview::Buffer::new(None);
        let source_view = sourceview::View::with_buffer(&buffer);
        source_view.set_accepts_tab(false);
        source_view.set_left_margin(14);
        source_view.set_right_margin(14);
        source_view.set_pixels_above_lines(8);
        source_view.set_pixels_below_lines(2);
        source_view.set_justification(gtk::Justification::Left);
        source_view.set_width_request(20);
        source_view.set_height_request(45);
        source_view.set_input_hints(
            gtk::InputHints::NO_EMOJI
                | gtk::InputHints::NO_SPELLCHECK
                | gtk::InputHints::INHIBIT_OSK,
        );
        source_view.set_direction(gtk::TextDirection::Ltr);
        source_view.set_extra_menu(Option::<&gtk::gio::MenuModel>::None);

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
        info_view.set_left_margin(12);
        info_view.set_right_margin(12);
        info_view.set_hexpand(true);
        info_view.add_css_class("info-view");
        info_box.append(&info_view);
        widget.append(&info_box);

        // Keep the model and the widget text in sync when the model changes.
        let display = MathDisplay {
            widget,
            source_view,
            buffer,
            info_view,
            spinner,
            completion_visible: std::rc::Rc::new(std::cell::Cell::new(false)),
        };
        display.sync_from_model(equation);
        display
    }

    pub fn sync_from_model(&self, equation: &std::cell::RefCell<MathEquation>) {
        let model = equation.borrow();
        if self
            .buffer
            .text(&self.buffer.start_iter(), &self.buffer.end_iter(), false)
            != model.text
        {
            self.buffer.set_text(&model.text);
        }
        if model.status.is_empty() {
            self.info_view.buffer().set_text(&model.base_label);
        } else {
            self.info_view.buffer().set_text(&model.status);
        }
    }

    /// Read the editor text back into the model before a solve.
    pub fn sync_to_model(&self, equation: &std::cell::RefCell<MathEquation>) {
        let text = self
            .buffer
            .text(&self.buffer.start_iter(), &self.buffer.end_iter(), false)
            .to_string();
        let mut model = equation.borrow_mut();
        if model.text != text {
            model.text = text;
        }
    }

    pub fn text(&self) -> String {
        self.buffer
            .text(&self.buffer.start_iter(), &self.buffer.end_iter(), false)
            .to_string()
    }

    pub fn set_text(&self, text: &str) {
        self.buffer.set_text(text);
    }

    pub fn set_status(&self, status: &str) {
        self.info_view.buffer().set_text(status);
        if status.is_empty() {
            self.widget.remove_css_class("error");
        } else {
            self.widget.add_css_class("error");
        }
    }

    pub fn set_busy(&self, busy: bool) {
        self.spinner.set_visible(busy);
        let margin = if busy { 0 } else { 12 };
        self.info_view.set_left_margin(margin);
        self.info_view.set_right_margin(margin);
    }

    /// Cheap handle sharing the same widgets (for callbacks).
    pub fn clone_for_buttons(&self) -> MathDisplay {
        self.clone()
    }

    pub fn grab_focus(&self) {
        self.source_view.grab_focus();
    }

    pub fn set_enable_osk(&self, enable: bool) {
        let mut hints = self.source_view.input_hints();
        if enable {
            hints.remove(gtk::InputHints::INHIBIT_OSK);
        } else {
            hints.insert(gtk::InputHints::INHIBIT_OSK);
        }
        self.source_view.set_input_hints(hints);
    }

    pub fn connect_changed<F: Fn() + 'static>(&self, callback: F) {
        self.buffer.connect_changed(move |_| callback());
    }
}
