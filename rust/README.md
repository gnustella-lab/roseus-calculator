# gcalc-core — motor matemático em Rust

Port em Rust do motor matemático do Roseus Calculator. A UI GTK4 continua em
Vala; este crate substitui a camada de cálculo (`lib/` + `libmpfr/`).

## O que já foi portado

| Área | Rust (`rust/src/`) |
| --- | --- |
| Números (complexos reais+imaginários) | `number.rs` via MPC/MPFR/GMP (`rug`), precisão padrão 1000 bits |
| Lexer / parser Pratt | `lexer.rs`, `parser.rs` (precedência compatível com `equation-parser.vala`) |
| Funções embutidas + financeiras | `functions.rs`, `financial.rs` |
| Conversão `in`/`to`, unidades e moedas | `units.rs`, `currency.rs` (+ parsers de providers) |
| Serialização/formatos | `format.rs` (`Serializer`) |
| Orçamento de avaliação | `budget.rs` |
| FFI C | `ffi.rs`, `include/gcalc_core.h`, `vala/gcalc_core.vapi` |

Inclui: `i`, `arg`, `conj`, `re`, `im`, `cis`, funções financeiras (`ctrm`, `ddb`, `fv`, `gpm`, `pmt`, `pv`, `rate`, `sln`, `syd`, `term`), conversão de unidades/moedas e carregamento de taxas via parsers (ECB/IMF/UNT/BOC) em texto.

## Ainda não portado

- Integração total no `meson.build`/build Vala (delegar `EquationParser` ao FFI) — documentação em `README`/headers.
- Download automático de providers de câmbio embutido na engine (hoje via `CurrencyManager` em Rust com entrada de texto).
- Cobertura 100% idêntica ao `serializer.vala` em todos os casos de borda (ajustes incrementais possíveis).
- Parser alternativo `gcalc/` e algumas funções do app ainda sem 1:1.

## Build local

Requer Rust e as bibliotecas GMP/MPFR/MPC (usadas por `rug`):

```sh
# Debian/Ubuntu
sudo apt install build-essential m4 pkg-config libgmp-dev libmpfr-dev libmpc-dev

cd rust
cargo test --release
cargo build --release
```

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
`rust/include/gcalc_core.h` e `rust/vala/gcalc_core.vapi`.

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
às dependências da `static_library('calculator', ...)` existente. A chamada de
`EquationParser` em `lib/math-equation.vala` passa a delegar para `gcalc_eval`.

## CI

`.github/workflows/rust.yml` compila e roda os testes em cada push/PR que toca
`rust/**`, instalando GMP/MPFR/MPC no runner do GitHub Actions.
