//! The application window: display, history, buttons and mode switching.

use std::cell::RefCell;
use std::rc::Rc;

use adw::prelude::*;

use crate::converter::MathConverter;
use crate::display::MathDisplay;
use crate::equation::MathEquation;
use crate::history::HistoryView;
use crate::panels::{ButtonMode, MathButtons};
use crate::preferences::Preferences;

pub struct MathWindow {
    pub window: adw::ApplicationWindow,
    pub display: MathDisplay,
    pub history: HistoryView,
    pub buttons: MathButtons,
}

impl MathWindow {
    pub fn new(app: &adw::Application) -> MathWindow {
        assert!(
            gtk::is_initialized(),
            "GTK must be initialized to build a window"
        );

        // `None` quando o schema não está instalado; o app roda com os padrões
        // do código em vez de abortar (gio::Settings::new mata o processo).
        let preferences = Preferences::new();
        let (width, height) = preferences
            .as_ref()
            .map(|preferences| preferences.window_size())
            .unwrap_or((380, 620));

        let window = adw::ApplicationWindow::builder()
            .application(app)
            .title("Roseus Calculator")
            .default_width(width)
            .default_height(height)
            .build();

        if let Some(preferences) = preferences.as_ref() {
            if preferences.window_maximized() {
                window.maximize();
            }
        }

        let equation = Rc::new(RefCell::new(MathEquation::new()));

        let content = gtk::Box::new(gtk::Orientation::Vertical, 0);

        let display = MathDisplay::new(equation.clone());
        content.append(&display.widget);

        let history = HistoryView::new();
        history.widget.set_visible(false);
        content.append(&history.widget);

        let converter = MathConverter::new(equation.clone());
        content.append(&converter.widget);

        let buttons = MathButtons::new(&display, equation.clone());
        content.append(&buttons.widget);
        // Populate the panel before the window is shown, restoring the mode the
        // user left, then persist every later change.
        let initial_mode = preferences
            .as_ref()
            .map(|preferences| ButtonMode::from_id(&preferences.button_mode()))
            .unwrap_or(ButtonMode::Basic);
        buttons.set_mode(initial_mode);

        let mode = Rc::new(std::cell::Cell::new(ButtonMode::Basic));

        // Each solved expression becomes a history row.
        {
            let history = history.clone_ref();
            display.connect_solve(move |outcome| {
                // Only successful solves become history rows; the error text is
                // already shown in the display, so it is not recorded.
                if !outcome.is_error {
                    if let Some((expression, answer)) = outcome.history_entry {
                        history.insert_entry(&expression, &answer);
                    }
                }
                let _ = &outcome.text;
            });
        }

        // Conversion mode swaps the button panel for the converter.
        {
            let converter_widget = converter.clone_ref();
            let history_widget = history.clone_ref();
            let mode_ref = mode.clone();
            let preferences = preferences.clone();
            let converter_visible = initial_mode == ButtonMode::Conversion;
            converter_widget.set_visible(converter_visible);
            history_widget.widget.set_visible(!converter_visible);
            buttons.connect_mode(move |new_mode| {
                mode_ref.set(new_mode);
                converter_widget.set_visible(new_mode == ButtonMode::Conversion);
                history_widget
                    .widget
                    .set_visible(new_mode != ButtonMode::Conversion);
                if let Some(preferences) = preferences.as_ref() {
                    preferences.set_button_mode(new_mode.id());
                }
            });
        }

        // O histórico é restaurado antes da primeira resolução, para que a
        // sessão anterior reapareça ao abrir o app.
        if let Some(preferences) = preferences.as_ref() {
            for (expression, answer) in preferences.history() {
                history.insert_entry(&expression, &answer);
            }
        }

        // Ao fechar, grava geometria e histórico. `close-request` roda antes de
        // a janela sumir, então os tamanhos ainda são válidos.
        {
            let preferences = preferences.clone();
            let history_for_close = history.clone_ref();
            window.connect_close_request(move |window| {
                if let Some(preferences) = preferences.as_ref() {
                    preferences.save_window(window.upcast_ref::<gtk::Window>());
                    let entries = history_for_close.entries();
                    preferences.set_history(&entries);
                }
                glib::Propagation::Proceed
            });
        }

        window.set_content(Some(&content));

        // `equation`, `converter` and `mode` are owned by the widgets now.
        let _ = (&equation, &converter, &mode);

        MathWindow {
            window,
            display,
            history,
            buttons,
        }
    }

    pub fn install_actions(&self) {
        let app = self.window.application();

        // View mode actions: win.mode with a string target.
        let mode_action = gtk::gio::SimpleAction::new("mode", Some(&String::static_variant_type()));
        {
            let buttons = self.buttons.clone_ref();
            mode_action.connect_activate(move |_, parameter| {
                if let Some(value) = parameter.and_then(|value| value.get::<String>()) {
                    buttons.set_mode(ButtonMode::from_id(&value));
                }
            });
        }
        self.window.add_action(&mode_action);

        let clear_action = gtk::gio::SimpleAction::new("clear", None);
        {
            let display = self.display.clone();
            let history = self.history.clone_ref();
            clear_action.connect_activate(move |_, _| {
                display.clear();
                history.clear();
            });
        }
        self.window.add_action(&clear_action);

        let copy_action = gtk::gio::SimpleAction::new("copy", None);
        {
            let display = self.display.clone();
            copy_action.connect_activate(move |_, _| {
                display
                    .widget
                    .display()
                    .clipboard()
                    .set_text(&display.text());
            });
        }
        self.window.add_action(&copy_action);

        let paste_action = gtk::gio::SimpleAction::new("paste", None);
        {
            let display = self.display.clone();
            paste_action.connect_activate(move |_, _| {
                let clipboard = display.widget.display().clipboard();
                let display_clone = display.clone();
                clipboard.read_text_async(gtk::gio::Cancellable::NONE, move |result| {
                    if let Ok(Some(text)) = result {
                        let cleaned = MathEquation::sanitize_paste(text.as_str());
                        display_clone.insert(&cleaned);
                    }
                });
            });
        }
        self.window.add_action(&paste_action);

        if let Some(app) = app {
            let new_window = gtk::gio::SimpleAction::new("new-window", None);
            let app_ref = app.clone();
            new_window.connect_activate(move |_, _| {
                if let Some(app) = app_ref.downcast_ref::<adw::Application>() {
                    let window = MathWindow::new(app);
                    window.install_actions();
                    window.present();
                }
            });
            app.add_action(&new_window);

            let quit = gtk::gio::SimpleAction::new("quit", None);
            let app_weak = app.clone();
            quit.connect_activate(move |_, _| {
                if let Some(app) = app_weak.downcast_ref::<adw::Application>() {
                    app.quit();
                }
            });
            app.add_action(&quit);

            // A documentação é instalada pelo pacote em
            // /usr/share/help/<lang>/roseus-calculator; o yelp resolve o idioma.
            let help = gtk::gio::SimpleAction::new("help", None);
            help.connect_activate(move |_, _| {
                let result = std::process::Command::new("yelp")
                    .arg("help:roseus-calculator")
                    .spawn();
                if result.is_err() {
                    // Sem yelp instalado o atalho não pode falhar em silêncio:
                    // abre a página do projeto no navegador padrão.
                    let _ = gtk::gio::AppInfo::launch_default_for_uri(
                        "https://gnustella-lab.github.io/gnome-calculator/",
                        gtk::gio::AppLaunchContext::NONE,
                    );
                }
            });
            app.add_action(&help);

            let about = gtk::gio::SimpleAction::new("about", None);
            let app_for_about = app.clone();
            about.connect_activate(move |_, _| {
                let about = adw::AboutWindow::builder()
                    .application_name("Roseus Calculator")
                    .application_icon("org.roseus.Calculator")
                    .version(env!("CARGO_PKG_VERSION"))
                    .developer_name("Roseus Project")
                    .website("https://gnustella-lab.github.io/Linux-Roseus/")
                    .issue_url("https://github.com/gnustella-lab/roseus-calculator/issues")
                    .license_type(gtk::License::Gpl30)
                    .translator_credits(roseus_calculator::i18n::translate("translator-credits"))
                    .build();
                if let Some(window) = app_for_about.active_window() {
                    about.set_transient_for(Some(&window));
                }
                about.present();
            });
            app.add_action(&about);
        }
    }

    pub fn present(&self) {
        self.window.present();
        self.display.grab_focus();
    }
}
