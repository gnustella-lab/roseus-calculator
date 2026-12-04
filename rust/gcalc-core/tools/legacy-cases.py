#!/usr/bin/env python3
"""Report how many legacy equation cases the Rust engine reproduces.

`legacy/test-equation.vala` is the upstream GNOME Calculator conformance suite,
kept verbatim so the parity number in the README stays reproducible. This script
is only a *lister*: it extracts the active cases and their expected values. The
actual comparison runs in `tests/conformance.rs`, which evaluates each case with
the real engine.

Usage:
    python3 tools/legacy-cases.py            # summary
    python3 tools/legacy-cases.py --tsv      # machine-readable dump
"""

import argparse
import json
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
SUITE = HERE.parent / "legacy" / "test-equation.vala"

# Settings the suite mutates between test groups.
DEFAULTS = {
    "number_base": 10,
    "wordlen": 32,
    "angle_units": "DEGREES",
    "enable_conversions": False,
    "enable_variables": False,
}

SETTING_RE = re.compile(
    r"^\s*(number_base|wordlen|angle_units|enable_conversions|enable_variables)"
    r"\s*=\s*([A-Za-z_0-9.]+)\s*;"
)
CASE_RE = re.compile(
    r'\btest\s*\(\s*"((?:[^"\\]|\\.)*)"\s*,\s*"((?:[^"\\]|\\.)*)"\s*,\s*([A-Za-z_.0-9]+)\s*\)'
)


def unescape(value: str) -> str:
    """Decode the escapes the Vala source uses, without touching UTF-8.

    `bytes.decode("unicode_escape")` is latin-1 based and mangles multi-byte
    characters (`²` becomes `Â²`), so handle only the escapes that can appear in
    a Vala string literal.
    """
    result = []
    index = 0
    while index < len(value):
        character = value[index]
        if character != "\\":
            result.append(character)
            index += 1
            continue
        index += 1
        if index >= len(value):
            result.append("\\")
            break
        escape = value[index]
        index += 1
        simple = {"n": "\n", "t": "\t", "r": "\r", "\\": "\\", '"': '"', "'": "'", "0": "\0"}
        if escape in simple:
            result.append(simple[escape])
        elif escape == "u" and index + 4 <= len(value):
            result.append(chr(int(value[index : index + 4], 16)))
            index += 4
        elif escape == "x" and index + 2 <= len(value):
            result.append(chr(int(value[index : index + 2], 16)))
            index += 2
        else:
            # Unknown escape: keep it verbatim so nothing is silently dropped.
            result.append("\\")
            result.append(escape)
    return "".join(result)


def collect():
    settings = dict(DEFAULTS)
    cases = []
    in_block_comment = False

    for line_number, line in enumerate(SUITE.read_text(encoding="utf-8").splitlines(), 1):
        stripped = line.strip()

        if in_block_comment:
            if "*/" in stripped:
                in_block_comment = False
            continue
        if stripped.startswith("/*") and "*/" not in stripped:
            in_block_comment = True
            continue
        if stripped.startswith("//") or stripped.startswith("/*"):
            continue

        # Drop trailing comments before matching, so a commented-out case is not
        # mistaken for an active one.
        code = re.sub(r"//.*$", "", line)

        setting = SETTING_RE.match(code)
        if setting:
            key, value = setting.group(1), setting.group(2)
            if key in ("number_base", "wordlen") and value.isdigit():
                settings[key] = int(value)
            elif key == "angle_units":
                settings[key] = value.split(".")[-1]
            elif value in ("true", "false"):
                settings[key] = value == "true"
            continue

        case = CASE_RE.search(code)
        if case:
            cases.append(
                {
                    "expression": unescape(case.group(1)),
                    "expected": unescape(case.group(2)),
                    "expected_error": case.group(3),
                    "number_base": settings["number_base"],
                    "wordlen": settings["wordlen"],
                    "angle_units": settings["angle_units"],
                    "conversions": settings["enable_conversions"],
                    "variables": settings["enable_variables"],
                    "line": line_number,
                }
            )

    return cases


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--tsv", action="store_true", help="emit TSV instead of a summary")
    parser.add_argument("--json", action="store_true", help="emit JSON instead of a summary")
    arguments = parser.parse_args()

    if not SUITE.exists():
        print(f"suite not found: {SUITE}", file=sys.stderr)
        return 1

    cases = collect()

    if arguments.json:
        json.dump(cases, sys.stdout, ensure_ascii=False, indent=2)
        print()
        return 0
    if arguments.tsv:
        for case in cases:
            print(
                "\t".join(
                    [
                        case["expression"],
                        case["expected"],
                        case["expected_error"],
                        str(case["number_base"]),
                        str(case["wordlen"]),
                        case["angle_units"],
                        "1" if case["conversions"] else "0",
                        "1" if case["variables"] else "0",
                        str(case["line"]),
                    ]
                )
            )
        return 0

    with_value = sum(1 for case in cases if case["expected_error"] == "0")
    print(f"{len(cases)} active cases in {SUITE.name}")
    print(f"  expect a value: {with_value}")
    print(f"  expect an error: {len(cases) - with_value}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
