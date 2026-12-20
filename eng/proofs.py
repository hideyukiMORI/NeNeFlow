"""Run mutations in memory against the same check functions as production."""


def prove(source, documents, graph, external, ui_dependency, targets, approved):
    package = {"name": "xml", "source": "registry+https://github.com/rust-lang/crates.io-index", "version": "1.0.0"}
    external(package, "=1.0.0")
    storage = "crates/flow_storage/src/lib.rs"
    source("extern crate std;\nuse std::fs::File;", storage)
    source("use std::io::{ErrorKind, Write};", "crates/flow_storage/src/document_file.rs")
    source("pub struct FlowId(u64);", "positive")
    body = "### RS-001 — example\n"
    table = "| RS-001 | planned | review |\n"
    documents(body, table)
    graph({"a":[]},{"a":[]})
    app = "crates/flow_app/src/review_worker.rs"
    source("use std::thread::{Builder, JoinHandle};", app)
    edit = "crates/flow_edit/src/lib.rs"
    source("#![no_std]\nuse flow_domain::Process;", edit)
    editing = {name: approved[name] for name in ("flow_domain", "flow_edit")}
    graph({"flow_edit": ["flow_domain"], "flow_domain": []}, editing)
    source("winsafe::GetLocalTime()", "crates/flow_win32/src/lib.rs")
    cases = [
        ("CNF-009",source,("use winsafe::GetLocalTime as now;", "crates/flow_view/src/lib.rs")),
        ("CNF-009",source,("winsafe::GetSystemTime()", storage)),
        ("CNF-009",source,("use std::io::{ErrorKind, Write};",storage)),
        ("CNF-009",source,("use std::fs::{hard_link, remove_file, rename, symlink_metadata};","crates/flow_storage/src/input_pair.rs")),
        ("CNF-009",source,("extern crate std;",edit)),
        ("CNF-009",source,("use std::time::Instant;",edit)),
        ("CNF-010",graph,(dict(editing, flow_edit=["flow_domain", "flow_review"]), editing)),
        ("CNF-010",graph,(dict(editing, flow_domain=["flow_edit"]), editing)),
        ("CNF-009",source,("use std::thread::spawn;","crates/flow_view/src/desktop.rs")),
        ("CNF-010",graph,({"mltg":["windows@0.62.2"]},{"mltg":["windows@0.51.1"]})),
        ("CNF-010",graph,({"windows":"0.58.0"},{"windows":"0.51.1"})),
        ("CNF-010",targets,("flow_view",[["lib"],["bin"]])),
        ("CNF-010",ui_dependency,({"version":"=0.0.29","features":["dwm","gui","shell","net"]},
                                 {"version":"=0.0.29","features":["advapi"]})),
        ("CNF-010",ui_dependency,({"version":"=0.0.29","features":["dwm","gui","shell"]},
                                 {"version":"=0.0.29","features":["advapi","net"]})),
        ("CNF-009",source,("use std::time::Instant;",app)),
        ("CNF-009",source,("use std::fs::File;",app)),
        ("CNF-009",source,("use std::thread::{Builder, JoinHandle};","crates/flow_review/src/lib.rs")),
        ("CNF-010",external,(package,"1.0.0")),
        ("CNF-010",external,(dict(package,source=None),"=1.0.0")),
        ("CNF-009",source,("use std::time::Instant;",storage)),
        ("CNF-009",source,("use std::fs::File;","crates/flow_domain/src/lib.rs")),
        ("CNF-009",source,("use std::fs::OpenOptions;",storage)),
        ("CNF-001",source,("struct FlowManager;","bad")),
        ("CNF-002",source,("enum A{} struct B;","bad")),
        ("CNF-005",source,("#![allow(warnings)]","bad")),
        ("CNF-006",documents,(body,"")),
        ("CNF-006",documents,(body*2,table)),
        ("CNF-006",documents,(body+"RS-002",table)),
        ("CNF-009",source,("use std::time::Instant;","bad")),
        ("CNF-009",source,('env!("PATH")',"bad")),
        ("CNF-010",graph,({"a":["b"]},{"a":[]})),
        ("RS-016",source,("#[derive(Default)] struct Id(u8);","bad")),
    ]
    for rule, check, args in cases:
        try:
            check(*args)
        except ValueError as error:
            if not str(error).startswith(rule+":"):
                raise
        else:
            raise RuntimeError(f"missed {rule}")
    print(f"negative proofs OK ({len(cases)})")
