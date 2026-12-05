#!/usr/bin/env python3
"""Extrai as mensagens traduzíveis do Roseus Calculator para um .pot.

O xgettext não entende Rust, então este script faz o trabalho: lê os arquivos
listados em `po/POTFILES` e extrai

  - chamadas `translate("...")` do código Rust;
  - `Name=`, `Comment=` e `Keywords=` do .desktop;
  - `<name>`, `<summary>` e `<developer_name>` do metainfo.

As duas últimas são necessárias porque o `msgfmt --desktop/--xml` resolve as
traduções a partir deste catálogo: sem elas no POT, o msgmerge marca as
entradas correspondentes como obsoletas e o launcher volta a sair em inglês.

Uso: python3 po/extract.py
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
POT = ROOT / "po" / "roseus-calculator.pot"

# `translate("...")` e `translate(\n    "...",\n)` — a string pode estar em uma
# linha seguinte por causa da formatação do rustfmt.
CALL = re.compile(r'translate\(\s*"((?:[^"\\]|\\.)*)"', re.S)

# Chaves do .desktop que aparecem no launcher. `Keywords` é uma lista terminada
# em ponto e vírgula, traduzida como uma unidade.
DESKTOP_KEY = re.compile(r'^(Name|Comment|Keywords)=(.*)$', re.M)

# Elementos do metainfo cujo texto é traduzido.
METAINFO_TAG = re.compile(
    r'<(name|summary|developer_name)>([^<]+)</\1>', re.M
)

HEADER = """\
# Traduções do Roseus Calculator.
# Este arquivo é gerado por po/extract.py a partir de po/POTFILES.
#, fuzzy
msgid ""
msgstr ""
"Project-Id-Version: roseus-calculator\\n"
"Report-Msgid-Bugs-To: https://github.com/gnustella-lab/roseus-calculator/issues\\n"
"POT-Creation-Date: 2026-12-04 12:00-0300\\n"
"PO-Revision-Date: YEAR-MO-DA HO:MI+ZONE\\n"
"Last-Translator: FULL NAME <EMAIL@ADDRESS>\\n"
"Language-Team: LANGUAGE <LL@li.org>\\n"
"Language: \\n"
"MIME-Version: 1.0\\n"
"Content-Type: text/plain; charset=UTF-8\\n"
"Content-Transfer-Encoding: 8bit\\n"
"Plural-Forms: nplurals=2; plural=(n > 1);\\n"
"""


def unescape(value: str) -> str:
    return value.replace('\\"', '"').replace("\\\\", "\\")


def collect() -> dict[str, list[str]]:
    """Mapa mensagem -> lista de `arquivo:linha` onde ela aparece."""
    messages: dict[str, list[str]] = {}

    potfiles = ROOT / "po" / "POTFILES"
    for entry in potfiles.read_text(encoding="utf-8").splitlines():
        entry = entry.strip()
        if not entry or entry.startswith("#"):
            continue
        path = ROOT / entry
        if not path.exists():
            print(f"aviso: {entry} não existe", file=sys.stderr)
            continue
        text = path.read_text(encoding="utf-8", errors="replace")
        suffix = path.suffix

        if suffix == ".rs":
            for match in CALL.finditer(text):
                message = unescape(match.group(1))
                if not message:
                    continue
                line = text.count("\n", 0, match.start()) + 1
                messages.setdefault(message, []).append(f"{entry}:{line}")
        elif suffix == ".in" and path.name.endswith(".desktop.in"):
            for match in DESKTOP_KEY.finditer(text):
                # `Name` é o nome do produto e não se traduz; só os campos
                # abaixo aparecem localizados no launcher.
                if match.group(1) == "Name":
                    continue
                message = match.group(2).strip()
                if not message:
                    continue
                line = text.count("\n", 0, match.start()) + 1
                messages.setdefault(message, []).append(f"{entry}:{line}")
        elif suffix == ".in" and path.name.endswith(".metainfo.xml.in"):
            for match in METAINFO_TAG.finditer(text):
                message = match.group(2).strip()
                if not message:
                    continue
                line = text.count("\n", 0, match.start()) + 1
                messages.setdefault(message, []).append(f"{entry}:{line}")

    return messages


def quote(message: str) -> str:
    escaped = message.replace("\\", "\\\\").replace('"', '\\"')
    return f'"{escaped}"'


def main() -> int:
    messages = collect()
    if not messages:
        print("erro: nenhuma mensagem extraída", file=sys.stderr)
        return 1

    out = [HEADER]
    for message in sorted(messages):
        for location in messages[message]:
            out.append(f"#: {location}\n")
        out.append(f"msgid {quote(message)}\n")
        out.append('msgstr ""\n\n')

    POT.write_text("".join(out), encoding="utf-8")
    print(f"{len(messages)} mensagens -> {POT.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
