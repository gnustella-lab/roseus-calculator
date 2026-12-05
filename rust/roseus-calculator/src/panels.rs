//! Button panels for every calculator mode, wired to the display.

use std::cell::RefCell;
use std::rc::Rc;

use gtk::prelude::*;

use crate::display::MathDisplay;
use crate::equation::MathEquation;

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
    pub const ALL: [ButtonMode; 6] = [
        ButtonMode::Basic,
        ButtonMode::Advanced,
        ButtonMode::Financial,
        ButtonMode::Programming,
        ButtonMode::Keyboard,
        ButtonMode::Conversion,
    ];

    pub fn label(self) -> String {
        use roseus_calculator::i18n::translate;
        match self {
            ButtonMode::Basic => translate("Basic"),
            ButtonMode::Advanced => translate("Advanced"),
            ButtonMode::Financial => translate("Financial"),
            ButtonMode::Programming => translate("Programming"),
            ButtonMode::Keyboard => translate("Keyboard"),
            ButtonMode::Conversion => translate("Conversion"),
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            ButtonMode::Basic => "basic",
            ButtonMode::Advanced => "advanced",
            ButtonMode::Financial => "financial",
            ButtonMode::Programming => "programming",
            ButtonMode::Keyboard => "keyboard",
            ButtonMode::Conversion => "conversion",
        }
    }

    pub fn from_id(value: &str) -> ButtonMode {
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

type ModeHandler = Rc<RefCell<Option<Box<dyn Fn(ButtonMode)>>>>;
type BaseHandler = Rc<RefCell<Option<Box<dyn Fn(u32)>>>>;

/// What a button does when pressed.
#[derive(Clone)]
enum Action {
    Insert(&'static str),
    /// Insert `prefix)` and leave the caret before the closing parenthesis.
    InsertFunction(&'static str),
    Solve,
    Clear,
    Backspace,
    Base(u32),
}

pub struct MathButtons {
    pub widget: gtk::Stack,
    pub display: MathDisplay,
    pub equation: Rc<RefCell<MathEquation>>,
    pub mode: Rc<std::cell::Cell<ButtonMode>>,
    built: Rc<RefCell<std::collections::HashMap<ButtonMode, gtk::Grid>>>,
    on_mode: ModeHandler,
    on_base: BaseHandler,
}

impl MathButtons {
    pub fn new(display: &MathDisplay, equation: Rc<RefCell<MathEquation>>) -> MathButtons {
        let stack = gtk::Stack::new();
        stack.set_vexpand(true);
        stack.set_hhomogeneous(true);
        stack.set_vhomogeneous(true);
        stack.add_css_class("calc-buttons");

        MathButtons {
            widget: stack,
            display: display.clone(),
            equation,
            mode: Rc::new(std::cell::Cell::new(ButtonMode::Basic)),
            built: Rc::new(RefCell::new(std::collections::HashMap::new())),
            on_mode: Rc::new(RefCell::new(None)),
            on_base: Rc::new(RefCell::new(None)),
        }
    }

    pub fn connect_mode<F: Fn(ButtonMode) + 'static>(&self, callback: F) {
        *self.on_mode.borrow_mut() = Some(Box::new(callback));
    }

    /// Cheap handle sharing the same widgets.
    pub fn clone_ref(&self) -> MathButtons {
        MathButtons {
            widget: self.widget.clone(),
            display: self.display.clone(),
            equation: self.equation.clone(),
            mode: self.mode.clone(),
            built: self.built.clone(),
            on_mode: self.on_mode.clone(),
            on_base: self.on_base.clone(),
        }
    }

    pub fn set_mode(&self, mode: ButtonMode) {
        self.mode.set(mode);
        {
            let mut built = self.built.borrow_mut();
            built.entry(mode).or_insert_with(|| {
                let grid = self.build(mode);
                self.widget.add_named(&grid, Some(mode.id()));
                grid
            });
        }
        self.widget.set_visible_child_name(mode.id());
        if let Some(callback) = self.on_mode.borrow().as_ref() {
            callback(mode);
        }
    }

    fn build(&self, mode: ButtonMode) -> gtk::Grid {
        match mode {
            ButtonMode::Basic => self.panel(Self::basic_rows()),
            ButtonMode::Advanced => self.panel(Self::advanced_rows()),
            ButtonMode::Financial => self.panel(Self::financial_rows()),
            ButtonMode::Programming => self.panel(Self::programming_rows()),
            ButtonMode::Keyboard => self.keyboard_panel(),
            ButtonMode::Conversion => self.conversion_panel(),
        }
    }

    fn panel(&self, rows: Vec<Vec<(&'static str, Action)>>) -> gtk::Grid {
        let columns = rows.iter().map(|row| row.len()).max().unwrap_or(1) as i32;
        let grid = gtk::Grid::new();
        grid.set_row_homogeneous(true);
        grid.set_column_homogeneous(true);
        grid.set_row_spacing(3);
        grid.set_column_spacing(3);
        grid.set_margin_top(3);
        grid.set_margin_bottom(3);
        grid.set_margin_start(3);
        grid.set_margin_end(3);
        let _ = columns;

        for (row_index, row) in rows.into_iter().enumerate() {
            for (column_index, (label, action)) in row.into_iter().enumerate() {
                let button = self.make_button(label, action);
                grid.attach(&button, column_index as i32, row_index as i32, 1, 1);
            }
        }
        grid
    }

    fn make_button(&self, label: &str, action: Action) -> gtk::Button {
        let button = gtk::Button::new();
        button.set_hexpand(true);
        button.set_vexpand(true);
        button.set_focus_on_click(false);

        let text = gtk::Label::new(Some(label));
        text.set_ellipsize(gtk::pango::EllipsizeMode::End);
        button.set_child(Some(&text));

        match &action {
            Action::Insert(text) | Action::InsertFunction(text) => {
                if text.chars().all(|character| character.is_ascii_digit()) {
                    button.add_css_class("digit");
                } else {
                    button.add_css_class("operator");
                }
            }
            Action::Solve => button.add_css_class("suggested-action"),
            Action::Clear => button.add_css_class("destructive-action"),
            _ => {}
        }

        let display = self.display.clone();
        let equation = self.equation.clone();
        let on_base = self.on_base.clone();

        button.connect_clicked(move |_| {
            match &action {
                Action::Insert(text) => display.insert(text),
                Action::InsertFunction(prefix) => {
                    let buffer = display.buffer.clone();
                    buffer.insert_at_cursor(&format!("{prefix})"));
                    let position = (buffer.cursor_position() - 1).max(0);
                    let iter = buffer.iter_at_offset(position);
                    buffer.place_cursor(&iter);
                }
                Action::Solve => display.solve(),
                Action::Clear => display.clear(),
                Action::Backspace => {
                    let buffer = display.buffer.clone();
                    let mut iter = buffer.iter_at_offset(buffer.cursor_position());
                    buffer.backspace(&mut iter, false, true);
                }
                Action::Base(base) => {
                    {
                        let mut model = equation.borrow_mut();
                        model.number_base = *base;
                        model.base_label = model.make_base_label(*base);
                        model.serializer.number_base = *base;
                        model.serializer.representation_base = *base;
                    }
                    if let Some(callback) = on_base.borrow().as_ref() {
                        callback(*base);
                    }
                }
            }
            display.grab_focus();
        });

        button
    }

    fn basic_rows() -> Vec<Vec<(&'static str, Action)>> {
        vec![
            vec![
                ("%", Action::Insert("%")),
                ("√", Action::Insert("√")),
                ("x²", Action::Insert("^2")),
                ("÷", Action::Insert("÷")),
            ],
            vec![
                ("7", Action::Insert("7")),
                ("8", Action::Insert("8")),
                ("9", Action::Insert("9")),
                ("×", Action::Insert("×")),
            ],
            vec![
                ("4", Action::Insert("4")),
                ("5", Action::Insert("5")),
                ("6", Action::Insert("6")),
                ("−", Action::Insert("−")),
            ],
            vec![
                ("1", Action::Insert("1")),
                ("2", Action::Insert("2")),
                ("3", Action::Insert("3")),
                ("+", Action::Insert("+")),
            ],
            vec![
                ("⌫", Action::Backspace),
                ("0", Action::Insert("0")),
                (".", Action::Insert(".")),
                ("=", Action::Solve),
            ],
            vec![
                ("C", Action::Clear),
                ("(", Action::Insert("(")),
                (")", Action::Insert(")")),
                ("ans", Action::Insert("ans")),
            ],
            vec![
                ("π", Action::Insert("π")),
                ("e", Action::Insert("e")),
                ("1/x", Action::InsertFunction("1/(")),
                ("±", Action::Insert("−")),
            ],
        ]
    }

    fn advanced_rows() -> Vec<Vec<(&'static str, Action)>> {
        vec![
            vec![
                ("sin", Action::InsertFunction("sin(")),
                ("cos", Action::InsertFunction("cos(")),
                ("tan", Action::InsertFunction("tan(")),
                ("ln", Action::InsertFunction("ln(")),
                ("log", Action::InsertFunction("log(")),
            ],
            vec![
                ("x^y", Action::Insert("^")),
                ("x²", Action::Insert("^2")),
                ("√", Action::Insert("√")),
                ("∛", Action::Insert("∛")),
                ("x!", Action::Insert("!")),
            ],
            vec![
                ("|x|", Action::Insert("|")),
                ("7", Action::Insert("7")),
                ("8", Action::Insert("8")),
                ("9", Action::Insert("9")),
                ("÷", Action::Insert("÷")),
            ],
            vec![
                ("(", Action::Insert("(")),
                ("4", Action::Insert("4")),
                ("5", Action::Insert("5")),
                ("6", Action::Insert("6")),
                ("×", Action::Insert("×")),
            ],
            vec![
                (")", Action::Insert(")")),
                ("1", Action::Insert("1")),
                ("2", Action::Insert("2")),
                ("3", Action::Insert("3")),
                ("−", Action::Insert("−")),
            ],
            vec![
                ("C", Action::Clear),
                ("0", Action::Insert("0")),
                (".", Action::Insert(".")),
                ("=", Action::Solve),
                ("+", Action::Insert("+")),
            ],
        ]
    }

    fn financial_rows() -> Vec<Vec<(&'static str, Action)>> {
        vec![
            vec![
                ("Ctrm", Action::InsertFunction("ctrm(")),
                ("Ddb", Action::InsertFunction("ddb(")),
                ("Fv", Action::InsertFunction("fv(")),
                ("Gpm", Action::InsertFunction("gpm(")),
                ("Pmt", Action::InsertFunction("pmt(")),
            ],
            vec![
                ("Pv", Action::InsertFunction("pv(")),
                ("Rate", Action::InsertFunction("rate(")),
                ("Sln", Action::InsertFunction("sln(")),
                ("Syd", Action::InsertFunction("syd(")),
                ("Term", Action::InsertFunction("term(")),
            ],
            vec![
                ("7", Action::Insert("7")),
                ("8", Action::Insert("8")),
                ("9", Action::Insert("9")),
                ("÷", Action::Insert("÷")),
                ("C", Action::Clear),
            ],
            vec![
                ("4", Action::Insert("4")),
                ("5", Action::Insert("5")),
                ("6", Action::Insert("6")),
                ("×", Action::Insert("×")),
                ("(", Action::Insert("(")),
            ],
            vec![
                ("1", Action::Insert("1")),
                ("2", Action::Insert("2")),
                ("3", Action::Insert("3")),
                ("−", Action::Insert("−")),
                (")", Action::Insert(")")),
            ],
            vec![
                ("0", Action::Insert("0")),
                (".", Action::Insert(".")),
                (";", Action::Insert(";")),
                ("=", Action::Solve),
                ("+", Action::Insert("+")),
            ],
        ]
    }

    fn programming_rows() -> Vec<Vec<(&'static str, Action)>> {
        vec![
            vec![
                ("AND", Action::Insert("∧")),
                ("OR", Action::Insert("∨")),
                ("XOR", Action::Insert("⊻")),
                ("NOT", Action::Insert("¬")),
                ("≪", Action::Insert("≪")),
                ("≫", Action::Insert("≫")),
            ],
            vec![
                ("Hex", Action::Base(16)),
                ("Dec", Action::Base(10)),
                ("Oct", Action::Base(8)),
                ("Bin", Action::Base(2)),
                ("C", Action::Clear),
                ("⌫", Action::Backspace),
            ],
            vec![
                ("A", Action::Insert("A")),
                ("B", Action::Insert("B")),
                ("C", Action::Insert("C")),
                ("D", Action::Insert("D")),
                ("E", Action::Insert("E")),
                ("F", Action::Insert("F")),
            ],
            vec![
                ("7", Action::Insert("7")),
                ("8", Action::Insert("8")),
                ("9", Action::Insert("9")),
                ("÷", Action::Insert("÷")),
                ("(", Action::Insert("(")),
                (")", Action::Insert(")")),
            ],
            vec![
                ("4", Action::Insert("4")),
                ("5", Action::Insert("5")),
                ("6", Action::Insert("6")),
                ("×", Action::Insert("×")),
                ("mod", Action::Insert(" mod ")),
                ("=", Action::Solve),
            ],
            vec![
                ("1", Action::Insert("1")),
                ("2", Action::Insert("2")),
                ("3", Action::Insert("3")),
                ("−", Action::Insert("−")),
                ("+", Action::Insert("+")),
                ("twos", Action::Insert("twos ")),
            ],
        ]
    }

    fn keyboard_panel(&self) -> gtk::Grid {
        let grid = gtk::Grid::new();
        grid.set_row_spacing(6);
        grid.set_margin_top(18);
        grid.set_margin_start(12);
        grid.set_margin_end(12);

        let hint = gtk::Label::new(Some(
            roseus_calculator::i18n::translate(
                "Type directly. Enter or = solves, Esc clears, Ctrl+Backspace inserts ans.",
            )
            .as_str(),
        ));
        hint.set_wrap(true);
        hint.add_css_class("dim-label");
        grid.attach(&hint, 0, 0, 2, 1);

        let deg = gtk::Button::with_label(&roseus_calculator::i18n::translate("Degrees"));
        let rad = gtk::Button::with_label(&roseus_calculator::i18n::translate("Radians"));
        let grad = gtk::Button::with_label(&roseus_calculator::i18n::translate("Gradians"));

        for (button, unit) in [
            (&deg, gcalc_core::AngleUnit::Degrees),
            (&rad, gcalc_core::AngleUnit::Radians),
            (&grad, gcalc_core::AngleUnit::Gradians),
        ] {
            let equation = self.equation.clone();
            let display = self.display.clone();
            button.connect_clicked(move |_| {
                equation.borrow_mut().angle_units = unit;
                display.grab_focus();
            });
        }

        grid.attach(&deg, 0, 1, 1, 1);
        grid.attach(&rad, 1, 1, 1, 1);
        grid.attach(&grad, 0, 2, 2, 1);
        grid
    }

    fn conversion_panel(&self) -> gtk::Grid {
        let grid = gtk::Grid::new();
        let hint = gtk::Label::new(Some(
            "Type a conversion, for example \"1 meter in mm\" or \"100 degC in degF\".",
        ));
        hint.set_wrap(true);
        hint.add_css_class("dim-label");
        hint.set_margin_top(24);
        hint.set_margin_start(12);
        hint.set_margin_end(12);
        grid.attach(&hint, 0, 0, 1, 1);
        grid
    }
}
