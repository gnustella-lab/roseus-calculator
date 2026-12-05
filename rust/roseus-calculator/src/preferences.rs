//! Persistência via GSettings.
//!
//! O schema `org.roseus.calculator` sempre existiu no pacote, mas nada o lia:
//! o app abria sempre do zero. Este módulo concentra as chaves usadas de fato —
//! geometria da janela, modo de botões, unidades de ângulo e o histórico — e
//! deixa o resto para quando houver UI para configurá-las.

use gtk::prelude::*;

const SCHEMA: &str = "org.roseus.calculator";

/// Wrapper fino para não espalhar strings de chave pelo código.
#[derive(Clone)]
pub struct Preferences {
    settings: gio::Settings,
}

impl Preferences {
    /// `None` quando o schema não está instalado (execução a partir do build,
    /// sem `glib-compile-schemas` no prefixo). `gio::Settings::new` aborta o
    /// processo nesse caso, então a checagem vem antes.
    pub fn new() -> Option<Preferences> {
        let available = gio::SettingsSchemaSource::default()
            .and_then(|source| source.lookup(SCHEMA, true))
            .is_some();
        if !available {
            return None;
        }
        Some(Preferences {
            settings: gio::Settings::new(SCHEMA),
        })
    }

    // --- janela ---------------------------------------------------------

    pub fn window_size(&self) -> (i32, i32) {
        let (width, height) = self.settings.get::<(i32, i32)>("window-size");
        if width > 0 && height > 0 {
            (width, height)
        } else {
            (380, 620)
        }
    }

    pub fn window_position(&self) -> Option<(i32, i32)> {
        let (x, y) = self.settings.get::<(i32, i32)>("window-position");
        if x >= 0 && y >= 0 {
            Some((x, y))
        } else {
            None
        }
    }

    pub fn window_maximized(&self) -> bool {
        self.settings.get::<bool>("window-maximized")
    }

    /// Grava a geometria da janela. Chamado no `close-request`.
    pub fn save_window(&self, window: &gtk::Window) {
        let maximized = window.is_maximized();
        let _ = self.settings.set("window-maximized", maximized);

        // Com a janela maximizada o tamanho reportado é o da tela; preservar o
        // tamanho anterior é o que permite restaurar a janela ao desmaximizar.
        if maximized {
            return;
        }

        // GTK4 não expõe a posição da janela (o compositor manda, tanto no X11
        // quanto no Wayland), então a chave `window-position` fica só como
        // leitura para compatibilidade com o schema herdado.
        let width = window.width();
        let height = window.height();
        if width > 0 && height > 0 {
            let _ = self.settings.set("window-size", (width, height));
        }
    }

    // --- modo e ângulo ---------------------------------------------------

    pub fn button_mode(&self) -> String {
        self.settings.get::<String>("button-mode")
    }

    pub fn set_button_mode(&self, mode: &str) {
        let _ = self.settings.set("button-mode", mode);
    }

    pub fn angle_units(&self) -> String {
        self.settings.get::<String>("angle-units")
    }

    pub fn set_angle_units(&self, units: &str) {
        let _ = self.settings.set("angle-units", units);
    }

    // --- histórico -------------------------------------------------------

    /// Tape persistido como pares `(equação, resposta)`.
    pub fn history(&self) -> Vec<(String, String)> {
        self.settings
            .get::<Vec<(String, String)>>("history-tape")
    }

    pub fn set_history(&self, entries: &[(String, String)]) {
        let _ = self.settings.set("history-tape", entries);
    }
}
