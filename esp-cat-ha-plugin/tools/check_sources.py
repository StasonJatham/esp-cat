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
    if path.name.lstrip(".") in {"ruff.toml", "pytest.ini", "mypy.ini", "tox.ini", "setup.cfg"}:
        return "use the central pyproject.toml for Python checks"
    if path.name == "pyproject.toml":
        tools = tomllib.loads(text)["tool"]
        checks = tools["pytest"]["ini_options"]
        if (
            checks.get("filterwarnings") != ["error"]
            or checks.get("strict") is not True
            or checks.get("addopts")
            or checks.get("testpaths") != ["tests"]
        ):
            return "pytest must enforce strict warning errors"
        types = tools["mypy"]
        if (
            types.get("strict") is not True
            or types.get("files") != ["."]
            or types.get("overrides", [])
            != [
                {
                    "module": ["pytest_homeassistant_custom_component.*"],
                    "follow_untyped_imports": True,
                }
            ]
            or types.get("ignore_missing_imports")
            or types.get("follow_imports", "normal") != "normal"
            or any(
                types.get(key) is False
                for key in (
                    "disallow_untyped_defs",
                    "disallow_incomplete_defs",
                    "disallow_untyped_calls",
                    "disallow_any_generics",
                    "disallow_untyped_decorators",
                    "check_untyped_defs",
                    "strict_optional",
                    "strict_equality",
                    "warn_return_any",
                    "warn_unused_ignores",
                )
            )
            or not all(
                types.get(key) is True
                for key in (
                    "disallow_any_unimported",
                    "disallow_any_decorated",
                    "warn_unreachable",
                    "strict_bytes",
                    "extra_checks",
                    "strict_equality_for_none",
                )
            )
            or types.get("ignore_errors")
            or types.get("disable_error_code")
            or types.get("exclude")
        ):
            return "mypy must check the full project in strict mode"
        ruff = tools["ruff"]
        lint = ruff["lint"]
        if (
            not {
                "A",
                "E",
                "W",
                "F",
                "ANN",
                "S",
                "N",
                "B",
                "ASYNC",
                "UP",
                "I",
                "RUF",
                "T10",
            }.issubset(lint["select"])
            or any(
                lint.get(key)
                for key in ("ignore", "extend-ignore", "extend-per-file-ignores", "exclude")
            )
            or ruff.get("extend")
            or ruff.get("preview")
            or ruff.get("line-length") != 100
            or lint.get("per-file-ignores") != {"tests/*.py": ["S101"]}
            or ruff.get("exclude")
            or ruff.get("extend-exclude")
        ):
            return "Ruff must enforce project lint rules"
    if path.name == "Cargo.toml":
        manifest = tomllib.loads(text)
        if "workspace" in manifest:
            rust = manifest["workspace"]["lints"]["rust"]
            if rust.get("warnings") != "deny" or rust.get("unsafe_code") != "forbid":
                return "workspace must deny warnings and forbid unsafe code"
            clippy = manifest["workspace"]["lints"].get("clippy", {})
            if clippy.get("all") != {"level": "deny", "priority": -1} or any(
                clippy.get(key) != "deny"
                for key in (
                    "let_underscore_must_use",
                    "allow_attributes",
                    "await_holding_lock",
                    "await_holding_refcell_ref",
                    "todo",
                    "unimplemented",
                    "dbg_macro",
                    "unwrap_in_result",
                    "wildcard_dependencies",
                    "implicit_clone",
                )
            ):
                return "workspace must enforce Clippy"
        if "package" in manifest and manifest.get("lints") != {"workspace": True}:
            return "Cargo package must inherit workspace lints"
    if path.suffix == ".rs":
        source = RUST.sub(" ", text)
        if re.search(r"#!?\s*\[\s*(?:cfg_attr\s*\([^]]*?,\s*)?(?:allow|expect|warn)\s*\(", source):
            return "local lint suppression prohibited"
        if re.search(r"#!?\s*\[\s*(?:cfg_attr\s*\([^]]*?,\s*)?ignore\b", source):
            return "disabled tests prohibited"
    if path.suffix in {".py", ".pyi"}:
        tree = ast.parse(text)
        for node in ast.walk(tree):
            if isinstance(node, ast.ImportFrom):
                names = {alias.name for alias in node.names}
            elif isinstance(node, ast.Attribute):
                names = {node.attr}
            elif isinstance(node, ast.Call) and isinstance(node.func, ast.Name):
                names = {node.func.id}
            else:
                continue
            if names & {"filterwarnings", "simplefilter", "resetwarnings", "catch_warnings"}:
                return f"line {node.lineno} local warning filters prohibited"
            if names & {
                "skip",
                "skipif",
                "skipIf",
                "skipUnless",
                "xfail",
                "expectedFailure",
                "skipTest",
                "importorskip",
            }:
                return f"line {node.lineno} disabled tests prohibited"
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
