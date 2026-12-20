"""Local contract checks. No third-party Python packages."""
import json
import re
import subprocess
import tomllib
from pathlib import Path

RULE = r"(?:ARC|RS|QLT|GIT|CNF)-[0-9]{3}"


def read(path):
    return Path(path).read_text(encoding="utf8")


def require(condition, rule, detail):
    if not condition:
        raise ValueError(f"{rule}: {detail}")


def source(code, path):
    if Path(path).parts[:3] != ("crates", "flow_win32", "src"):
        require(not re.search(r"\bGet(?:LocalTime|SystemTime\w*|TickCount\w*)\b", code), "CNF-009", path)
    if Path(path).parts[:3] == ("crates", "flow_app", "src"):
        permitted = {"use std::path::PathBuf;", "use std::thread::{Builder, JoinHandle};"}
        if Path(path).name == "lib.rs":
            permitted.add("extern crate std;")
        code = "\n".join(line for line in code.splitlines() if line not in permitted)
    if Path(path).parts[:3] == ("crates", "flow_storage", "src"):
        permitted = {"use std::fs::File;", "use std::io::Read;", "use std::path::Path;",
                     "use std::vec::Vec;"}
        if Path(path).as_posix() == "crates/flow_storage/src/document_file.rs":
            permitted.update({"use std::fs::{hard_link, remove_file, rename, symlink_metadata};",
                              "use std::io::{ErrorKind, Write};", "use std::path::PathBuf;",
                              "use std::os::windows::fs::OpenOptionsExt;"})
        if Path(path).as_posix() == "crates/flow_storage/src/document_file/tests.rs":
            permitted.update({"use std::fs::{create_dir, remove_dir, remove_file};",
                              "use std::io::Write;"})
        if Path(path).name == "tests.rs":
            permitted.add("use std::io::{ErrorKind, Result};")
        if Path(path).name == "lib.rs":
            permitted.add("extern crate std;")
        code = "\n".join(line for line in code.splitlines() if line not in permitted)
    if Path(path).parts[:3] == ("crates", "flow_view", "src"):
        permitted = {"lib.rs":"extern crate std;",
                     "commands.rs":"use std::sync::mpsc::SyncSender;",
                     "desktop.rs":"use std::sync::mpsc::{Receiver, sync_channel};"}
        code = "\n".join(line for line in code.splitlines() if line != permitted.get(Path(path).name))
    names = re.findall(r"\b(?:enum|struct|trait|union)\s+(\w+)", code)
    require(not any(re.search(r"(Manager|Helper|Utils?|Common)$", n) for n in names), "CNF-001", path)
    require(len(names) <= 1, "CNF-002", path)
    require(not re.search(r"#\s*!?\s*\[\s*(allow|expect|cfg_attr|rustfmt::skip)\b", code), "CNF-005", path)
    require(not re.search(r"\b(std\s*(::|;)|(?:option_env|env|include(?:_bytes|_str)?)\s*!|extern\s+crate\s+std)", code), "CNF-009", path)
    require(not re.search(r"\bderive\s*\([^)]*\bDefault\b", code), "RS-016", path)


def documents(body, table):
    ids = re.findall(r"^### ("+RULE+r") —|^\| ("+chr(96)+RULE+chr(96)+r") \|", body, re.M)
    keys = [(a or b).strip(chr(96)) for a,b in ids]
    rows = re.findall(r"^\| ("+RULE+r") \| (?:active|planned|不能|不採用) \|", table, re.M)
    require(len(keys) == len(set(keys)) and len(rows) == len(set(rows)) and
            set(keys) == set(rows) == set(re.findall(RULE, body+table)),
            "CNF-006", (set(keys)^set(rows), set(re.findall(RULE,body+table))-set(keys)))


def graph(actual, approved):
    require(actual == approved, "CNF-010", actual)


def external(pkg, requirement):
    require(pkg["source"] == "registry+https://github.com/rust-lang/crates.io-index"
            and requirement == "=" + pkg["version"], "CNF-010", pkg["name"])


def ui_dependency(dep, storage):
    require(dep == {"version":"=0.0.29", "features":["dwm", "gui", "shell"]}, "CNF-010", "winsafe")
    require(storage == {"version":"=0.0.29", "features":["advapi"]}, "CNF-010", "winsafe storage")


def targets(name, kinds):
    expected = [["bin"], ["lib"]] if name == "flow_app" else [["lib"]]
    require(sorted(kinds) == expected, "CNF-010", name)


def package_key(pkg):
    name = pkg["name"]
    if name in ("windows","windows-core","windows-implement","windows-interface"):
        return name + "@" + pkg["version"]
    return name


def resolved(metadata):
    keys = {p["id"]:package_key(p) for p in metadata["packages"]}
    return {keys[n["id"]]:sorted(keys[d] for d in n["dependencies"])
            for n in metadata["resolve"]["nodes"]}


def check():
    from proofs import prove
    approved = json.loads(read("eng/architecture.json"))
    prove(source, documents, graph, external, ui_dependency, targets, approved)
    docs = "\n".join(read(p) for p in sorted(Path("docs").glob("*.md")) if p.stem != "QUALITY_GATES")
    body, table = read("docs/QUALITY_GATES.md").split("## 3. 強制マトリクス")
    documents(docs+"\n"+body, table)
    metadata = json.loads(subprocess.check_output(["cargo","metadata","--format-version","1","--frozen"]))
    registry = json.loads(read("eng/registry.json"))
    graph({package_key(p):p["version"] for p in metadata["packages"] if p["source"]}, registry)
    graph(resolved(metadata),json.loads(read("eng/resolved.json")))
    actual = {}
    for pkg in metadata["packages"]:
        name = package_key(pkg)
        require(name not in actual, "CNF-010", name)
        actual[name] = sorted(dep["name"] for dep in pkg["dependencies"])
        if name == "winsafe":
            dep = tomllib.loads(read("crates/flow_view/Cargo.toml"))["dependencies"]["winsafe"]
            ui_dependency(dep, tomllib.loads(read("crates/flow_storage/Cargo.toml"))["dependencies"]["winsafe"])
            clock = tomllib.loads(read("crates/flow_win32/Cargo.toml"))["dependencies"]["winsafe"]
            require(clock == {"version":"=0.0.29", "features":["kernel"]}, "CNF-010", "winsafe clock")
            external(pkg, dep["version"])
            continue
        if name == "xml":
            requirement = tomllib.loads(read("crates/flow_storage/Cargo.toml"))["dependencies"]["xml"]
            external(pkg, requirement)
            continue
        if name in registry:
            if name in ("mltg","accesskit","accesskit_windows"):
                external(pkg, tomllib.loads(read("crates/flow_view/Cargo.toml"))["dependencies"][name])
            external(pkg, "=" + registry[name])
            continue
        root = Path("crates") / name
        require(Path(pkg["manifest_path"]).resolve() == (root/"Cargo.toml").resolve(), "CNF-010", name)
        manifest = tomllib.loads(read(root/"Cargo.toml"))
        require(manifest.get("lints") == {"workspace":True}, "CNF-005", name)
        require(read(root/"src/lib.rs").startswith("#![no_std]\n#![forbid(unsafe_code)]"), "CNF-009", name)
        targets(name, [t["kind"] for t in pkg["targets"]])
        for target in pkg["targets"]:
            entry = root/"src"/("main.rs" if target["kind"] == ["bin"] else "lib.rs")
            require(Path(target["src_path"]).resolve() == entry.resolve(), "CNF-010", name)
            if target["kind"] == ["bin"]:
                require(read(entry).startswith("#![forbid(unsafe_code)]"), "CNF-009", name)
    graph(actual, approved)
    for p in Path("crates").rglob("*.rs"):
        source(read(p), p)
    for p in [Path("Cargo.toml"),Path("clippy.toml"),*Path("crates").rglob("*.toml")]:
        require(not re.search(r"baseline|suppressions|ignoreFailures|['\"]allow['\"]",read(p),re.I),"CNF-005",p)
    print("conformance OK")


if __name__ == "__main__":
    check()
