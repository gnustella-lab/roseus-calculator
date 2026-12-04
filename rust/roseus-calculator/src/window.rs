//! GTK4 UI built entirely in Rust.

use adw::prelude::*;

use crate::converter::MathConverter;
use crate::display::MathDisplay;
use crate::equation::MathEquation;
use crate::history::HistoryView;
use crate::panels::{ButtonMode, MathButtons};

pub const APP_ID: &str = "org.roseus.Calculator";

pub struct MathWindow {
    pub window: adw::ApplicationWindow,
    pub equation: std::cell::RefCell<MathEquation>,
    pub display: MathDisplay,
    pub history: HistoryView,
    pub buttons: MathButtons,
    pub converter: MathConverter,
    pub mode: std::cell::Cell<ButtonMode>,
}

impl MathWindow {
    pub fn new(app: &adw::Application) -> MathWindow {
        assert!(
            gtk::is_initialized(),
            "GTK must be initialized to build a window"
        );

        let window = adw::ApplicationWindow::builder()
            .application(app)
            .title("Calculator")
            .default_width(360)
            .default_height(560)
            .build();

        let equation = std::cell::RefCell::new(MathEquation::new());

        let content = gtk::Box::new(gtk::Orientation::Vertical, 0);

        let display = MathDisplay::new(&equation);
        content.append(&display.widget);

        let history = HistoryView::new();
        content.append(&history.widget);

        let converter = MathConverter::new(&equation);
        content.append(&converter.widget);

        let buttons = MathButtons::new(&display);
        content.append(&buttons.widget);

        // Wire the button panels to the display so they share one buffer.
        buttons.connect_display(&display);

        window.set_content(Some(&content));

        MathWindow {
            window,
            equation,
            display,
            history,
            buttons,
            converter,
            mode: std::cell::Cell::new(ButtonMode::Basic),
        }
    }

    pub fn present(&self) {
        self.window.present();
    }
}

fn _unused(_: &MathEquation) {}
