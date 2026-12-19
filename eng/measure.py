"""Reproduce the AYANE language probes without touching the application."""
import json, subprocess, tempfile
from pathlib import Path

probes = [
("M1","enum E{A,B} fn f(x:E){match x{E::A=>()}}","E0004"),
("M1-wild","enum E{A,B} fn f(x:E){match x{_=>()}}","ok"),
("M2","mod a{pub struct Id(u64);} fn f(mut i:a::Id){i.0=3;}","E0616"),
("M3","fn f(){let x:u32;drop(x);}","E0381"),
("M3-field","struct S{x:u8,y:u8} fn f(){let s=S{x:0};}","E0063"),
("M4","mod a{pub struct Id(u64);} fn f(){let i=a::Id(1);}","E0603"),
("M4-type","struct Id(u64); fn f(i:Id){} fn g(){f(1);}","E0308"),
("M4-default","#[derive(Default)] struct Id(u64); fn f(){let i=Id::default();}","ok"),
("M5","#![no_std]\nfn f(){std::time::Instant::now();}","E0433"),
("M5-env",'#![no_std]\nconst V:&str=env!("PATH");',"ok"),
("M6","fn f(){flow_ui::render();}","E0433"),
("M7","#![forbid(unsafe_code)]\n#[allow(unsafe_code)] fn f(){}","E0453"),
("M7-stale","#![deny(unfulfilled_lint_expectations)]\n#[expect(unused_variables)] pub fn f(){}","unfulfilled_lint_expectations"),
("M8","#![allow(warnings)]\nfn f(){let x=1;}","ok")]
with tempfile.TemporaryDirectory() as d:
    out=[]
    for key,code,expected in probes:
        r=subprocess.run(["rustc","--edition=2024","--crate-type=lib","--emit=metadata","--error-format=json","-Dwarnings" if key=="M8" else "-Awarnings","-"],cwd=d,input=code,capture_output=True,encoding="utf8")
        errors=[e for e in map(json.loads,r.stderr.splitlines()) if e.get("level")=="error"]
        actual=errors[0]["code"]["code"] if r.returncode else "ok"
        if actual!=expected: raise SystemExit((key,actual,expected))
        out.append(dict(case=key,source=code,result=actual,message=errors[0]["message"] if errors else "accepted"))
Path("docs/quality/phase0.json").write_text(json.dumps(out,indent=2)+"\n",encoding="utf8",newline="\n")
