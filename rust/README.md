# gcalc-core — motor matemático em Rust

Port em Rust do motor matemático do Roseus Calculator. O crate substitui a camada
de cálculo da implementação Vala (`lib/` + `libmpfr/`).

O workspace tem quatro crates:

| Crate | O que é |
| --- | --- |
| `gcalc-core` | o motor (este documento) |
| `roseus-calculator` | front end GTK4 em Rust (`gtk4-rs`, libadwaita, GtkSourceView) |
| `gcalccmd` | front end de linha de comando |
| `search-provider` | search provider do GNOME Shell (stub) |

## O que já foi portado

| Área | Arquivo (`gcalc-core/src/`) |
| --- | --- |
| Números (complexos reais+imaginários) | `number.rs` via MPC/MPFR/GMP (`rug`), precisão padrão 1000 bits |
| Lexer / parser Pratt | `lexer.rs`, `parser.rs` |
| Funções embutidas + financeiras | `functions.rs`, `financial.rs` |
| Conversão `in`/`to`, unidades e moedas | `units.rs`, `currency.rs` (+ parsers de providers) |
| Serialização/formatos | `format.rs` (`Serializer`) |
| Orçamento de avaliação | `budget.rs` |
| Erros | `error.rs` |
| FFI C | `ffi.rs`, `include/gcalc_core.h`, `vala/gcalc_core.vapi` |

Inclui: `i`, `arg`, `conj`, `re`, `im`, `cis`, funções financeiras (`ctrm`,
`ddb`, `fv`, `gpm`, `pmt`, `pv`, `rate`, `sln`, `syd`, `term`), conversão de
unidades/moedas e carregamento de taxas via parsers em texto (ECB/IMF/UNT/BOC).

## Conformidade com a implementação Vala

Medido contra `tests/test-equation.vala` (561 casos ativos):

```
438 / 561  passando (78,1%)
```

As 123 falhas se dividem em: 90 casos em que o Rust rejeita uma sintaxe que a
Vala aceita (conversão de base, notação Unicode, literais com subscrito,
frações), 5 com valor numérico diferente, 6 em que o Rust resolve e a Vala
rejeita, e 22 com código de erro diferente.

Detalhamento completo no `README.md` da raiz do repositório.

## Ainda não portado

- Integração no `meson.build` (delegar `EquationParser` ao FFI).
- Download de providers de câmbio (só o parsing existe).
- `Number`: fatoração, parsing em base arbitrária na API pública, e alguns
  helpers inteiros que a Vala expõe.
- Spans de erro: o motor reporta o erro, mas não o intervalo de token que a UI
  precisa para sublinhar.
- i18n (gettext).

## Build local

Requer Rust 1.92+ e as bibliotecas GMP/MPFR/MPC (usadas por `rug`):

```sh
# Debian/Ubuntu
sudo apt install build-essential m4 pkg-config libgmp-dev libmpfr-dev libmpc-dev

cd rust
cargo build --workspace --release
cargo test --workspace
```

Para os crates com UI, faltam ainda `libgtk-4-dev`, `libadwaita-1-dev` e
`libgtksourceview-5-dev`.

## Uso a partir do Rust

```rust
use gcalc_core::{Calculator, AngleUnit};

let mut calc = Calculator::new();
calc.angle = AngleUnit::Degrees;
let result = calc.eval("sin(30) + 2^3").unwrap();
println!("{result}");
```

## Uso a partir da UI Vala (FFI)

O crate gera `staticlib`/`cdylib`. O header e o `.vapi` estão em
`gcalc-core/include/gcalc_core.h` e `gcalc-core/vala/gcalc_core.vapi`.

```c
#include "gcalc_core.h"

char *result = gcalc_eval("1+2*3");
if (result != NULL) {
    printf("%s\n", result);
    gcalc_string_free(result);
} else {
    printf("erro: %s\n", gcalc_last_error());
}
```

Para integrar ao Meson, compile o crate como `staticlib` e adicione o header/vapi
às dependências da `static_library('calculator', ...)` existente.

## CI

`.github/workflows/rust.yml` roda `cargo fmt --check`, `clippy -D warnings`, a
suíte de testes, o build de release e a checagem do header C, em cada push que
toca `rust/**`.
