//! `roseus-calculator-search-provider` — search provider do GNOME Shell/Cinnamon.
//!
//! Implementa `org.gnome.Shell.SearchProvider2`: recebe os termos digitados na
//! busca, devolve um resultado com o valor calculado e abre a calculadora quando
//! o usuário ativa o resultado.
//!
//! O protocolo é D-Bus, então o binário fica em `usr/libexec` e é ativado pelo
//! `.service` em `usr/share/dbus-1/services` — não é para ser rodado à mão.

use std::cell::RefCell;
use std::collections::HashMap;

use gcalc_core::{AngleUnit, Calculator, DisplayFormat, Serializer};
use gio::prelude::*;

const BUS_NAME: &str = "org.roseus.Calculator.SearchProvider";
const OBJECT_PATH: &str = "/org/roseus/Calculator/SearchProvider";

/// Separador entre expressão e resposta no identificador do resultado. O Shell
/// trata o id como opaco, então ele carrega os dois campos.
const SEP: char = '\u{1}';

const INTERFACE: &str = r#"
<node>
  <interface name="org.gnome.Shell.SearchProvider2">
    <method name="GetInitialResultSet">
      <arg type="as" name="terms" direction="in"/>
      <arg type="as" name="results" direction="out"/>
    </method>
    <method name="GetSubsearchResultSet">
      <arg type="as" name="previous_results" direction="in"/>
      <arg type="as" name="terms" direction="in"/>
      <arg type="as" name="results" direction="out"/>
    </method>
    <method name="GetResultMetas">
      <arg type="as" name="identifiers" direction="in"/>
      <arg type="aa{sv}" name="metas" direction="out"/>
    </method>
    <method name="ActivateResult">
      <arg type="s" name="identifier" direction="in"/>
      <arg type="as" name="terms" direction="in"/>
      <arg type="u" name="timestamp" direction="in"/>
    </method>
    <method name="LaunchSearch">
      <arg type="as" name="terms" direction="in"/>
      <arg type="u" name="timestamp" direction="in"/>
    </method>
  </interface>
</node>
"#;

struct Provider {
    calculator: RefCell<Calculator>,
}

impl Provider {
    fn new() -> Self {
        let mut calculator = Calculator::new();
        calculator.angle = AngleUnit::Degrees;
        Provider {
            calculator: RefCell::new(calculator),
        }
    }

    /// Avalia os termos. Devolve o identificador `expressão\x01resposta` quando
    /// há uma expressão válida cujo resultado agrega algo.
    fn evaluate(&self, terms: &[String]) -> Option<String> {
        let expression = terms.join(" ");
        let expression = expression.trim();
        if expression.is_empty() {
            return None;
        }

        // Evita poluir a busca: um número solto não é resultado de calculadora.
        if expression.parse::<f64>().is_ok() {
            return None;
        }

        let value = self.calculator.borrow_mut().eval(expression).ok()?;
        let serializer = Serializer::new(DisplayFormat::Automatic, 10, 9);
        let answer = serializer.to_string(&value);

        // Quando o termo já é a resposta, o resultado não acrescenta nada.
        if answer == expression {
            return None;
        }

        Some(format!("{expression}{SEP}{answer}"))
    }

    fn result_meta(&self, identifier: &str) -> HashMap<String, glib::Variant> {
        let (expression, answer) = match identifier.split_once(SEP) {
            Some((expression, answer)) => (expression.to_string(), answer.to_string()),
            None => (identifier.to_string(), String::new()),
        };

        let mut meta = HashMap::new();
        meta.insert("id".to_string(), identifier.to_variant());
        // `name` é o texto grande da linha; a resposta é o que interessa.
        meta.insert("name".to_string(), answer.clone().to_variant());
        meta.insert(
            "description".to_string(),
            format!("{expression} = {answer}").to_variant(),
        );
        meta.insert("gicon".to_string(), "org.roseus.Calculator".to_variant());
        // Habilita o botão "copiar" no resultado do Shell.
        meta.insert("clipboardText".to_string(), answer.to_variant());
        meta
    }
}

fn launch_calculator() {
    // `gio` não expõe `DesktopAppInfo`; criar um AppInfo a partir do comando é
    // equivalente para o que o Shell precisa (abrir o app).
    match gio::AppInfo::create_from_commandline(
        "roseus-calculator",
        Some("Roseus Calculator"),
        gio::AppInfoCreateFlags::NONE,
    ) {
        Ok(app_info) => {
            if let Err(error) = app_info.launch(&[], gio::AppLaunchContext::NONE) {
                eprintln!("{BUS_NAME}: falha ao abrir a calculadora: {error}");
            }
        }
        Err(error) => eprintln!("{BUS_NAME}: não foi possível criar o AppInfo: {error}"),
    }
}

fn main() -> glib::ExitCode {
    let provider = std::rc::Rc::new(Provider::new());

    let node = match gio::DBusNodeInfo::for_xml(INTERFACE) {
        Ok(node) => node,
        Err(error) => {
            eprintln!("{BUS_NAME}: XML da interface inválido: {error}");
            return glib::ExitCode::FAILURE;
        }
    };
    let interface = match node.lookup_interface("org.gnome.Shell.SearchProvider2") {
        Some(interface) => interface.clone(),
        None => {
            eprintln!("{BUS_NAME}: interface ausente no XML");
            return glib::ExitCode::FAILURE;
        }
    };

    let connection = match gio::bus_get_sync(gio::BusType::Session, gio::Cancellable::NONE) {
        Ok(connection) => connection,
        Err(error) => {
            eprintln!("{BUS_NAME}: sem barramento de sessão: {error}");
            return glib::ExitCode::FAILURE;
        }
    };

    let provider_for_call = provider.clone();
    let on_call = move |_connection: gio::DBusConnection,
                        _sender: Option<&str>,
                        _path: &str,
                        _interface: Option<&str>,
                        method: &str,
                        parameters: glib::Variant,
                        invocation: gio::DBusMethodInvocation| {
        match method {
            // `GetSubsearchResultSet` recebe `(as, as)`; `GetInitialResultSet`
            // recebe `as`. O Variant chega como tuple, então a leitura tem que
            // casar com a assinatura do método.
            "GetInitialResultSet" | "GetSubsearchResultSet" => {
                let terms: Vec<String> = if method == "GetInitialResultSet" {
                    parameters
                        .get::<(Vec<String>,)>()
                        .map(|(terms,)| terms)
                        .unwrap_or_default()
                } else {
                    parameters
                        .get::<(Vec<String>, Vec<String>)>()
                        .map(|(_, terms)| terms)
                        .unwrap_or_default()
                };

                let results: Vec<String> = provider_for_call
                    .evaluate(&terms)
                    .into_iter()
                    .collect();
                // O retorno de um método D-Bus é sempre um tuple: `(as)`.
                invocation.return_value(Some(&(results,).to_variant()));
            }
            "GetResultMetas" => {
                // Assinatura `(as)`: o Variant chega como tuple de um elemento.
                let identifiers: Vec<String> = parameters
                    .get::<(Vec<String>,)>()
                    .map(|(identifiers,)| identifiers)
                    .unwrap_or_default();
                let metas: Vec<HashMap<String, glib::Variant>> = identifiers
                    .iter()
                    .map(|identifier| provider_for_call.result_meta(identifier))
                    .collect();
                invocation.return_value(Some(&(metas,).to_variant()));
            }
            "ActivateResult" | "LaunchSearch" => {
                launch_calculator();
                invocation.return_value(None);
            }
            other => {
                invocation.return_dbus_error(
                    "org.freedesktop.DBus.Error.UnknownMethod",
                    &format!("método desconhecido: {other}"),
                );
            }
        }
    };

    let registration = connection
        .register_object(OBJECT_PATH, &interface)
        .method_call(on_call)
        .build();

    if let Err(error) = registration {
        eprintln!("{BUS_NAME}: não foi possível exportar {OBJECT_PATH}: {error}");
        return glib::ExitCode::FAILURE;
    }

    // O D-Bus ativa o provider uma vez e o Shell espera que o processo dono do
    // nome permaneça vivo; se o nome já tem dono, este processo encerra.
    gio::bus_own_name_on_connection(
        &connection,
        BUS_NAME,
        gio::BusNameOwnerFlags::NONE,
        |_connection, _name| {},
        |_connection, _name| {
            eprintln!("{BUS_NAME}: nome já está em uso; encerrando");
            std::process::exit(0);
        },
    );

    glib::MainLoop::new(None, false).run();
    glib::ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_simple_expression() {
        let provider = Provider::new();
        let id = provider.evaluate(&["2+2".to_string()]);
        assert!(id.is_some(), "2+2 deveria produzir resultado");
        let id = id.unwrap();
        assert!(id.contains(SEP), "id deveria conter separador: {id}");
        assert!(id.ends_with("4"), "resposta deveria ser 4: {id}");
    }

    #[test]
    fn ignores_plain_number() {
        let provider = Provider::new();
        assert!(provider.evaluate(&["42".to_string()]).is_none());
    }

    #[test]
    fn empty_terms_yield_nothing() {
        let provider = Provider::new();
        assert!(provider.evaluate(&[]).is_none());
    }
}
