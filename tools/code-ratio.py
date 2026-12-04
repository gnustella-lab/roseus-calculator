#!/usr/bin/env python3
"""Report the language composition of this project's code.

GitHub's language bar counts bytes across the whole repository, so it is
dominated by the 12 MB of translations under `po/` and it also lags behind
whenever Linguist's background job has not re-run. This script answers the
question that actually matters: of the code in this project, how much is Rust?

    python3 tools/code-ratio.py
    python3 tools/code-ratio.py --by-file
"""

import argparse
import os
import subprocess
import sys

# Files that are code shipped by this project.
CODE = {".rs": "Rust", ".c": "C", ".h": "C"}

# Kept in the tree as a test fixture, not as source of this project.
FIXTURE_PREFIXES = ("rust/gcalc-core/legacy/",)
FIXTURE_EXTENSIONS = {".vala": "Vala (vendored fixture)"}


def tracked_files():
    result = subprocess.run(
        ["git", "ls-files"], capture_output=True, text=True, check=True
    )
    return [line for line in result.stdout.splitlines() if line]


def classify(path):
    for prefix in FIXTURE_PREFIXES:
        if path.startswith(prefix):
            extension = os.path.splitext(path)[1].lower()
            if extension in FIXTURE_EXTENSIONS:
                return FIXTURE_EXTENSIONS[extension]
    extension = os.path.splitext(path)[1].lower()
    return CODE.get(extension)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--by-file", action="store_true", help="list each file")
    arguments = parser.parse_args()

    totals = {}
    per_file = []

    for path in tracked_files():
        language = classify(path)
        if language is None:
            continue
        try:
            size = os.path.getsize(path)
        except OSError:
            continue
        totals[language] = totals.get(language, 0) + size
        per_file.append((language, size, path))

    if not totals:
        print("no code files found", file=sys.stderr)
        return 1

    project_bytes = sum(
        size for language, size in totals.items() if not language.endswith("fixture)")
    )
    rust_bytes = totals.get("Rust", 0)

    if arguments.by_file:
        for language, size, path in sorted(per_file, key=lambda item: -item[1]):
            print(f"{size:9} {language:26} {path}")
        print()

    width = max(len(language) for language in totals)
    for language, size in sorted(totals.items(), key=lambda item: -item[1]):
        print(f"{language:<{width}}  {size:9} bytes")

    print()
    print(f"Code of this project: {project_bytes} bytes")
    if project_bytes:
        print(f"  Rust: {rust_bytes} bytes = {100 * rust_bytes / project_bytes:.1f}%")
    fixture = totals.get("Vala (vendored fixture)", 0)
    if fixture:
        print(
            f"  Vala fixture (not project source): {fixture} bytes "
            f"= {100 * fixture / (project_bytes + fixture):.1f}% of code"
        )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
