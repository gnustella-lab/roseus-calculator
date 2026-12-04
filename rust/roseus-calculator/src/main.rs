//! Roseus Calculator — Rust port of the GTK4 front end.
//!
//! Several widgets expose the full editing API before every call site is
//! wired up, so dead-code warnings are allowed at the crate level for now.
#![allow(dead_code)]

mod converter;
mod display;
mod equation;
mod history;
mod panels;
mod window;

use adw::prelude::*;

const APP_ID: &str = "org.roseus.Calculator";

fn main() -> glib::ExitCode {
    let app = adw::Application::builder()
        .application_id(APP_ID)
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();

    app.connect_startup(|_| {
        sourceview::init();
        gtk::Window::set_default_icon_name(APP_ID);
    });

    app.connect_activate(|app| {
        let window = window::MathWindow::new(app);
        window.present();
    });

    app.run()
}
