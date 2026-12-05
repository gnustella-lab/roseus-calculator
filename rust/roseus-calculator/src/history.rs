//! Calculation history view.

use gtk::prelude::*;

#[derive(Clone)]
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

    /// Pares `(equação, resposta)` na ordem em que aparecem.
    ///
    /// As linhas são reconstruídas a partir dos dois labels de cada `Box`, o que
    /// evita manter uma cópia paralela do histórico.
    pub fn entries(&self) -> Vec<(String, String)> {
        let mut entries = Vec::new();
        let mut child = self.list.first_child();

        while let Some(row) = child {
            if let Some(container) = row.downcast_ref::<gtk::Box>() {
                let mut labels = Vec::new();
                let mut item = container.first_child();
                while let Some(widget) = item {
                    if let Some(label) = widget.downcast_ref::<gtk::Label>() {
                        labels.push(label.text().to_string());
                    }
                    item = widget.next_sibling();
                }
                if labels.len() == 2 {
                    entries.push((labels[0].clone(), labels[1].clone()));
                }
            }
            child = row.next_sibling();
        }

        entries
    }

    /// Cheap handle sharing the same widgets.
    pub fn clone_ref(&self) -> HistoryView {
        self.clone()
    }
}
