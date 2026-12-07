#!/usr/bin/env python3
"""Monta um .deb do Roseus Calculator a partir do repo do app.

Uso: python3 tools/mkdeb.py [--version 51.1.0] [--out dist/]

Pressupõe que os binários release já foram compilados em rust/target/release/.
"""
import argparse
import os
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TARGET = ROOT / "rust" / "target" / "release"
PKGNAME = "roseus-calculator"
MAINTAINER = "Roseus Project <gnustella-lab@users.noreply.github.com>"


def run(*cmd, **kw):
    print("+", " ".join(str(c) for c in cmd))
    subprocess.run(cmd, check=True, **kw)


def sh(cmd):
    return subprocess.run(cmd, shell=True, check=True, capture_output=True, text=True).stdout


def main():
    ap = argparse.ArgumentParser()
    # O epoch 1: faz o dpkg tratar 0.3.2 como SUPERIOR ao 51.1.0 que o repo
    # APT ja publicou. Sem ele, quem tem o 51.1.0 instalado nao atualiza
    # (o apt ve downgrade e recusa). O numero de exibicao continua 0.3.2,
    # que e o que aparece no dialogo "Sobre".
    ap.add_argument("--version", default="1:0.3.2")
    ap.add_argument("--out", default=str(ROOT / "dist"))
    ap.add_argument("--help-tree", default="",
                    help="árvore share/help pré-construída (com traduções)")
    args = ap.parse_args()

    version = args.version
    stage = Path("/tmp") / f"roseus-deb-{version}"
    if stage.exists():
        shutil.rmtree(stage)
    pkgroot = stage / f"{PKGNAME}_{version}_amd64"
    debian = pkgroot / "DEBIAN"
    debian.mkdir(parents=True)

    # --- binários ---------------------------------------------------------
    bindir = pkgroot / "usr" / "bin"
    bindir.mkdir(parents=True)
    for b in ("roseus-calculator", "gcalccmd"):
        src = TARGET / b
        if not src.exists():
            sys.exit(f"binário ausente: {src} (rode cargo build --release antes)")
        shutil.copy2(src, bindir / b)
        (bindir / b).chmod(0o755)

    libexec = pkgroot / "usr" / "libexec"
    libexec.mkdir(parents=True)
    shutil.copy2(TARGET / "roseus-calculator-search-provider",
                 libexec / "roseus-calculator-search-provider")
    (libexec / "roseus-calculator-search-provider").chmod(0o755)

    # Compatibilidade: o Cinnamon chama `gnome-calculator` pela tecla de atalho
    # (org.cinnamon.desktop.default-applications.calculator) e o pacote antigo
    # fornecia esse nome. O symlink mantém o atalho funcionando após a troca.
    (bindir / "gnome-calculator").symlink_to("roseus-calculator")

    share = pkgroot / "usr" / "share"

    # --- desktop file traduzido ------------------------------------------
    appdir = share / "applications"
    appdir.mkdir(parents=True)
    tmp = stage / "tmp"
    tmp.mkdir()
    desktop_in = tmp / "org.roseus.Calculator.desktop.in"
    shutil.copy2(ROOT / "data" / "org.roseus.Calculator.desktop.in", desktop_in)
    run("msgfmt", "--desktop", f"--template={desktop_in}", "-d", str(ROOT / "po"),
        "-o", str(appdir / "org.roseus.Calculator.desktop"))

    # --- metainfo traduzido ----------------------------------------------
    metadir = share / "metainfo"
    metadir.mkdir(parents=True)
    metainfo_in = tmp / "org.roseus.Calculator.metainfo.xml.in"
    text = (ROOT / "data" / "org.roseus.Calculator.metainfo.xml.in").read_text()
    metainfo_in.write_text(text.replace("@app_id@", "org.roseus.Calculator"))
    run("msgfmt", "--xml", f"--template={metainfo_in}", "-d", str(ROOT / "po"),
        "-o", str(metadir / "org.roseus.Calculator.metainfo.xml"))

    # --- gschema, ícones, dbus, search provider --------------------------
    schema_dir = share / "glib-2.0" / "schemas"
    schema_dir.mkdir(parents=True)
    shutil.copy2(ROOT / "data" / "org.roseus.calculator.gschema.xml", schema_dir)

    icons = {
        "scalable/apps/org.roseus.Calculator.svg":
            "icons/hicolor/scalable/apps/org.roseus.Calculator.svg",
        "symbolic/apps/org.roseus.Calculator-symbolic.svg":
            "icons/hicolor/symbolic/apps/org.roseus.Calculator-symbolic.svg",
    }
    for dest, src in icons.items():
        d = share / "icons" / "hicolor" / dest
        d.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(ROOT / "data" / src, d)

    dbus_dir = share / "dbus-1" / "services"
    dbus_dir.mkdir(parents=True)
    (dbus_dir / "org.roseus.Calculator.SearchProvider.service").write_text(
        "[D-BUS Service]\n"
        "Name=org.roseus.Calculator.SearchProvider\n"
        "Exec=/usr/libexec/roseus-calculator-search-provider\n"
    )

    sp_dir = share / "gnome-shell" / "search-providers"
    sp_dir.mkdir(parents=True)
    shutil.copy2(ROOT / "search-provider" / "org.roseus.Calculator-search-provider.ini", sp_dir)

    # --- man ---------------------------------------------------------------
    mandir = share / "man" / "man1"
    mandir.mkdir(parents=True)
    for m in ("roseus-calculator.1", "gcalccmd.1"):
        shutil.copy2(ROOT / "data" / m, mandir / m)

    # --- traduções (.mo) ---------------------------------------------------
    locdir = share / "locale"
    for po in sorted((ROOT / "po").glob("*.po")):
        lang = po.stem
        d = locdir / lang / "LC_MESSAGES"
        d.mkdir(parents=True)
        run("msgfmt", "-o", str(d / "roseus-calculator.mo"), str(po))

    # --- ajuda (Mallard): C + traduções ------------------------------------
    # O help é traduzido com itstool (via meson/gnome.yelp). Sem itstool não há
    # como traduzir as páginas: nesse caso reaproveita-se a árvore pré-construída
    # passada em --help-tree (ou instala-se só o C, e o yelp cai para o C).
    helpdir = share / "help"
    if args.help_tree and Path(args.help_tree).is_dir():
        shutil.copytree(Path(args.help_tree), helpdir)
        print(f"  help: reaproveitado de {args.help_tree}")
    else:
        src_c = ROOT / "help" / "C"
        for f in src_c.iterdir():
            dest = helpdir / "C" / "roseus-calculator" / f.name
            dest.parent.mkdir(parents=True, exist_ok=True)
            if f.is_file():
                shutil.copy2(f, dest)
            elif f.is_dir():
                shutil.copytree(f, dest, dirs_exist_ok=True)
        print("  help: apenas C (itstool ausente)")

    # --- copyright e changelog --------------------------------------------
    docdir = share / "doc" / PKGNAME
    docdir.mkdir(parents=True)
    shutil.copy2(ROOT / "COPYING", docdir / "copyright")
    (docdir / "changelog.Debian").write_text(
        f"{PKGNAME} ({version}) unstable; urgency=medium\n\n"
        "  * Pacote gerado a partir do código-fonte Rust do Roseus Calculator.\n\n"
        f" -- {MAINTAINER}  Thu, 04 Dec 2026 12:00:00 -0300\n"
    )

    # --- DEBIAN/control ----------------------------------------------------
    installed_size = int(sh(f"du -sk {pkgroot}").split()[0])
    control = f"""Package: {PKGNAME}
Version: {version}
Section: gnome
Priority: optional
Architecture: amd64
Maintainer: {MAINTAINER}
Installed-Size: {installed_size}
Depends: libc6 (>= 2.34), libglib2.0-0t64 (>= 2.79.0), libgtk-4-1 (>= 4.10), libadwaita-1-0 (>= 1.5), libgtksourceview-5-0 (>= 5.10)
Recommends: yelp
Suggests: yelp | gnome-user-docs
Conflicts: gnome-calculator
Replaces: gnome-calculator
Provides: gnome-calculator
Homepage: https://gnustella-lab.github.io/Linux-Roseus/
Description: Roseus Calculator - calculadora científica em Rust
 Calculadora com modos básico, avançado, financeiro, de programação e de
 conversão. O motor matemático é escrito em Rust e usa MPC/MPFR/GMP para
 aritmética de precisão arbitrária.
 .
 Este pacote substitui funcionalmente o gnome-calculator e fornece os
 binários roseus-calculator e gcalccmd, além do search provider do GNOME
 Shell e do Cinnamon.
"""
    (debian / "control").write_text(control)

    # --- maintainer scripts -------------------------------------------------
    (debian / "postinst").write_text(
        "#!/bin/sh\nset -e\n"
        "if [ \"$1\" = configure ]; then\n"
        "  command -v glib-compile-schemas >/dev/null 2>&1 && \\\n"
        "    glib-compile-schemas /usr/share/glib-2.0/schemas || true\n"
        "  command -v update-desktop-database >/dev/null 2>&1 && \\\n"
        "    update-desktop-database -q /usr/share/applications || true\n"
        "fi\n"
        "#DEBHELPER#\nexit 0\n"
    )
    (debian / "postinst").chmod(0o755)
    (debian / "prerm").write_text("#!/bin/sh\nset -e\n#DEBHELPER#\nexit 0\n")
    (debian / "prerm").chmod(0o755)
    (debian / "postrm").write_text(
        "#!/bin/sh\nset -e\n"
        "if [ \"$1\" = remove ]; then\n"
        "  command -v glib-compile-schemas >/dev/null 2>&1 && \\\n"
        "    glib-compile-schemas /usr/share/glib-2.0/schemas || true\n"
        "fi\n"
        "#DEBHELPER#\nexit 0\n"
    )
    (debian / "postrm").chmod(0o755)

    # --- permissões e build -------------------------------------------------
    for path in pkgroot.rglob("*"):
        if path.is_dir():
            path.chmod(0o755)
        elif not path.is_symlink():
            parent = path.parent
            if parent == debian:
                continue
            path.chmod(0o755 if os.access(path, os.X_OK) else 0o644)
    for s in (debian / "postinst", debian / "prerm", debian / "postrm"):
        s.chmod(0o755)

    outdir = Path(args.out)
    outdir.mkdir(parents=True, exist_ok=True)
    deb = outdir / f"{PKGNAME}_{version}_amd64.deb"
    run("dpkg-deb", "--root-owner-group", "-Zxz", "--build", str(pkgroot), str(deb))
    print(f"\nOK: {deb} ({deb.stat().st_size / 1024 / 1024:.1f} MB)")


if __name__ == "__main__":
    main()
