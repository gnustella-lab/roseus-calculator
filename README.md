# Roseus Calculator

Roseus Calculator is an application that solves mathematical equations and is
suitable as a default application in a Desktop environment. It is the default
calculator for the Roseus Linux distribution.

This project is derived from GNOME Calculator; the original copyright notices
are preserved in the source files.

## Useful links

- Source and issues: <https://github.com/gnustella-lab/roseus-calculator>

## Building the application (Vala + GTK4)

Requires GTK 4, libadwaita, GtkSourceView 5, MPC, MPFR and GMP.

```sh
meson setup build
ninja -C build
meson test -C build
```

## Building the Rust engine

The math engine is also available as a standalone Rust workspace under `rust/`:

```sh
cd rust
cargo build --workspace
cargo test --workspace
```

Requires `libgmp-dev`, `libmpfr-dev`, `libmpc-dev` and, for the GTK front end,
the GTK4 / libadwaita / GtkSourceView development packages.

## License

GPL-3.0-or-later. See `COPYING`.
