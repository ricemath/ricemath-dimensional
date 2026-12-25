"""Bibliography register (standard library only).

python3 -I tools/bibliography.py --check   fail when the register and the code disagree
python3 -I tools/bibliography.py --write   write works.bib, the bibliography page, the
                                           `# References` part of each rustdoc, the Sources
                                           lines of docs/pages/functions.md and one README line
python3 -I tools/bibliography.py --list    print the public functions found in src/
Add `--root DIR` to work on another tree (the tests use a small sample tree).
The form of the files is in docs/bibliography/README.md.
"""

import pathlib
import re
import sys
import tomllib

BASE = "https://github.com/ricemath/ricemath-dimensional/blob/main/"
READS = {"direct": 2, "via": 1, "none": 0}
READ_WORDS = {
    "direct": "read directly by the authors",
    "via": "read through another work",
    "none": "not read by the authors",
}
BIB_TYPE = {"paper": "article", "book": "book", "report": "techreport"}
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
ROOT = pathlib.Path(__file__).resolve().parent.parent


def slug(heading: str) -> str:
    """Write the anchor of a heading, as a Markdown site writes it."""
    text = re.sub(r"[^a-z0-9_ -]", "", heading.strip().lower().replace("`", ""))
    return text.replace(" ", "-")


class Register:
    """The register files and the public functions of a tree."""

    def __init__(self, root: pathlib.Path) -> None:
        """Read the register files and scan the code."""
        self.root = root
        self.errors: list[str] = []
        bib = root / "docs/bibliography"
        self.works = self.load(bib / "works.toml")
        self.funcs = self.load(bib / "functions.toml")
        self.gaps = self.pairs(root / "docs/missing-citations.txt")
        self.first = set(self.lines(bib / "first-gaps.txt"))
        self.code = self.scan()

    def load(self, path: pathlib.Path) -> dict:
        """Read a TOML file of the register."""
        if not path.is_file():
            self.errors.append(f"{path.relative_to(self.root)}: file is missing")
            return {}
        return tomllib.loads(path.read_text(encoding="utf-8"))

    def lines(self, path: pathlib.Path) -> list[str]:
        """Read the non-empty lines of a text file."""
        if not path.is_file():
            self.errors.append(f"{path.relative_to(self.root)}: file is missing")
            return []
        return [x.strip() for x in path.read_text(encoding="utf-8").splitlines() if x.strip()]

    def pairs(self, path: pathlib.Path) -> dict[str, str]:
        """Read `name<TAB>reason` lines."""
        out = {}
        for line in self.lines(path):
            name, _, reason = line.partition("\t")
            out[name] = reason.strip()
            if not reason.strip():
                self.errors.append(f"{name}: a gap line needs a reason: write `name<TAB>reason`")
        return out

    def scan(self) -> dict[str, tuple[str, int]]:
        """Public functions of the public modules: name -> (file, line number)."""
        found = {}
        lib = (self.root / "src/lib.rs").read_text(encoding="utf-8")
        for mod in re.findall(r"^pub mod (\w+);", lib, re.MULTILINE):
            path = self.root / f"src/{mod}.rs"
            owner = None
            text = path.read_text(encoding="utf-8").split("#[cfg(test)]")[0]
            for number, line in enumerate(text.splitlines(), 1):
                head = re.match(r"impl(?:<[^>]*>)?\s+(\w+)", line)
                if line.startswith("impl"):
                    owner = None if " for " in line or not head else head.group(1)
                elif line == "}":
                    owner = None
                fn = re.match(r"\s*pub (?:const )?fn (\w+)", line)
                if fn:
                    name = f"{owner}::{fn.group(1)}" if owner else fn.group(1)
                    found[name] = (f"src/{mod}.rs", number)
        return found

    def entry(self, name: str) -> dict | None:
        """Return the entry of a function, or of its `Type::*` line."""
        if name in self.funcs:
            return self.funcs[name]
        return self.funcs.get(name.split("::", 1)[0] + "::*") if "::" in name else None

    def has_heading(self, method: str) -> bool:
        """Tell whether a method link names an existing heading."""
        path, _, anchor = method.partition("#")
        file = self.root / path
        if not file.is_file():
            return False
        return any(
            slug(h) == anchor
            for h in re.findall(r"^#{1,6}\s+(.*)$", file.read_text(encoding="utf-8"), re.MULTILINE)
        )

    def good_ref(self, ref: dict) -> bool:
        """Tell whether a ref closes a function."""
        return (
            ref.get("role") != "see-also"
            and ref.get("read") in ("direct", "via")
            and ref.get("locator", "missing") not in ("", "missing")
        )

    def complete(self, name: str, seen: tuple[str, ...] = ()) -> bool:
        """Tell whether a function is complete."""
        e = self.entry(name) or {}
        if not e or name in seen:
            return False
        kind = e.get("kind")
        if kind == "same-as":
            return self.complete(e.get("of", ""), (*seen, name))
        if kind in ("definition", "derived"):
            return self.has_heading(e.get("method", ""))
        return any(self.good_ref(r) for r in e.get("refs", []))

    def check_entries(self) -> None:
        """Check the register against the code."""
        for key, work in self.works.items():
            for field in ("kind", "authors", "title", "year", "checked"):
                if field not in work:
                    self.errors.append(f"works.toml [{key}]: missing `{field}`; write it")
        for name, e in self.funcs.items():
            self.check_function(name, e)
        self.check_lists()

    def check_function(self, name: str, e: dict) -> None:
        """Check one entry of functions.toml."""
        err = self.errors.append
        where = f"functions.toml [{name}]"
        covered = name.endswith("::*") and any(c.startswith(name[:-1]) for c in self.code)
        if name not in self.code and not covered:
            err(f"{name}: not a public function in src/; remove the entry or write the right name")
        if e.get("kind") not in KINDS:
            err(f"{where}: `kind` must be one of {sorted(KINDS)}")
        if e.get("kind") == "same-as":
            if e.get("of") not in self.funcs and e.get("of") not in self.code:
                err(f"{where}: `of` names no function")
            return
        method = e.get("method", "")
        if not self.has_heading(method):
            err(f"{where}: the heading of `method` is missing; write a section {method!r}")
        for ref in e.get("refs", []):
            self.check_ref(where, ref)

    def check_ref(self, where: str, ref: dict) -> None:
        """Check one ref of an entry."""
        err = self.errors.append
        if ref.get("work") not in self.works:
            err(f"{where}: ref names no work: {ref.get('work')!r}; add it to works.toml")
        if ref.get("role") not in ROLES or ref.get("read") not in READS:
            err(f"{where}: ref needs a `role` ({sorted(ROLES)}) and a `read` (direct, via, none)")
        if ref.get("read") == "via" and ref.get("via") not in self.works:
            err(f"{where}: read = via needs `via` = the key of the work that was read")
        no_locator = ref.get("locator", "missing") in ("", "missing")
        if ref.get("read") in ("direct", "via") and no_locator:
            err(f"{where}: a direct or via ref needs a locator; write the page or equation read")

    def check_lists(self) -> None:
        """Check the code against the entries and the two gap lists."""
        err = self.errors.append
        for name in self.code:
            has_entry = self.entry(name) is not None
            if not has_entry and name not in self.gaps:
                err(
                    f"{name}: no entry; add it to docs/bibliography/functions.toml "
                    f"or write `{name}<TAB>reason` in docs/missing-citations.txt"
                )
            if name in self.gaps and self.complete(name):
                err(f"{name}: complete, but in docs/missing-citations.txt; remove the line")
            if has_entry and name not in self.gaps and not self.complete(name):
                err(
                    f"{name}: not complete and not in docs/missing-citations.txt; "
                    f"write `{name}<TAB>reason`"
                )
        for name in self.gaps:
            if name not in self.code:
                err(f"{name}: in docs/missing-citations.txt but not a public function in src/")
            if name not in self.first:
                err(
                    f"{name}: not in docs/bibliography/first-gaps.txt; "
                    "that list only gets shorter, add the function there only at the start"
                )
        for name in self.first:
            if name not in self.code:
                err(f"{name}: in first-gaps.txt but not a public function in src/")

    def check_specs(self) -> None:
        """Check that a spec citation with `work:` names a work and is not read more."""
        best: dict[str, int] = {}
        for e in self.funcs.values():
            for ref in e.get("refs", []):
                best[ref.get("work", "")] = max(
                    best.get(ref.get("work", ""), 0), READS.get(ref.get("read"), 0)
                )
        for path in sorted((self.root / "spec").glob("*.yaml")):
            blocks = re.findall(
                r"^  - source:.*?(?=^  - |^\S)",
                path.read_text(encoding="utf-8"),
                re.MULTILINE | re.DOTALL,
            )
            for block in blocks:
                work = re.search(r"^\s+work:\s*(\S+)", block, re.MULTILINE)
                read = re.search(r"^\s+read:\s*(\S+)", block, re.MULTILINE)
                if work and work.group(1) not in self.works:
                    self.errors.append(
                        f"{path.name}: citation work {work.group(1)!r} is not in works.toml"
                    )
                elif work and read and READS.get(read.group(1), 0) > best.get(work.group(1), 0):
                    self.errors.append(
                        f"{path.name}: read: {read.group(1)} says more than the register "
                        f"for {work.group(1)}"
                    )

    # ---- generated text ----

    def label(self, key: str) -> str:
        """Write the short name of a work."""
        w = self.works[key]
        return f"{w['title']} ({'; '.join(w['authors'])}, {w['year']})"

    def status(self, name: str) -> str:
        """Write the status of a function."""
        if self.complete(name):
            return "complete"
        return f"open gap: {self.gaps.get(name, 'no reason written')}"

    def sources_text(self, name: str) -> str:
        """Write the sources of a function in plain words."""
        e = self.entry(name) or {}
        parts = []
        if e.get("kind") == "same-as":
            parts.append(f"same method as `{e.get('of')}`")
        for ref in e.get("refs", []):
            read = READ_WORDS[ref["read"]]
            loc = "" if ref.get("locator", "missing") == "missing" else f", {ref['locator']}"
            parts.append(f"`{self.label(ref['work'])}`{loc}: {read}")
        return "; ".join(parts) if parts else "no outside source (a definition of this library)"

    def bib(self) -> str:
        """Make the text of works.bib."""
        out = ["% Written by tools/bibliography.py --write from docs/bibliography/works.toml.\n"]
        for key, w in self.works.items():
            fields = [
                ("author", " and ".join(w["authors"])),
                ("title", w["title"]),
                ("year", str(w["year"])),
            ]
            for src, dst in (
                ("container", "journal" if w["kind"] == "paper" else "howpublished"),
                ("volume", "volume"),
                ("issue", "number"),
                ("pages", "pages"),
                ("publisher", "publisher"),
                ("edition", "edition"),
                ("doi", "doi"),
                ("url", "url"),
            ):
                if src in w:
                    fields.append((dst, str(w[src])))
            fields.append(("note", f"checked: {w['checked']}"))
            body = ",\n".join(f"  {k} = {{{v}}}" for k, v in fields)
            out.append(f"@{BIB_TYPE.get(w['kind'], 'misc')}{{{key},\n{body}\n}}\n")
        return "\n".join(out)

    def page(self) -> str:
        """Make the text of the bibliography page."""
        users: dict[str, list[tuple[str, str]]] = {}
        for name in self.code:
            for ref in (self.entry(name) or {}).get("refs", []):
                users.setdefault(ref["work"], []).append((name, ref["read"]))
        out = [
            "# Bibliography",
            "",
            "Each work below is listed with the functions that use it and its read state.",
            "A work that nobody read stays visible: its functions stay in the gap list",
            "unless the method section derives them.",
            "",
        ]
        for key, w in self.works.items():
            out += [
                f"## {key}",
                "",
                f"{self.label(key)}. Kind: {w['kind']}. Checked: {w['checked']}.",
                "",
            ]
            rows = users.get(key, [])
            reads = {READ_WORDS[r] for _, r in rows} or {"no function uses it"}
            out.append(f"Read state: {'; '.join(sorted(reads))}.")
            out.append("")
            out += [f"- `{n}`: {READ_WORDS[r]}" for n, r in rows] or ["- (no function)"]
            out.append("")
        done = sum(1 for n in self.code if self.complete(n))
        out.append(f"Complete functions: {done} of {len(self.code)}. Open gaps: {len(self.gaps)}.")
        return "\n".join(out) + "\n"

    def references(self, name: str) -> list[str]:
        """Make the lines of the `# References` part of a rustdoc."""
        e = self.entry(name) or {}
        target = e if e.get("kind") != "same-as" else (self.entry(e.get("of", "")) or {})
        link = target.get("method", "")
        lines = ["# References"]
        if link:
            path, _, anchor = link.partition("#")
            lines.append(f"Method: [{link}]({BASE}{path}#{anchor}).")
        lines.append(f"Sources: {self.sources_text(name)}. Status: {self.status(name)}.")
        return lines

    def rustdoc(self, rel: str, text: str) -> str:
        """Rewrite the `# References` part of each documented function of a file."""
        lines = text.split("\n")
        out: list[str] = []
        for i, line in enumerate(lines):
            fn = re.match(r"\s*pub (?:const )?fn (\w+)", line)
            if fn:
                # find the doc block that ends just above (skip attribute lines)
                j = len(out)
                while j > 0 and out[j - 1].lstrip().startswith("#["):
                    j -= 1
                k = j
                while k > 0 and out[k - 1].lstrip().startswith("///"):
                    k -= 1
                name = self.name_at(rel, i + 1)
                if k < j and name and self.entry(name) is not None:
                    out[k:j] = self.with_references(out[k:j], name)
                elif k < j:
                    out[k:j] = self.with_references(out[k:j], None)
            out.append(line)
        return "\n".join(out)

    def name_at(self, rel: str, number: int) -> str | None:
        """Find the function that starts at a line of a file."""
        for name, (file, line) in self.code.items():
            if file == rel and line == number:
                return name
        return None

    def with_references(self, doc: list[str], name: str | None) -> list[str]:
        """Replace the `# References` part of one doc block."""
        pad = doc[0][: doc[0].index("///")]
        kept, skipping = [], False
        for line in doc:
            body = line.strip()[3:].strip()
            if body == "# References":
                skipping = True
                continue
            if skipping and body.startswith("# "):
                skipping = False
            if not skipping:
                kept.append(line)
        while skipping and kept and kept[-1].strip() == "///":
            kept.pop()
        if name is None:
            return kept
        block = [f"{pad}/// {x}" for x in self.references(name)] + [f"{pad}///"]
        at = next((n for n, x in enumerate(kept) if x.strip()[3:].strip() == "# How it fits"), None)
        if at is None:
            return [*kept, f"{pad}///", *block[:-1]]
        return kept[:at] + block + kept[at:]

    def functions_page(self, text: str) -> str:
        """Add the Sources line to each function of the functions page."""
        out, name, placed = [], None, False
        for line in text.split("\n"):
            head = re.match(r"^### (\w+)$", line)
            if line.startswith("#"):
                name, placed = (head.group(1) if head else None), False
            if line.startswith("**Sources:**"):
                if out and out[-1] == "":
                    out.pop()
                continue
            out.append(line)
            if (
                name
                and not placed
                and line.startswith("**Method:**")
                and self.entry(name) is not None
            ):
                out += ["", f"**Sources:** {self.sources_text(name)}. Status: {self.status(name)}."]
                placed = True
        return "\n".join(out)

    def readme(self, text: str) -> str:
        """Write the README line with the counts."""
        done = sum(1 for n in self.code if self.complete(n))
        line = (
            f"Bibliography register: {done} of {len(self.code)} public functions have a complete "
            f"source and method entry; {len(self.gaps)} are open gaps. "
            f"See [the bibliography]({BASE}docs/pages/bibliography.md)."
        )
        lines: list[str] = []
        for x in text.split("\n"):
            if x.startswith("Bibliography register:"):
                if lines and lines[-1] == "":
                    lines.pop()
                continue
            lines.append(x)
        at = next((n for n, x in enumerate(lines) if x == "## Sources"), None)
        if at is None:
            return text
        end = at + 1
        while end < len(lines) and not lines[end].startswith("## "):
            end += 1
        while lines[end - 1] == "":
            end -= 1
        return "\n".join([*lines[:end], "", line, *lines[end:]])

    def outputs(self) -> dict[str, str]:
        """Make the text of every generated file."""
        out = {"docs/bibliography/works.bib": self.bib(), "docs/pages/bibliography.md": self.page()}
        for rel in sorted({f for f, _ in self.code.values()}):
            out[rel] = self.rustdoc(rel, (self.root / rel).read_text(encoding="utf-8"))
        for rel, fn in (
            ("docs/pages/functions.md", self.functions_page),
            ("README.md", self.readme),
        ):
            if (self.root / rel).is_file():
                out[rel] = fn((self.root / rel).read_text(encoding="utf-8"))
        return out


def write_all(reg: Register) -> None:
    """Write each generated file that differs."""
    for rel, text in reg.outputs().items():
        path = reg.root / rel
        if not path.is_file() or path.read_text(encoding="utf-8") != text:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")


def check_all(reg: Register) -> int:
    """Print each fault; return 1 when there is one."""
    reg.check_entries()
    reg.check_specs()
    if not reg.errors:
        for rel, text in reg.outputs().items():
            path = reg.root / rel
            if not path.is_file() or path.read_text(encoding="utf-8") != text:
                reg.errors.append(
                    f"{rel}: differs from what --write gives; "
                    "run python3 -I tools/bibliography.py --write"
                )
    for message in reg.errors:
        print(f"bibliography: {message}")
    return 1 if reg.errors else 0


def main(argv: list[str]) -> int:
    """Run the mode named in the arguments."""
    root = pathlib.Path(argv[argv.index("--root") + 1]) if "--root" in argv else ROOT
    reg = Register(root)
    if "--list" in argv:
        print("\n".join(reg.code))
        return 0
    if "--write" in argv:
        write_all(reg)
        return 0
    if "--check" in argv:
        return check_all(reg)
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
