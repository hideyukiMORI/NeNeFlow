"""Build an isolated, unsigned x64 MSIX without uploading or installing it."""
import argparse
import hashlib
import json
import os
import re
import shutil
import struct
import subprocess
import tempfile
import zipfile
from pathlib import Path
from xml.sax.saxutils import escape, quoteattr

ROOT = Path(__file__).resolve().parents[2]
TOOLS = Path(__file__).resolve().parent
OUTPUT = Path("D:/NeNeFlow/outputs/store-readiness")
TARGET = "x86_64-pc-windows-msvc"
LOCAL = dict(Name="NeNeFlow.LocalTest", Publisher="CN=NeNeFlow.LocalTest",
             PublisherDisplayName="NeNe Flow Local Test", DisplayName="NeNe Flow (Local Test)")
ACCESSKIT = {("accesskit", "0.25.2"), ("accesskit_consumer", "0.39.3"),
             ("accesskit_windows", "0.35.3")}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def output(*command):
    return subprocess.check_output(command, cwd=ROOT, encoding="utf-8").strip()


def version(value):
    require(re.fullmatch(r"[1-9][0-9]{0,4}(?:\.(?:0|[1-9][0-9]{0,4})){2}", value)
            and all(int(n) <= 65535 for n in value.split(".")), "Invalid Store version")
    return value + ".0"


def identity(values):
    require(isinstance(values, dict) and values.keys() == LOCAL.keys(),
            "Expected Name, Publisher, PublisherDisplayName and DisplayName")
    for key, value in values.items():
        require(isinstance(value, str) and value.strip() == value and value
                and all(ch.isprintable() for ch in value)
                and value.casefold() != LOCAL[key].casefold(), f"Invalid {key}")
    require(re.fullmatch(r"[a-zA-Z0-9.-]{3,50}", values["Name"]), "Invalid Name")
    require(values["Publisher"].startswith("CN=") and len(values["Publisher"]) > 3,
            "Invalid Publisher")
    return values


def manifest(info, number):
    return fr'''<?xml version="1.0" encoding="utf-8"?>
<Package xmlns="http://schemas.microsoft.com/appx/manifest/foundation/windows10"
 xmlns:uap="http://schemas.microsoft.com/appx/manifest/uap/windows10"
 xmlns:rescap="http://schemas.microsoft.com/appx/manifest/foundation/windows10/restrictedcapabilities"
 IgnorableNamespaces="uap rescap">
 <Identity Name={quoteattr(info["Name"])} Publisher={quoteattr(info["Publisher"])}
  Version="{number}" ProcessorArchitecture="x64"/>
 <Properties>
  <DisplayName>{escape(info["DisplayName"])}</DisplayName>
  <PublisherDisplayName>{escape(info["PublisherDisplayName"])}</PublisherDisplayName>
  <Logo>Assets\Logo50.png</Logo>
 </Properties>
 <Dependencies>
  <TargetDeviceFamily Name="Windows.Desktop" MinVersion="10.0.22000.0" MaxVersionTested="10.0.26100.0"/>
 </Dependencies>
 <Resources><Resource Language="ja-JP"/></Resources>
 <Applications>
  <Application Id="Flow" Executable="flow_app.exe" EntryPoint="Windows.FullTrustApplication">
   <uap:VisualElements DisplayName={quoteattr(info["DisplayName"])}
    Description="BPMN 業務フローの作成・編集・運用"
    Square150x150Logo="Assets\Logo150.png" Square44x44Logo="Assets\Logo44.png"
    BackgroundColor="transparent"/>
  </Application>
 </Applications>
 <Capabilities><rescap:Capability Name="runFullTrust"/></Capabilities>
</Package>
'''


def resources(number):
    parts = number.replace(".", ",")
    return f'''1 ICON "Flow.ico"
1 VERSIONINFO
FILEVERSION {parts}
PRODUCTVERSION {parts}
FILEOS 0x40004
FILETYPE 0x1
BEGIN
 BLOCK "StringFileInfo"
 BEGIN
  BLOCK "040904B0"
  BEGIN
   VALUE "FileDescription", "NeNe Flow"
   VALUE "FileVersion", "{number}"
   VALUE "OriginalFilename", "flow_app.exe"
   VALUE "ProductName", "NeNe Flow"
   VALUE "ProductVersion", "{number}"
  END
 END
 BLOCK "VarFileInfo"
 BEGIN
  VALUE "Translation", 0x409, 1200
 END
END
'''


def notices(packages):
    # Include the entire frozen dependency inventory, including build tools.
    texts = ["NeNe Flow - third-party notices\n"]
    for item in sorted(packages, key=lambda p: (p["name"], p["version"])):
        if not item["source"]:
            continue
        key = (item["name"], item["version"])
        folder = Path(item["manifest_path"]).parent
        files = sorted(p for p in folder.iterdir() if p.is_file()
                       and re.match(r"^(license|licence|notice|copying|copyright)", p.name, re.I))
        if key in ACCESSKIT and not files:
            files = [TOOLS / "accesskit" / "LICENSE-MIT"]
        require(files, f"No notices found for {key}")
        texts.append(f"\n---- {key[0]} {key[1]} ({item['license']}) ----\n")
        for source in files:
            body = source.read_text(encoding="utf-8-sig")
            require(body.strip(), f"Empty notice for {key}")
            texts.extend([source.name, body])
    return "\n".join(texts)


def theme_sources(table, bases):
    declared = re.findall(r'^\s*seed\("([^"]+)"', bases, re.M)
    names = re.findall(r"^\| ([^|]+?) \| [^|]+ \| [^|]+ \| \[原典\]\(https://[^)]+\) \|$", table, re.M)
    require(names and len(set(names)) == len(names)
            and sorted(declared) == sorted(["Navy", *names]), "Theme inventory mismatch")
    for line in table.splitlines():
        if "github.com/folke/tokyonight.nvim/" in line:
            require("| Apache-2.0;" in line, "Tokyo Night source license mismatch")
    return table.replace("[配色表](../../crates/flow_view/src/theme/base.rs)", "配色表")


def palette_notices():
    texts = ["\nPalette sources and licenses (see ThemeSources.md)"]
    for file, marker in (("apache", "Apache License"), ("mit", "Permission is hereby granted"),
                         ("vim", "VIM LICENSE")):
        content = (TOOLS / "palettes" / (file + ".txt")).read_text(encoding="utf-8")
        require(marker in content, f"Invalid palette notice: {file}")
        texts.append(content)
    return "\n".join(texts)


def sdk_path():
    root = Path(os.environ["ProgramFiles(x86)"]) / "Windows Kits/10/bin"
    choices = [p / "x64" for p in root.iterdir() if re.fullmatch(r"10\.0\.\d+\.\d+", p.name)
               and all((p / "x64" / tool).is_file() for tool in ("makeappx.exe", "rc.exe"))]
    require(choices, "Windows SDK x64 tools required")
    return max(choices, key=lambda p: tuple(map(int, p.parent.name.split("."))))


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def check_inventory(files):
    allowed = {"LICENSE.txt", "ThirdPartyNotices.txt", "ThemeSources.md",
               "RustLibraryNotices.html", "AppxManifest.xml", "flow_app.exe",
               "Assets/Logo44.png", "Assets/Logo50.png", "Assets/Logo150.png"}
    require(files == allowed, f"Unexpected or missing files: {files ^ allowed}")


def check_payload(stage):
    check_inventory({p.relative_to(stage).as_posix() for p in stage.rglob("*") if p.is_file()})


def verify_files(source, extracted):
    def inventory(root):
        return {p.relative_to(root).as_posix(): digest(p) for p in root.rglob("*") if p.is_file()}
    expected = inventory(source)
    actual = inventory(extracted)
    for name in ("AppxBlockMap.xml", "[Content_Types].xml"):
        actual.pop(name, None)
    require(expected == actual, "Unpacked payload differs from the staging directory")
    return expected


def distinct_keys(pairs):
    values = dict(pairs)
    require(len(values) == len(pairs), "Duplicate JSON key")
    return values


def load_json(path):
    return json.loads(path.read_text(encoding="utf-8-sig"), object_pairs_hook=distinct_keys)


def package_name(mode, number):
    return f"NeNeFlow-{mode}-{number}-x64.msix"


def verify_package(work, info, mode, number, head):
    report = load_json(work / "report.json")
    require(report["mode"] == mode and report["version"] == number
            and report["target"] == TARGET and report["signed"] is False, "Unexpected package type")
    require(report["head"] == head, "Package built from another commit")
    if mode == "candidate":
        require(report["dirty"] is False, "Candidate has local changes")
    pack = work / package_name(mode, number)
    sha = digest(pack)
    require(report["package"] == sha and (work / "SHA256SUMS").read_text(encoding="ascii")
            == f"{sha}  {pack.name}\n", "Package checksum mismatch")
    files = report["files"]
    check_inventory(set(files))
    roots = build_roots()
    with zipfile.ZipFile(pack) as archive:
        expected = set(files) | {"AppxBlockMap.xml", "[Content_Types].xml"}
        require(sorted(archive.namelist()) == sorted(expected), "Unexpected MSIX contents")
        for name, checksum in files.items():
            contents = archive.read(name)
            require(hashlib.sha256(contents).hexdigest() == checksum, f"MSIX content mismatch: {name}")
            check_build_paths(contents, roots)
        xml = archive.read("AppxManifest.xml").decode("utf-8").replace("\r\n", "\n")
        require(xml == manifest(info, number), "Manifest does not match the requested product")
    return sha


def build_roots():
    return {
        Path.home(): "/build/home",
        Path(output("rustc", "--print", "sysroot")): "/build/rust",
        Path(os.environ.get("CARGO_HOME") or Path.home() / ".cargo"): "/build/cargo",
        ROOT: "/build/flow",
        OUTPUT: "/build/output",
    }


def release_flags(roots):
    flags = ["-C", "target-feature=+crt-static"]
    for root, mapped in roots.items():
        require(root.is_absolute() and root.parent != root, "Expected a build directory")
        for path in (str(root), root.as_posix()):
            flags.append(f"--remap-path-prefix={path}={mapped}")
    return "\x1f".join(flags)


def check_build_paths(data, roots):
    # Rust panic locations can expose absolute paths even without debug symbols.
    lowered = data.lower()
    for root in roots:
        for path in (str(root), root.as_posix()):
            for encoding in ("utf-8", "utf-16-le"):
                require(path.encode(encoding).lower() not in lowered,
                        "Local build path in distribution file")


def build(identity_file, verify=None):
    head = output("git", "rev-parse", "HEAD")
    dirty = bool(output("git", "status", "--porcelain"))
    if identity_file:
        require(not dirty and output("git", "branch", "--show-current") == "main"
                and output("git", "rev-parse", "origin/main") == head,
                "Store candidates require a clean main synchronized with origin/main")
        info = identity(load_json(identity_file))
        mode = "candidate"
    else:
        info, mode = LOCAL, "local-test"
    require(output("rustc", "-V").split()[1] == (ROOT / "eng/rust-version").read_text().strip(),
            "Unexpected rustc version")
    graph = json.loads(output("cargo", "metadata", "--format-version", "1", "--frozen"))
    app, = [p for p in graph["packages"] if p["name"] == "flow_app" and not p["source"]]
    number = version(app["version"])
    if verify:
        sha = verify_package(verify, info, mode, number, head)
        print(f"Verified {mode} {package_name(mode, number)} {sha}")
        return
    sdk = sdk_path()
    OUTPUT.mkdir(parents=True, exist_ok=True)
    work = Path(tempfile.mkdtemp(prefix=f"{mode}-{number}-", dir=OUTPUT))
    print(work, flush=True)
    roots = build_roots()
    env = os.environ.copy()
    env.update(TEMP=str(work), TMP=str(work), CARGO_BUILD_JOBS="1",
               CARGO_TARGET_DIR=str(work / "target" if identity_file else OUTPUT / "target"),
               CARGO_ENCODED_RUSTFLAGS=release_flags(roots))
    for key in ("RUSTFLAGS", "CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS", "CARGO_BUILD_RUSTFLAGS"):
        env.pop(key, None)
    stage = work / "payload"
    assets = stage / "Assets"
    assets.mkdir(parents=True)
    subprocess.run(["pwsh", "-NoProfile", "-File", TOOLS / "render-logo.ps1",
                    "-OutputDirectory", work], env=env, check=True)
    for size in (44, 50, 150, 300):
        png = work / f"Logo{size}.png"
        data = png.read_bytes()
        require(data[:8] == b"\x89PNG\r\n\x1a\n" and struct.unpack(">II", data[16:24]) ==
                (size, size), f"Invalid PNG {png}")
        if size != 300:
            shutil.copyfile(png, assets / png.name)
    (work / "Flow.rc").write_text(resources(number), encoding="ascii")
    subprocess.run([sdk / "rc.exe", "/nologo", "/fo", "Flow.res", "Flow.rc"],
                   cwd=work, env=env, check=True)
    result = subprocess.run(["cargo", "rustc", "-p", "flow_app", "--bin", "flow_app",
                             "--target", TARGET, "--release", "--frozen", "--message-format=json",
                             "--", "-C", f"link-arg={work / 'Flow.res'}"],
                            cwd=ROOT, env=env, stdout=subprocess.PIPE, encoding="utf-8")
    records = [json.loads(line) for line in result.stdout.splitlines()]
    for item in records:
        if item.get("reason") == "compiler-message":
            print(item["message"]["rendered"])
    result.check_returncode()
    binary, = [Path(r["executable"]) for r in records if r.get("executable")
               and r["target"]["name"] == "flow_app"]
    inspections = output("pwsh", "-NoProfile", "-File", TOOLS / "verify-exe.ps1",
                         "-Binary", binary, "-Version", number).splitlines()
    shutil.copyfile(binary, stage / "flow_app.exe")
    std_notices = Path(output("rustc", "--print", "sysroot")) / "share/doc/rust/COPYRIGHT-library.html"
    require(std_notices.is_file(), "Install the rust-docs component for standard library notices")
    shutil.copyfile(std_notices, stage / "RustLibraryNotices.html")
    shutil.copyfile(ROOT / "LICENSE", stage / "LICENSE.txt")
    sources = theme_sources((ROOT / "docs/design/ThemeSources.md").read_text(encoding="utf-8"),
                            (ROOT / "crates/flow_view/src/theme/base.rs").read_text(encoding="utf-8"))
    (stage / "ThemeSources.md").write_text(sources, encoding="utf-8")
    (stage / "ThirdPartyNotices.txt").write_text(
        notices(graph["packages"]) + "\n" + palette_notices(), encoding="utf-8")
    (stage / "AppxManifest.xml").write_text(manifest(info, number), encoding="utf-8")
    check_payload(stage)
    for path in stage.rglob("*"):
        if path.is_file():
            check_build_paths(path.read_bytes(), roots)
    pack = work / package_name(mode, number)
    extracted = work / "unpacked"
    make = sdk / "makeappx.exe"
    subprocess.run([make, "pack", "/d", stage, "/p", pack, "/h", "SHA256", "/no"],
                   cwd=work, env=env, check=True)
    subprocess.run([make, "unpack", "/p", pack, "/d", extracted, "/no"],
                   cwd=work, env=env, check=True)
    files = verify_files(stage, extracted)
    require(output("git", "rev-parse", "HEAD") == head, "HEAD changed during build")
    if identity_file:
        require(not output("git", "status", "--porcelain"), "Sources changed during build")
    (work / "SHA256SUMS").write_text(f"{digest(pack)}  {pack.name}\n", encoding="ascii")
    report = dict(mode=mode, version=number, head=head, dirty=dirty, sdk=sdk.parent.name,
                  target=TARGET, imports=inspections, files=files, package=digest(pack), signed=False)
    (work / "report.json").write_text(json.dumps(report, indent=2), encoding="utf-8")
    verify_package(work, info, mode, number, head)
    print(pack)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--identity", type=Path, help="Partner Center identity JSON for clean main only")
    parser.add_argument("--verify", type=Path, help="Recheck a build directory without rebuilding")
    args = parser.parse_args()
    build(args.identity, args.verify)
