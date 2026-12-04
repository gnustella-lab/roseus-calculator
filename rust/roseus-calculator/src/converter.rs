//! Unit/currency conversion panel.

use gtk::prelude::*;

use crate::equation::MathEquation;

pub struct MathConverter {
    pub widget: gtk::Box,
    pub from_entry: gtk::Entry,
    pub to_entry: gtk::Entry,
    pub category_combo: gtk::DropDown,
    pub from_combo: gtk::DropDown,
    pub to_combo: gtk::DropDown,
    category: std::cell::RefCell<String>,
}

impl MathConverter {
    pub fn new(equation: &std::cell::RefCell<MathEquation>) -> MathConverter {
        let widget = gtk::Box::new(gtk::Orientation::Vertical, 6);
        widget.add_css_class("mathconverter");
        widget.set_margin_top(12);
        widget.set_margin_bottom(12);
        widget.set_margin_start(12);
        widget.set_margin_end(12);
        // Hidden until conversion mode is selected.
        widget.set_visible(false);

        let categories: Vec<&str> = gcalc_core::unit_manager()
            .categories
            .iter()
            .map(|category| category.name)
            .collect();
        let category_labels: Vec<&str> = gcalc_core::unit_manager()
            .categories
            .iter()
            .map(|category| category.display_name)
            .collect();
        let category_combo = gtk::DropDown::from_strings(&category_labels);
        let _ = categories;

        let from_combo = gtk::DropDown::from_strings(&[""]);
        let to_combo = gtk::DropDown::from_strings(&[""]);

        let from_entry = gtk::Entry::new();
        from_entry.set_text("0");
        from_entry.set_hexpand(true);
        let to_entry = gtk::Entry::new();
        to_entry.set_text("0");
        to_entry.set_hexpand(true);

        let from_row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        from_row.append(&from_entry);
        from_row.append(&from_combo);

        let to_row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        to_row.append(&to_entry);
        to_row.append(&to_combo);

        widget.append(&category_combo);
        widget.append(&from_row);
        widget.append(&to_row);

        let converter = MathConverter {
            widget,
            from_entry,
            to_entry,
            category_combo,
            from_combo,
            to_combo,
            category: std::cell::RefCell::new("currency".to_string()),
        };
        converter.rebuild_units();
        converter.connect_signals(equation);
        converter
    }

    fn connect_signals(&self, equation: &std::cell::RefCell<MathEquation>) {
        let from = self.from_entry.clone();
        let to = self.to_entry.clone();
        let from_combo = self.from_combo.clone();
        let to_combo = self.to_combo.clone();
        let category = self.category.clone();

        self.from_entry.connect_changed(move |_| {
            let text = from.text().to_string();
            let value = text.trim().replace(',', ".");
            if let Ok(number) = gcalc_core::Number::from_str(&value, 1000) {
                let from_unit = selected_name(&from_combo);
                let to_unit = selected_name(&to_combo);
                if let Some(converted) = convert(&number, &from_unit, &to_unit, &category.borrow())
                {
                    to.set_text(&converted.to_string());
                }
            }
        });
        let _ = equation;
    }

    fn rebuild_units(&self) {
        let manager = gcalc_core::unit_manager();
        let category_name = self.category.borrow().clone();
        let units: Vec<String> = manager
            .categories
            .iter()
            .find(|category| category.name == category_name)
            .map(|category| {
                category
                    .units
                    .iter()
                    .map(|unit| unit.display_name.to_string())
                    .collect()
            })
            .unwrap_or_default();
        let labels: Vec<&str> = units.iter().map(|name| name.as_str()).collect();
        let model = gtk::StringList::new(&labels);
        self.from_combo.set_model(Some(&model));
        self.to_combo.set_model(Some(&model));
    }

    pub fn set_visible(&self, visible: bool) {
        self.widget.set_visible(visible);
    }

    pub fn set_category(&self, category: &str) {
        *self.category.borrow_mut() = category.to_string();
        self.rebuild_units();
    }

    pub fn get_category(&self) -> String {
        self.category.borrow().clone()
    }
}

fn selected_name(combo: &gtk::DropDown) -> String {
    combo
        .selected_item()
        .and_then(|item| item.downcast::<gtk::StringObject>().ok())
        .map(|object| object.string().to_string())
        .unwrap_or_default()
}

fn convert(
    value: &gcalc_core::Number,
    from: &str,
    to: &str,
    category: &str,
) -> Option<gcalc_core::Number> {
    let manager = gcalc_core::unit_manager();
    let category = manager
        .categories
        .iter()
        .find(|entry| entry.name == category)?;
    let from_unit = category
        .units
        .iter()
        .find(|unit| unit.display_name == from)?;
    let to_unit = category.units.iter().find(|unit| unit.display_name == to)?;
    let currencies = gcalc_core::currency_manager().lock().ok()?;
    category.convert(value, from_unit, to_unit, &currencies)
}
