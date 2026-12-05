//! Tradução da interface.
//!
//! O domínio gettext é `roseus-calculator` e os catálogos são instalados em
//! `/usr/share/locale/<lang>/LC_MESSAGES/roseus-calculator.mo`. As mensagens são
//! extraídas de `po/roseus-calculator.pot` (gerado por `po/POTFILES`).
//!
//! A API é deliberadamente mínima: `t!` resolve a string no catálogo do domínio
//! já registrado e devolve `&'static str` depois do primeiro lookup, o que evita
//! alocar em caminhos chamados durante o desenho da UI.

use std::ffi::{CStr, CString};
use std::sync::OnceLock;

const GETTEXT_DOMAIN: &str = "roseus-calculator";

static DOMAIN: OnceLock<CString> = OnceLock::new();

extern "C" {
    fn bindtextdomain(domainname: *const std::os::raw::c_char, dirname: *const std::os::raw::c_char)
        -> *mut std::os::raw::c_char;
    fn dgettext(
        domainname: *const std::os::raw::c_char,
        msgid: *const std::os::raw::c_char,
    ) -> *mut std::os::raw::c_char;
    fn setlocale(
        category: std::os::raw::c_int,
        locale: *const std::os::raw::c_char,
    ) -> *mut std::os::raw::c_char;
}

const LC_ALL: std::os::raw::c_int = 6;

/// Registra o domínio. Chamar uma vez no `startup`, antes de construir a UI.
pub fn init() {
    // O GTK chama setlocale(LC_ALL, "") sozinho ao inicializar, mas o init pode
    // correr antes em testes ou em builds sem GTK; repetir aqui é idempotente e
    // garante que o gettext negocie o locale do ambiente.
    unsafe {
        let empty = CString::new("").expect("literal sem NUL");
        setlocale(LC_ALL, empty.as_ptr());
    }

    // `bindtextdomain` só precisa do diretório quando o app não está instalado
    // no prefixo padrão; com NULL o gettext usa /usr/share/locale, que é o caso
    // do pacote da distro. Um build local pode definir ROSEUS_LOCALEDIR.
    let _ = DOMAIN.get_or_init(|| CString::new(GETTEXT_DOMAIN).expect("domain sem NUL"));

    let localedir = std::env::var("ROSEUS_LOCALEDIR").ok();
    let dir = localedir
        .as_deref()
        .and_then(|value| CString::new(value).ok());

    unsafe {
        let domain = DOMAIN.get().expect("domain inicializado").as_ptr();
        let dir_ptr = dir
            .as_ref()
            .map(|value| value.as_ptr())
            .unwrap_or(std::ptr::null());
        bindtextdomain(domain, dir_ptr);
    }
}

/// Traduz `message` no domínio do aplicativo.
pub fn translate(message: &str) -> String {
    let domain = match DOMAIN.get() {
        Some(domain) => domain,
        None => return message.to_owned(),
    };

    // `message` vem de literais do código; um NUL interno significaria string
    // malformada e não há como traduzir — devolve o original.
    let msgid = match CString::new(message) {
        Ok(value) => value,
        Err(_) => return message.to_owned(),
    };

    unsafe {
        let translated = dgettext(domain.as_ptr(), msgid.as_ptr());
        if translated.is_null() {
            return message.to_owned();
        }
        CStr::from_ptr(translated)
            .to_string_lossy()
            .into_owned()
    }
}

/// Traduz e devolve `&'static str` quando a mensagem não tem tradução (caso em
/// que o ponteiro do gettext aponta para o próprio literal do código).
///
/// Para mensagens traduzidas devolve `String`, porque o catálogo vive fora do
/// binário. Use `tr!` para o formato curto e `translate` quando precisar do
/// valor possuído.
#[macro_export]
macro_rules! tr {
    ($message:literal) => {
        $crate::i18n::translate($message).as_str()
    };
}
