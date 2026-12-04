//! Calculation history view.

use gtk::prelude::*;

pub struct HistoryView {
    pub widget: gtk::ScrolledWindow,
    pub list: gtk::ListBox,
}

impl HistoryView {
    pub fn new() -> HistoryView {
        let list = gtk::ListBox::new();
        list.set_selection_mode(gtk::SelectionMode::None);
        list.add_css_class("history-view");

        let scrolled = gtk::ScrolledWindow::new();
        scrolled.set_child(Some(&list));
        scrolled.set_vexpand(true);
        scrolled.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);

        HistoryView {
            widget: scrolled,
            list,
        }
    }

    pub fn insert_entry(&self, equation: &str, answer: &str) {
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        row.set_margin_top(6);
        row.set_margin_bottom(6);
        row.set_margin_start(12);
        row.set_margin_end(12);

        let equation_label = gtk::Label::new(Some(equation));
        equation_label.set_xalign(0.0);
        equation_label.set_hexpand(true);
        equation_label.set_ellipsize(gtk::pango::EllipsizeMode::End);
        row.append(&equation_label);

        let answer_label = gtk::Label::new(Some(answer));
        answer_label.set_xalign(1.0);
        answer_label.add_css_class("history-answer");
        row.append(&answer_label);

        self.list.append(&row);
    }

    pub fn clear(&self) {
        while let Some(child) = self.list.first_child() {
            self.list.remove(&child);
        }
    }

    pub fn entries(&self) -> usize {
        let mut count = 0;
        let mut child = self.list.first_child();
        while let Some(current) = child {
            count += 1;
            child = current.next_sibling();
        }
        count
    }
}
