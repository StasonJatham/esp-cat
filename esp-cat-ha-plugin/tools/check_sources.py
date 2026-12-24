from __future__ import annotations

import ast
import io
import re
import sys
import tokenize
import tomllib
from pathlib import Path

RUST = re.compile(
    r"""r(#*)".*?"\1|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])'|(?P<comment>//|/\*|#!?\s*\[\s*doc\s*=)""",
    re.DOTALL,
)
QUOTED = r"""'(?:[^']*)'|"(?:\\.|[^"\\])*"|\\."""
SHELL = re.compile(QUOTED + r"|(?<![^\s;|&()])(?P<comment>#)", re.DOTALL)
CONFIG = re.compile(QUOTED + r"|(?P<comment>#)", re.DOTALL)
MAKE = re.compile(r"\\.|(?P<comment>#)")


def python_comment(text: str) -> int | None:
    for token in tokenize.generate_tokens(io.StringIO(text).readline):
        if token.type == tokenize.COMMENT:
            return token.start[0]
    for node in ast.walk(ast.parse(text)):
        if (
            isinstance(node, ast.Expr)
            and isinstance(node.value, ast.Constant)
            and isinstance(node.value.value, str)
        ):
            return node.lineno
    return None


def comment_line(path: Path, text: str) -> int | None:
    shell = path.suffix in {".sh", ".bash", ".zsh"} or path.parent.name == ".githooks"
    if (shell or path.suffix == ".py") and text.startswith("#!/"):
        text = "\n" + text.partition("\n")[2]
    if path.suffix in {".py", ".pyi"}:
        return python_comment(text)
    if path.name == "Makefile" or path.suffix == ".mk":
        for number, line in enumerate(text.splitlines(), 1):
            pattern = SHELL if line.startswith("\t") else MAKE
            if any(m["comment"] for m in pattern.finditer(line)):
                return number
        return None
    if path.suffix in {".rs", ".x", ".js", ".mjs"}:
        pattern = RUST
    elif shell:
        pattern = SHELL
    else:
        pattern = CONFIG
    for match in pattern.finditer(text):
        if match["comment"]:
            return text.count("\n", 0, match.start("comment")) + 1
    return None


def check_policy(path: Path, text: str) -> str | None:
    if path.name == "Cargo.toml":
        manifest = tomllib.loads(text)
        if "package" in manifest and manifest.get("lints") != {"workspace": True}:
            return "Cargo package must inherit workspace lints"
    if path.suffix == ".rs":
        source = RUST.sub(" ", text)
        if re.search(r"#!?\s*\[\s*(?:cfg_attr\s*\([^]]*?,\s*)?(?:allow|expect)\s*\(", source):
            return "local lint suppression prohibited"
    if path.suffix in {".py", ".pyi"}:
        for node in ast.walk(ast.parse(text)):
            if isinstance(node, ast.Call):
                func = node.func
                name = (
                    func.attr
                    if isinstance(func, ast.Attribute)
                    else (func.id if isinstance(func, ast.Name) else "")
                )
                if name in {"filterwarnings", "simplefilter", "resetwarnings"}:
                    return f"line {node.lineno} local warning filters prohibited"
    return None


def main() -> int:
    failed = False
    for raw in sys.stdin.buffer.read().split(b"\0"):
        if not raw:
            continue
        path = Path(raw.decode())
        if path.is_symlink():
            sys.stderr.write(f"{path}: symlinked sources prohibited\n")
            failed = True
            continue
        if not path.is_file():
            continue
        text = path.read_text(encoding="utf-8-sig")
        if len(text.splitlines()) > 800:
            sys.stderr.write(f"{path}: exceeds 800 lines\n")
            failed = True
        if violation := check_policy(path, text):
            sys.stderr.write(f"{path}: {violation}\n")
            failed = True
        if line := comment_line(path, text):
            sys.stderr.write(f"{path}:{line}: comments prohibited by docs/quality.md\n")
            failed = True
    return int(failed)


if __name__ == "__main__":
    sys.exit(main())
