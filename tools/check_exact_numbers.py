# Exact decimals must be dyadic; cited marks document measurements, exact-ok marks limits or tables.
"""Reject rounded decimal literals in the selected Rust source files."""

from __future__ import annotations

import re
import sys
from fractions import Fraction
from pathlib import Path

_IGNORED = re.compile(
    r'(?:br|cr|r)(?P<hashes>#*)"[\s\S]*?"(?P=hashes)'
    r'|(?:b|c)?"(?:\\[\s\S]|[^"\\])*"'
    r"|b?'(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F_]+\}|[^\n])|[^'\\\n])'"
)
_IDENTIFIER = re.compile(r"[a-zA-Z_][a-zA-Z_0-9]*")
_TOKEN = re.compile(
    r"[a-zA-Z_][a-zA-Z_0-9]*"
    r"|0[xob][a-zA-Z_0-9]+"
    r"|[0-9][0-9_]*(?:\.(?![.a-zA-Z_])[0-9_]*)?"
    r"(?:[eE][+-]?[0-9_]+)?(?:[a-zA-Z][a-zA-Z_0-9]*)?"
    r"|\.\.=?|[^\s]"
)
_MARK = re.compile(r"^(cited|exact-ok)(-begin|-end)?(?::(.*))?$")


def blank(text: str) -> str:
    """Hide a token without changing line numbers or token boundaries."""
    return re.sub(r"[^\n]", " ", text)


def block_end(text: str, start: int) -> int:
    """Find the end of a possibly nested Rust block comment."""
    depth = 1
    cursor = start + 2
    while cursor < len(text) and depth:
        pair = text[cursor : cursor + 2]
        if pair == "/*":
            depth += 1
            cursor += 2
        elif pair == "*/":
            depth -= 1
            cursor += 2
        else:
            cursor += 1
    return cursor


def rust_code(text: str) -> tuple[str, dict[int, str]]:
    """Mask Rust comments and literals, retaining actual line comments for marks."""
    chunks: list[str] = []
    comments: dict[int, str] = {}
    cursor = 0
    line = 1
    while cursor < len(text):
        end = cursor + 1
        if text.startswith("//", cursor):
            end = text.find("\n", cursor)
            if end == -1:
                end = len(text)
            comments[line] = text[cursor + 2 : end].strip()
        elif text.startswith("/*", cursor):
            end = block_end(text, cursor)
        elif match := _IGNORED.match(text, cursor):
            end = match.end()
        else:
            # Consume whole identifiers so their trailing r cannot start a raw string.
            match = _IDENTIFIER.match(text, cursor)
            if match:
                end = match.end()
            chunks.append(text[cursor:end])
            line += text[cursor:end].count("\n")
            cursor = end
            continue
        chunk = text[cursor:end]
        chunks.append(blank(chunk))
        line += chunk.count("\n")
        cursor = end
    return "".join(chunks), comments


def decimal_literals(code: str) -> dict[int, list[str]]:
    """Extract decimal float tokens, excluding integers, radices and tuple fields."""
    literals: dict[int, list[str]] = {}
    previous = ""
    line = 1
    cursor = 0
    for match in _TOKEN.finditer(code):
        line += code.count("\n", cursor, match.start())
        cursor = match.end()
        token = match.group()
        if token[0].isdigit() and previous != "." and not token.startswith(("0x", "0o", "0b")):
            if re.search(r"[ui](?:8|16|32|64|128|size)$", token):
                previous = token
                continue
            value = token.removesuffix("f32").removesuffix("f64")
            if any(char in value for char in ".eE") or value != token:
                literals.setdefault(line, []).append(token)
        previous = token
    return literals


def is_exact(literal: str) -> bool:
    """Test the decimal rational value, without rounding through a binary float."""
    value = literal.removesuffix("f32").removesuffix("f64").replace("_", "")
    denominator = Fraction(value).denominator
    return denominator & (denominator - 1) == 0


def mark_state(comment: str, active: set[str]) -> tuple[bool, bool]:
    """Update block marks and return whether this line is marked or malformed."""
    match = _MARK.fullmatch(comment)
    if not match:
        return bool(active), False
    kind, action, reason = match.groups()
    if action == "-end":
        active.discard(kind)
        return bool(active), False
    if reason is None or not reason.strip():
        return bool(active), True
    if action == "-begin":
        active.add(kind)
    return True, False


def check_text(text: str, path: str) -> list[str]:
    """Return diagnostics for inexact literals and empty marks in Rust text."""
    code, comments = rust_code(text)
    literals = decimal_literals(code)
    errors: list[str] = []
    active: set[str] = set()
    for line, content in enumerate(code.splitlines(), 1):
        if content.strip() == "#[cfg(test)]":
            break
        marked, malformed = mark_state(comments.get(line, ""), active)
        if malformed:
            errors.append(f"{path}:{line}: mark requires text after the colon")
        errors.extend(
            f"{path}:{line}: literal {literal} is not exact; use a fraction or mark"
            for literal in literals.get(line, ())
            if not marked and not is_exact(literal)
        )
    return errors


def self_test() -> None:
    """Exercise every required passing and failing Rust form in memory."""
    passing = (
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7; 0xFF; 0b1; 0o7; 1_000",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        '"0.1"; // 0.1\n/* 0.1 /* 0.2 */ 0.3 */ r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        "pair.\n0.1; 0xDEAD_u32; 7usize; 3_isize; 1..=2; 1u128",
        "'x'; '\\n'; b'x'; '\\u{31}'; b'\\x31'",
        'b"0.1"; c"0.2"; br##"0.3"##; cr#"0.4"#',
        'r##"0.1 \" 0.2"##; "escaped \\" 0.3"',
        "// cited: source\n0.5",
        "/* #[cfg(test)] */\n0.5",
        "#[cfg(test)]\n// cited:",
    )
    failing = (
        "0.3333333333333333",
        "0.1_f64",
        "0.1f32",
        "1e-7",
        "2.5e-3",
        "3.1_41",
        "1_000.1",
        "1.1e0",
        "0.1; // cited:",
        "0.1; // exact-ok:",
        "// cited-begin:",
        "// cited-begin: source\n0.2\n// cited-end\n0.1",
        "0.1; // note: cited: x",
        "// exact-ok-begin:",
        "// exact-ok-begin: table\n0.1\n// exact-ok-end\n0.2",
        "// cited: source\n0.1",
        "// 0.2\n0.1",
        '"0.2"; 0.1',
        'r#"0.2"#; 0.1',
        "/* 0.2 /* 0.3 */ 0.4 */ 0.1",
        "// cited:    ",
        "// exact-ok:    ",
        "// cited-begin:    ",
        "// exact-ok-begin:    ",
        "1..0.1; 1..=0.2",
        "fn f<'a>(x: &'a f64) { 0.1; }",
    )
    for text in passing:
        assert not check_text(text, "memory.rs"), text
    for text in failing:
        assert check_text(text, "memory.rs"), text
    assert check_text("fn f() {\n0.3333333333333333;\n}", "memory.rs") == [
        "memory.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    ]
    assert check_text('/* first\n/* nested */\n*/ "0.2";\n0.1', "memory.rs") == [
        "memory.rs:4: literal 0.1 is not exact; use a fraction or mark"
    ]
    print("check_exact_numbers self-test: ok")


def check_scope() -> int:
    """Check each file named by the scope, failing closed on unreadable paths."""
    errors: list[str] = []
    try:
        paths = Path("tools/exact_scope.txt").read_text(encoding="utf-8").splitlines()
        for entry in paths:
            if not entry.strip():
                continue
            path = Path(entry)
            if not path.is_file():
                errors.append(f"{entry}: not a file")
                continue
            errors.extend(check_text(path.read_text(encoding="utf-8"), entry))
    except (OSError, UnicodeError) as error:
        errors.append(f"check_exact_numbers: {error}")
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print("check_exact_numbers: ok")
    return 0


def main() -> int:
    """Run the in-memory self-test or the repository scope check."""
    if sys.argv[1:] == ["--self-test"]:
        self_test()
        return 0
    if sys.argv[1:]:
        print("usage: check_exact_numbers.py [--self-test]", file=sys.stderr)
        return 1
    return check_scope()


if __name__ == "__main__":
    sys.exit(main())
