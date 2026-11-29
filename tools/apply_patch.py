"""Apply unified diffs without git/patch (Windows friendly).

Usage: python apply_patch.py <patch-file> <repo-root> [--check]

Applies the '--- a/path' / '+++ b/path' / '@@ -l,s +l,s @@' form. Hunks are
matched by their context lines, trying the expected position (accounting for
the lines already added/removed by earlier hunks) first, then a few lines
around it, and failing loudly when nothing matches.
"""
from __future__ import annotations

import sys
from pathlib import Path


def parse(patch_text: str):
    files = []
    lines = patch_text.splitlines(keepends=True)
    i = 0
    while i < len(lines):
        if lines[i].startswith("--- "):
            old = lines[i][4:].strip().split("\t")[0]
            new = lines[i + 1][4:].strip().split("\t")[0]
            i += 2
            hunks = []
            while i < len(lines) and lines[i].startswith("@@"):
                header = lines[i]
                old_start = int(header.split("-")[1].split(",")[0].split(" ")[0])
                i += 1
                body = []
                while i < len(lines) and not lines[i].startswith("@@") and not lines[i].startswith("--- "):
                    if lines[i].startswith("\\"):
                        i += 1
                        continue
                    body.append(lines[i])
                    i += 1
                hunks.append((old_start, body))
            files.append((old, new, hunks))
        else:
            i += 1
    return files


def strip_prefix(path: str) -> str:
    for prefix in ("a/", "b/"):
        if path.startswith(prefix):
            return path[len(prefix):]
    return path


def counts(body):
    old = sum(1 for l in body if l[:1] in (" ", "-", "\n", ""))
    new = sum(1 for l in body if l[:1] in (" ", "+", "\n", ""))
    return old, new


def try_at(text_lines, start, body):
    old_entries = [l for l in body if l[:1] in (" ", "-", "\n", "")]
    if start < 0 or start + len(old_entries) > len(text_lines):
        return None
    for k, entry in enumerate(old_entries):
        expected = entry[1:] if entry[:1] in (" ", "-", "+") else entry
        if text_lines[start + k].rstrip("\n") != expected.rstrip("\n"):
            return None
    out = list(text_lines[:start])
    for entry in body:
        if entry[:1] in (" ", "", "\n"):
            out.append(entry[1:] if entry[:1] == " " else entry)
        elif entry[:1] == "+":
            out.append(entry[1:])
    out.extend(text_lines[start + len(old_entries):])
    return out


def main() -> int:
    patch_path, repo = Path(sys.argv[1]), Path(sys.argv[2])
    check_only = len(sys.argv) > 3 and sys.argv[3] == "--check"
    files = parse(patch_path.read_text(encoding="utf-8"))
    changed = 0
    for old, new, hunks in files:
        rel = strip_prefix(new if new != "/dev/null" else old)
        target = repo / rel
        if not target.exists():
            print(f"MISSING {target}")
            return 1
        text_lines = target.read_bytes().decode("utf-8").splitlines(keepends=True)
        delta = 0
        for n, (old_start, body) in enumerate(hunks, 1):
            old_count, new_count = counts(body)
            wanted = old_start - 1 + delta
            for shift in (0, 1, -1, 2, -2, 3, -3, 4, -4, 5, -5):
                applied = try_at(text_lines, wanted + shift, body)
                if applied is not None:
                    text_lines = applied
                    delta += new_count - old_count
                    break
            else:
                print(f"HUNK {n} FAILED {rel} @@ -{old_start}")
                return 1
        print(f"{'would patch' if check_only else 'patched'} {rel} ({len(hunks)} hunks)")
        if not check_only:
            target.write_bytes("".join(text_lines).encode("utf-8"))
        changed += 1
    print(f"{'checked' if check_only else 'applied'} {changed} file(s)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
