//! Roseus Calculator — GTK4 front end.
//!
//! The whole application is Rust: engine in `gcalc-core`, widgets here. There
//! is no Vala and no GtkBuilder template; the UI is built in code.

use roseus_calculator::equation;

mod converter;
mod display;
mod history;
mod panels;
mod preferences;
mod window;

use adw::prelude::*;

const APP_ID: &str = "org.roseus.Calculator";

const STYLE: &str = include_str!("../style.css");

fn main() -> glib::ExitCode {
    let app = adw::Application::builder()
        .application_id(APP_ID)
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();

    app.connect_startup(|app| {
        sourceview::init();
        roseus_calculator::i18n::init();
        gtk::Window::set_default_icon_name(APP_ID);

        let provider = gtk::CssProvider::new();
        provider.load_from_data(STYLE);
        if let Some(display) = gdk::Display::default() {
            gtk::style_context_add_provider_for_display(
                &display,
                &provider,
                gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
            );
        }

        app.set_accels_for_action("win.copy", &["<Control>c"]);
        app.set_accels_for_action("win.paste", &["<Control>v"]);
        app.set_accels_for_action("app.new-window", &["<Control>n"]);
        app.set_accels_for_action("app.quit", &["<Control>q"]);
        app.set_accels_for_action("win.mode::basic", &["<Control>1"]);
        app.set_accels_for_action("win.mode::advanced", &["<Control>2"]);
        app.set_accels_for_action("win.mode::financial", &["<Control>3"]);
        app.set_accels_for_action("win.mode::programming", &["<Control>4"]);
        app.set_accels_for_action("win.mode::keyboard", &["<Control>5"]);
        app.set_accels_for_action("win.mode::conversion", &["<Control>6"]);
        app.set_accels_for_action("app.help", &["F1"]);
        app.set_accels_for_action("app.about", &["<Shift>F1"]);
    });

    app.connect_activate(|app| {
        let window = window::MathWindow::new(app);
        install_menu(&window);
        window.install_actions();
        window.present();
    });

    app.run()
}

/// Primary menu: the mode switcher plus window and application actions.
fn install_menu(math_window: &window::MathWindow) {
    use roseus_calculator::i18n::translate;

    let menu = gio::Menu::new();

    let modes = gio::Menu::new();
    for mode in panels::ButtonMode::ALL {
        let item = gio::MenuItem::new(Some(mode.label().as_str()), None);
        item.set_action_and_target_value(Some("win.mode"), Some(&mode.id().to_variant()));
        modes.append_item(&item);
    }
    menu.append_submenu(Some(&translate("Mode")), &modes);

    let edit = gio::Menu::new();
    edit.append(Some(&translate("Copy")), Some("win.copy"));
    edit.append(Some(&translate("Paste")), Some("win.paste"));
    edit.append(Some(&translate("Clear")), Some("win.clear"));
    menu.append_submenu(Some(&translate("Edit")), &edit);

    let window_menu = gio::Menu::new();
    window_menu.append(Some(&translate("New Window")), Some("app.new-window"));
    window_menu.append(Some(&translate("Quit")), Some("app.quit"));
    menu.append_submenu(Some(&translate("Window")), &window_menu);

    let help = gio::Menu::new();
    help.append(Some(&translate("Help")), Some("app.help"));
    help.append(Some(&translate("About Roseus Calculator")), Some("app.about"));
    menu.append_submenu(Some(&translate("Help")), &help);

    let menu_button = gtk::MenuButton::new();
    menu_button.set_icon_name("open-menu-symbolic");
    menu_button.set_menu_model(Some(&menu));
    menu_button.add_css_class("flat");

    let header = adw::HeaderBar::new();
    header.pack_end(&menu_button);

    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&header);
    // The window already owns the content widget; detach it before reparenting.
    if let Some(content) = math_window.window.content() {
        math_window.window.set_content(None::<&gtk::Widget>);
        toolbar.set_content(Some(&content));
    }
    math_window.window.set_content(Some(&toolbar));
}
