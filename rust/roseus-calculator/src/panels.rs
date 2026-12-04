//! Button panels for every calculator mode.

use gtk::prelude::*;

use crate::display::MathDisplay;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ButtonMode {
    Basic,
    Advanced,
    Financial,
    Programming,
    Keyboard,
    Conversion,
}

impl ButtonMode {
    pub fn label(self) -> &'static str {
        match self {
            ButtonMode::Basic => "Basic",
            ButtonMode::Advanced => "Advanced",
            ButtonMode::Financial => "Financial",
            ButtonMode::Programming => "Programming",
            ButtonMode::Keyboard => "Keyboard",
            ButtonMode::Conversion => "Conversion",
        }
    }

    pub fn from_str(value: &str) -> ButtonMode {
        match value {
            "advanced" => ButtonMode::Advanced,
            "financial" => ButtonMode::Financial,
            "programming" => ButtonMode::Programming,
            "keyboard" => ButtonMode::Keyboard,
            "conversion" => ButtonMode::Conversion,
            _ => ButtonMode::Basic,
        }
    }
}

/// A labelled calculator button that forwards its symbol to the display.
fn calc_button(display: &MathDisplay, label: &str, insert: &'static str) -> gtk::Button {
    let button = gtk::Button::with_label(label);
    button.set_hexpand(true);
    button.set_vexpand(true);
    button.add_css_class("calc-button");
    let display = display.clone_for_buttons();
    let text = insert.to_string();
    button.connect_clicked(move |_| {
        let current = display.text();
        display.set_text(&format!("{current}{text}"));
    });
    button
}

pub struct MathButtons {
    pub widget: gtk::Stack,
    pub display: MathDisplay,
    pub mode: std::cell::Cell<ButtonMode>,
    notebook: std::cell::RefCell<std::collections::HashMap<ButtonMode, gtk::Grid>>,
}

impl MathButtons {
    pub fn new(display: &MathDisplay) -> MathButtons {
        let stack = gtk::Stack::new();
        stack.set_hhomogeneous(false);
        stack.set_vhomogeneous(false);
        stack.set_vexpand(true);

        MathButtons {
            widget: stack,
            display: display.clone_for_buttons(),
            mode: std::cell::Cell::new(ButtonMode::Basic),
            notebook: std::cell::RefCell::new(std::collections::HashMap::new()),
        }
    }

    pub fn connect_display(&self, _display: &MathDisplay) {
        self.set_mode(ButtonMode::Basic);
    }

    pub fn set_mode(&self, mode: ButtonMode) {
        self.mode.set(mode);
        let mut notebook = self.notebook.borrow_mut();
        let grid = notebook.entry(mode).or_insert_with(|| match mode {
            ButtonMode::Basic => self.build_basic(),
            ButtonMode::Advanced => self.build_advanced(),
            ButtonMode::Financial => self.build_financial(),
            ButtonMode::Programming => self.build_programming(),
            ButtonMode::Keyboard => self.build_keyboard(),
            ButtonMode::Conversion => self.build_conversion(),
        });
        if grid.parent().is_none() {
            self.widget.add_named(grid, Some(mode.label()));
        }
        self.widget.set_visible_child_name(mode.label());
    }

    fn make_grid(rows: i32, columns: i32) -> gtk::Grid {
        let grid = gtk::Grid::new();
        grid.set_row_homogeneous(true);
        grid.set_column_homogeneous(true);
        grid.set_row_spacing(4);
        grid.set_column_spacing(4);
        grid.set_margin_top(6);
        grid.set_margin_bottom(6);
        grid.set_margin_start(6);
        grid.set_margin_end(6);
        let _ = (rows, columns);
        grid
    }

    fn attach(
        grid: &gtk::Grid,
        label: &str,
        insert: &'static str,
        row: i32,
        column: i32,
        display: &MathDisplay,
    ) {
        let button = calc_button(display, label, insert);
        grid.attach(&button, column, row, 1, 1);
    }

    fn build_basic(&self) -> gtk::Grid {
        let grid = Self::make_grid(5, 4);
        let d = &self.display;
        let layout: [(&str, &str); 20] = [
            ("%", "%"),
            ("√", "√"),
            ("x²", "²"),
            ("÷", "÷"),
            ("7", "7"),
            ("8", "8"),
            ("9", "9"),
            ("×", "×"),
            ("4", "4"),
            ("5", "5"),
            ("6", "6"),
            ("−", "−"),
            ("1", "1"),
            ("2", "2"),
            ("3", "3"),
            ("+", "+"),
            ("±", "−"),
            ("0", "0"),
            (".", "."),
            ("=", "="),
        ];
        for (index, (label, insert)) in layout.iter().enumerate() {
            Self::attach(
                &grid,
                label,
                insert,
                (index / 4) as i32,
                (index % 4) as i32,
                d,
            );
        }
        grid
    }

    fn build_advanced(&self) -> gtk::Grid {
        let grid = Self::make_grid(6, 5);
        let d = &self.display;
        let layout: [(&str, &str); 30] = [
            ("sin", "sin("),
            ("cos", "cos("),
            ("tan", "tan("),
            ("ln", "ln("),
            ("log", "log("),
            ("x^y", "^"),
            ("x²", "²"),
            ("√", "√"),
            ("∛", "∛"),
            ("|x|", "|"),
            ("7", "7"),
            ("8", "8"),
            ("9", "9"),
            ("÷", "÷"),
            ("(", "("),
            ("4", "4"),
            ("5", "5"),
            ("6", "6"),
            ("×", "×"),
            (")", ")"),
            ("1", "1"),
            ("2", "2"),
            ("3", "3"),
            ("−", "−"),
            ("π", "π"),
            ("0", "0"),
            (".", "."),
            ("e", "e"),
            ("+", "+"),
            ("=", "="),
        ];
        for (index, (label, insert)) in layout.iter().enumerate() {
            Self::attach(
                &grid,
                label,
                insert,
                (index / 5) as i32,
                (index % 5) as i32,
                d,
            );
        }
        grid
    }

    fn build_financial(&self) -> gtk::Grid {
        let grid = Self::make_grid(5, 5);
        let d = &self.display;
        let layout: [(&str, &str); 25] = [
            ("Ctrm", "ctrm("),
            ("Ddb", "ddb("),
            ("Fv", "fv("),
            ("Gpm", "gpm("),
            ("Pmt", "pmt("),
            ("Pv", "pv("),
            ("Rate", "rate("),
            ("Sln", "sln("),
            ("Syd", "syd("),
            ("Term", "term("),
            ("7", "7"),
            ("8", "8"),
            ("9", "9"),
            ("÷", "÷"),
            ("(", "("),
            ("4", "4"),
            ("5", "5"),
            ("6", "6"),
            ("×", "×"),
            (")", ")"),
            ("1", "1"),
            ("2", "2"),
            ("3", "3"),
            ("−", "−"),
            ("=", "="),
        ];
        for (index, (label, insert)) in layout.iter().enumerate() {
            Self::attach(
                &grid,
                label,
                insert,
                (index / 5) as i32,
                (index % 5) as i32,
                d,
            );
        }
        grid
    }

    fn build_programming(&self) -> gtk::Grid {
        let grid = Self::make_grid(5, 5);
        let d = &self.display;
        let layout: [(&str, &str); 25] = [
            ("AND", "∧"),
            ("OR", "∨"),
            ("XOR", "⊻"),
            ("NOT", "¬"),
            ("≪", "≪"),
            ("A", "A"),
            ("B", "B"),
            ("C", "C"),
            ("D", "D"),
            ("≫", "≫"),
            ("7", "7"),
            ("8", "8"),
            ("9", "9"),
            ("÷", "÷"),
            ("E", "E"),
            ("4", "4"),
            ("5", "5"),
            ("6", "6"),
            ("×", "×"),
            ("F", "F"),
            ("1", "1"),
            ("2", "2"),
            ("3", "3"),
            ("−", "−"),
            ("=", "="),
        ];
        for (index, (label, insert)) in layout.iter().enumerate() {
            Self::attach(
                &grid,
                label,
                insert,
                (index / 5) as i32,
                (index % 5) as i32,
                d,
            );
        }
        grid
    }

    fn build_keyboard(&self) -> gtk::Grid {
        let grid = Self::make_grid(1, 1);
        let label = gtk::Label::new(Some("Type your expression"));
        grid.attach(&label, 0, 0, 1, 1);
        grid
    }

    fn build_conversion(&self) -> gtk::Grid {
        let grid = Self::make_grid(1, 1);
        let label = gtk::Label::new(Some("Conversion mode"));
        grid.attach(&label, 0, 0, 1, 1);
        grid
    }
}
