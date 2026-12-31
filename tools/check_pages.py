"""Check shared function words and marked user pages with the standard library."""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LANGUAGES = "**Languages:** " + " | ".join(
    f"[{label}](https://github.com/ricemath/ricemath-dimensional/blob/main/{path})"
    for label, path in (
        ("Rust", "README.md"),
        ("Go", "go/README.md"),
        ("Python", "python/README.md"),
        ("JavaScript and TypeScript", "wasm/js/README.md"),
        ("C", "docs/c-api.md"),
        ("R", "r/README.md"),
        ("Perl", "docs/perl.md"),
        ("Java", "java/README.md"),
        ("Ada", "docs/ada.md"),
        ("Kotlin", "kotlin/README.md"),
        ("Fortran", "fortran/README.md"),
        ("MATLAB and Octave", "docs/matlab.md"),
        ("C# and .NET", "csharp/README.md"),
        ("Excel", "docs/excel.md"),
        ("PHP", "php/README.md"),
        ("Swift", "swift/README.md"),
        ("Visual Basic", "vb/README.md"),
        ("COBOL", "cobol/README.md"),
    )
)
FOOTER = (
    "---\n**[justanyone.com](https://justanyone.com)** is the home page of "
    "Kevin J. Rice, who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    "[MIT licence](https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-MIT) "
    "or the [Apache Licence 2.0]"
    "(https://github.com/ricemath/ricemath-dimensional/blob/main/LICENSE-APACHE), "
    "at your option.\n\n<!-- user-page -->"
)
BANNED = (
    "factory-progress",
    "dev-0",
    "PLAN.md",
    "mutants",
    "lint standard",
    "fixture",
    "route O",
    "route X",
    "not yet published",
    "names no overlap",
)
LANGUAGE_PAGES = {
    "fortran/README.md": {"matrixrank": "rank", "findnumber": "find"},
    "cobol/README.md": {},
}
FIELDS = ("In plain words", "Inputs", "Result", "It fails when", "Method")


def normalize(name: str) -> str:
    """Match snake, camel and Go constructor spelling."""
    return re.sub(r"[^a-z0-9]", "", name.lower()).removeprefix("new")


def sections(text: str) -> dict[str, list[str]]:
    """Collect level-three function headings, excluding fenced code."""
    text = re.sub(r"^```.*?^```[^\n]*", "", text, flags=re.MULTILINE | re.DOTALL)
    result: dict[str, list[str]] = {}
    for block in re.split(r"(?=^#{1,3} )", text, flags=re.MULTILINE):
        if block.startswith("### "):
            title, _, body = block.partition("\n")
            name = title[4:].strip(" `").split("(")[0]
            result.setdefault(normalize(name), []).append(body)
    return result


def words(body: str) -> str:
    """Read the first plain-words paragraph without changing its wording."""
    match = re.search(r"\*\*In plain words:\*\*[ \t]*\n?([^\n]+(?:\n(?!\n|\*\*)[^\n]+)*)", body)
    return match[1].strip() if match else ""


def public_names() -> tuple[set[str], set[str]]:
    """Read explicit public functions, methods and the crate-root re-exports."""
    root = (ROOT / "src/lib.rs").read_text(encoding="utf-8")
    exports = {
        normalize(n.strip())
        for b in re.findall(
            r"^pub use \w+::(.*?);",
            root,
            re.MULTILINE | re.DOTALL,
        )
        for n in b.strip("{}").split(",")
        if n.strip()[:1].islower()
    }
    # Generated forms follow the documentation and language ports of their plain function.
    generated = {
        normalize(name)
        for path in (ROOT / "src/generated").glob("*.rs")
        for name in re.findall(r"^pub fn (\w+)\(", path.read_text(encoding="utf-8"), re.MULTILINE)
    }
    exports -= generated
    names = set()
    for path in (ROOT / "src").glob("*.rs"):
        if path.stem not in {"float", "dimension", "rational", "matrix"} and not re.search(
            rf"^pub mod {path.stem};",
            root,
            re.MULTILINE,
        ):
            continue
        code = re.sub(r"//[^\n]*", "", path.read_text(encoding="utf-8").split("#[cfg(test)]")[0])
        owner = ""
        for line in code.splitlines():
            if match := re.match(r"impl(?:<[^>]+>)? (\w+)(?:<[^>]+>)? \{|pub trait (\w+)", line):
                owner = next(g for g in match.groups() if g)
            if line == "}":
                owner = ""
            match = re.match(r"\s*(?:pub (?:const )?|(?=fn \w+))fn (\w+)", line)
            if match and ("pub " in line or owner == "Float"):
                names.add(normalize(f"{owner}::{match[1]}" if owner else match[1]))
        for invocation in re.findall(r"uncertain_functions!\((\w+), (\w+), (\w+),", code):
            names.update(normalize(n) for n in invocation[1:])
    return names, exports


def base_names(text: str) -> set[str]:
    """Names of the functions of the shared page that are no method and no uncertain form."""
    return {
        normalize(n)
        for n in re.findall(r"^### (\S+)$", text, re.MULTILINE)
        if "::" not in n and not n.endswith(("_u", "_propagate"))
    }


def install_errors(path: str, text: str) -> list[str]:
    """Reject registry-availability claims in prose on user pages."""
    registries = r"NuGet|Maven Central|npm|CPAN|PyPI|crates\.io"
    errors = []
    for line in text.splitlines():
        if line.lstrip().startswith("|"):
            continue
        if re.search(
            rf"\bnot\s+(?:yet\s+)?(?:on|in)\s+(?:{registries})\b",
            line,
            re.IGNORECASE,
        ):
            errors.append(f"{path}: registry availability claim: {line.strip()}")
    return errors


def check_page(
    path: str,
    text: str,
    reference: dict[str, str],
    required: set[str],
    aliases: dict[str, str] | None = None,
) -> list[str]:
    """Return page-specific faults; unmarked pages are not migrated yet."""
    errors = install_errors(path, text)
    if "<!-- user-page -->" not in text.splitlines():
        return errors
    if LANGUAGES not in text.splitlines():
        errors.append("missing Languages line")
    if FOOTER not in text:
        errors.append("missing footer")
    shared = Path(path).name in {
        "functions.md",
        "under-construction.md",
        "numbers-with-an-uncertainty.md",
    }
    if not shared and "## Release notes" not in text.splitlines():
        errors.append("missing Release notes")
    main = text.split("\n## Technical notes\n", 1)
    if len(main) > 1 and re.search(r"^## ", main[1], re.MULTILINE):
        errors.append("Technical notes must be the last section")
    errors.extend(f"banned text: {term}" for term in BANNED if term.lower() in main[0].lower())
    documented = {(aliases or {}).get(k, k): v for k, v in sections(main[0]).items()}
    omitted = {
        normalize(n.strip(" `"))
        for row in re.findall(r"^Not in this language: (.+)$", main[0], re.MULTILINE)
        for n in row.split(",")
    }
    if "<!-- package: in preparation -->" in main[0].splitlines():
        return [f"{path}: {error}" for error in errors]
    if not shared or aliases is not None:
        errors.extend(
            f"missing function: {name}" for name in sorted(required - documented.keys() - omitted)
        )
    errors.extend(
        f"changed In plain words: {name}"
        for name in documented.keys() & reference.keys()
        if len(documented[name]) != 1 or words(documented[name][0]) != reference[name]
    )
    return [f"{path}: {error}" for error in errors]


def self_test() -> None:
    """Given changed pages, when checked, then name each fault and accept valid aliases."""
    reference = {"reynoldskinematic": "Compares flow effects.", "mach": "Sound comparison."}
    body = "### ReynoldsKinematic\n**In plain words:** Compares flow effects.\n\n"
    page = f"{LANGUAGES}\n## Release notes\n{body}Not in this language: mach\n{FOOTER}\n"
    assert not check_page("go/README.md", page, reference, set(reference))
    assert not check_page(
        "go/README.md",
        page.replace("ReynoldsKinematic", "NewReynoldsKinematic"),
        reference,
        set(reference),
    )
    for old, new, fault in (
        (body, "", "missing function"),
        ("Compares flow effects.", "Changed.", "changed In plain words"),
        ("**In plain words:** Compares flow effects.", "", "changed In plain words"),
        (FOOTER, "<!-- user-page -->", "missing footer"),
        (LANGUAGES, "", "missing Languages"),
        ("## Release notes", "", "missing Release notes"),
        ("Not in this language: mach", "", "missing function: mach"),
    ):
        errors = check_page("test.md", page.replace(old, new), reference, set(reference))
        assert any(e.startswith("test.md:") and fault in e for e in errors), (fault, errors)
    for term in BANNED:
        assert check_page("test.md", page + term, reference, set(reference))
        assert not check_page(
            "test.md", page + "\n## Technical notes\n" + term, reference, set(reference)
        )
    assert check_page(
        "test.md", page + "\n## Technical notes\nfixture\n## Later\n", reference, set(reference)
    )
    stale = "The package is not on NuGet yet."
    assert any(
        error.startswith("csharp/README.md:") and "registry availability claim" in error
        for error in check_page("csharp/README.md", stale, {}, set())
    )
    assert not install_errors("python/README.md", "| source package | not on PyPI yet |")
    waiting = page.replace(body, "<!-- package: in preparation -->\n")
    assert not check_page("kotlin/README.md", waiting, reference, set(reference))
    unmarked = waiting.replace("<!-- package", "<!-- x")
    assert check_page("kotlin/README.md", unmarked, reference, set(reference))
    assert not check_page("test.md", "unmarked", reference, set(reference))
    alias_page = page.replace("ReynoldsKinematic", "Kinematic_Re")
    assert not check_page(
        "f.md", alias_page, reference, set(reference), {"kinematicre": "reynoldskinematic"}
    )
    assert check_page("f.md", alias_page, reference, set(reference))
    assert base_names("### mach\n### Dimension::new\n### mach_u\n### mach_propagate\n") == {"mach"}
    assert normalize("NewRafterLength") == normalize("rafter_length")
    assert "nullspacebasis" in public_names()[1]
    assert not words("**In plain words:**\n\n**Inputs:** none")
    print("check_pages self-test: all cases passed")


def main() -> int:
    """Check the canonical API and all marked pages, or exercise rejection cases."""
    if "--self-test" in sys.argv[1:]:
        self_test()
        return 0
    canonical = ROOT / "docs/pages/functions.md"
    text = canonical.read_text(encoding="utf-8") if canonical.exists() else ""
    found = sections(text)
    names, required = public_names()
    errors = [
        f"docs/pages/functions.md: missing function: {name}"
        for name in sorted(names - found.keys())
    ]
    for name, bodies in found.items():
        errors.extend(
            f"docs/pages/functions.md: {name}: missing or duplicate {field}"
            for field in FIELDS
            if len(bodies) != 1 or not re.search(rf"\*\*{field}:\*\*\s*\S", bodies[0])
        )
        if not words(bodies[0]):
            errors.append(f"docs/pages/functions.md: {name}: missing In plain words paragraph")
    reference = {name: words(bodies[0]) for name, bodies in found.items()}
    paths = [
        ROOT / p
        for p in (
            "README.md",
            "python/README.md",
            "wasm/js/README.md",
            "go/README.md",
            "r/README.md",
            "java/README.md",
            "csharp/README.md",
            "kotlin/README.md",
            "php/README.md",
            "swift/README.md",
            "vb/README.md",
        )
    ]
    paths.extend(p for d in ("docs", "docs/pages", "docs/guide") for p in (ROOT / d).glob("*.md"))
    for path in paths:
        if path.exists():
            errors.extend(
                check_page(
                    str(path.relative_to(ROOT)),
                    path.read_text(encoding="utf-8"),
                    reference,
                    required,
                )
            )
    for name, aliases in LANGUAGE_PAGES.items():
        errors.extend(
            check_page(
                name,
                (ROOT / name).read_text(encoding="utf-8"),
                reference,
                base_names(text),
                aliases,
            )
        )
    for error in errors:
        print(error, file=sys.stderr)
    return int(bool(errors))


if __name__ == "__main__":
    sys.exit(main())
