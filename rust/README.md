# gcalc-core — motor matemático em Rust

Motor matemático do Roseus Calculator. É um crate independente: não depende de
GTK e pode ser usado por qualquer front end Rust, além de expor uma ABI C.

O workspace tem quatro crates:

| Crate | O que é |
| --- | --- |
| `gcalc-core` | o motor (este documento) |
| `roseus-calculator` | front end GTK4 (`gtk4-rs`, libadwaita, GtkSourceView) |
| `gcalccmd` | front end de linha de comando |
| `search-provider` | search provider do GNOME Shell (stub) |

O projeto foi portado do GNOME Calculator (Vala) e não contém mais código Vala.
A suíte de conformidade original foi preservada em `legacy/` para que o número
de paridade continue verificável.

## O que tem

| Área | Arquivo (`gcalc-core/src/`) |
| --- | --- |
| Números (complexos reais+imaginários) | `number.rs` via MPC/MPFR/GMP (`rug`), precisão padrão 1000 bits |
| Lexer / parser Pratt | `lexer.rs`, `parser.rs` |
| Funções embutidas + financeiras | `functions.rs`, `financial.rs` |
| Conversão `in`/`to`, unidades e moedas | `units.rs`, `currency.rs` |
| Serialização/formatos | `format.rs` (`Serializer`) |
| Orçamento de avaliação | `budget.rs` |
| Erros | `error.rs` |
| FFI C | `ffi.rs`, `include/gcalc_core.h`, `vala/gcalc_core.vapi` |

Inclui `i`, `arg`, `conj`, `re`, `im`, `cis`, as funções financeiras (`ctrm`,
`ddb`, `fv`, `gpm`, `pmt`, `pv`, `rate`, `sln`, `syd`, `term`), conversão de
unidades/moedas e parsing de taxas de câmbio (ECB/IMF/UNT/BOC) em texto.

## Conformidade

A suíte original está em `legacy/test-equation.vala` (561 casos ativos).
`tools/legacy-cases.py` extrai os casos e `tests/conformance.rs` os avalia com o
motor real:

```sh
cargo test -p gcalc-core --test conformance -- --nocapture
# legacy suite: 426/561 passing (75.9%)
```

O teste falha se a paridade cair abaixo do piso registrado, então o número não
regride em silêncio.

As diferenças restantes são: ~80 sintaxes de entrada não suportadas (conversão
de base, notação Unicode, literais com subscrito, símbolos de fração e grau),
5 valores numéricos diferentes, ~30 casos em que a Vala levantava erro e o Rust
devolve valor, e ~10 com código de erro diferente.

## Build

Requer Rust 1.92+ e as bibliotecas GMP/MPFR/MPC (usadas por `rug`):

```sh
# Debian/Ubuntu
sudo apt install build-essential m4 pkg-config libgmp-dev libmpfr-dev libmpc-dev

cargo build --workspace --release
cargo test --workspace
```

Para o crate com UI faltam ainda `libgtk-4-dev`, `libadwaita-1-dev` (>= 1.8) e
`libgtksourceview-5-dev`.

## Uso a partir do Rust

```rust
use gcalc_core::{AngleUnit, Calculator};

let mut calc = Calculator::new();
calc.angle = AngleUnit::Degrees;
let result = calc.eval("sin(30) + 2^3").unwrap();
println!("{result}");
```

## Uso a partir de C ou Vala (FFI)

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

A ABI é mínima: avaliar uma expressão, recuperar o último erro, liberar string.
Para configuração (ângulo, base, word size, variáveis) use a API Rust; o objetivo
da ABI é embedding, não controle total.

## CI

`.github/workflows/rust.yml` roda `cargo fmt --check`, `clippy -D warnings`, a
suíte de testes (incluindo conformidade), o build de release e a checagem do
header C.
