"""Focused checks for packaging inputs. Does not sign, install or build."""
import json
import tempfile
import zipfile
import unittest
from xml.etree import ElementTree

import build


NAMES = ("AppxManifest.xml", "flow_app.exe", "ThirdPartyNotices.txt", "LICENSE.txt",
         "RustLibraryNotices.html", "ThemeSources.md", "Assets/Logo44.png",
         "Assets/Logo50.png", "Assets/Logo150.png")


class StoreInputs(unittest.TestCase):
    def test_version(self):
        self.assertEqual(build.version("1.0.42"), "1.0.42.0")
        self.assertEqual(build.version("65535.65535.65535"), "65535.65535.65535.0")
        for bad in ("0.1.0", "1.2", "1.2.3.4", "1.02.3", "1.2.3-beta",
                    "65536.0.1", "1.65536.0", "1.0.65536", "１.2.3"):
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                build.version(bad)

    def test_identity_and_escaping(self):
        data = dict(Name="Example.Flow", Publisher="CN=Example & Company",
                    DisplayName='Flow "Edition" & Co', PublisherDisplayName="A & B")
        root = ElementTree.fromstring(build.manifest(build.identity(data), "1.0.0.0"))
        item = root.find("{*}Identity")
        self.assertEqual(item.get("Publisher"), data["Publisher"])
        self.assertEqual(item.get("ProcessorArchitecture"), "x64")
        self.assertEqual(root.find(".//{*}VisualElements").get("DisplayName"), data["DisplayName"])
        self.assertEqual(root.find(".//{*}PublisherDisplayName").text, data["PublisherDisplayName"])
        self.assertEqual([c.get("Name") for c in root.find("{*}Capabilities")], ["runFullTrust"])
        self.assertEqual(root.find(".//{*}Application").get("Executable"), "flow_app.exe")
        for key in build.LOCAL:
            with self.subTest(key=key), self.assertRaises(ValueError):
                build.identity({**data, key: build.LOCAL[key]})
        for bad in (None, {}, dict(data, Name="bad name"), dict(data, Publisher=""),
                    dict(data, DisplayName="bad\nvalue"), dict(data, unrelated="x")):
            with self.assertRaises(ValueError):
                build.identity(bad)

    def test_extra_and_changed_payload(self):
        build.OUTPUT.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=build.OUTPUT) as directory:
            stage = build.Path(directory) / "payload"
            other = stage.with_name("unpacked")
            stage.mkdir()
            other.mkdir()
            names = NAMES
            for folder in (stage, other):
                (folder / "Assets").mkdir()
                for name in names:
                    (folder / name).write_text(name)
            build.check_payload(stage)
            (other / "AppxBlockMap.xml").write_text("package metadata")
            self.assertEqual(set(build.verify_files(stage, other)), set(names))
            (stage / "private.bpmn").write_text("not allowed")
            with self.assertRaisesRegex(ValueError, "Unexpected"):
                build.check_payload(stage)
            stage.joinpath("private.bpmn").unlink()
            (other / "flow_app.exe").write_text("different")
            with self.assertRaisesRegex(ValueError, "differs"):
                build.verify_files(stage, other)
            stage.joinpath("LICENSE.txt").unlink()
            with self.assertRaisesRegex(ValueError, "missing"):
                build.check_payload(stage)

    def test_palette_sources(self):
        table = (build.ROOT / "docs/design/ThemeSources.md").read_text(encoding="utf-8")
        bases = (build.ROOT / "crates/flow_view/src/theme/base.rs").read_text(encoding="utf-8")
        self.assertNotIn("../../crates/", build.theme_sources(table, bases))
        for bad in (table.replace("| abyss |", "| typo |"), table.replace("Apache-2.0;", "MIT;"),
                    table.replace("| abyss |", "| blue |")):
            with self.assertRaises(ValueError):
                build.theme_sources(bad, bases)
        notices = build.palette_notices()
        self.assertIn("folke/tokyonight.nvim", notices)
        self.assertIn("tokyo-night/tokyo-night-vscode-theme", notices)
        self.assertEqual(notices.count("Git blob "), 21)
        self.assertIn("Copyright (C) JetBrains s.r.o.", notices)
        for text in (table, notices):
            self.assertNotRegex(text, r"/(?:blob|tree)/(?:main|master)/")
        for line in table.splitlines():
            if "[原典](https://github.com/" in line:
                self.assertRegex(line, r"/(?:blob|tree)/[0-9a-f]{40}(?:/|\))")

    def test_duplicate_identity_key(self):
        with self.assertRaisesRegex(ValueError, "Duplicate"):
            json.loads('{"Name":"Example.Product","Name":"Other.Product"}',
                       object_pairs_hook=build.distinct_keys)

    def test_final_archive(self):
        data = build.identity(dict(Name="Example.Product", Publisher="CN=Example",
                                   PublisherDisplayName="Fixture", DisplayName="Test Product"))
        number = "1.2.3.0"
        build.OUTPUT.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=build.OUTPUT) as folder:
            work = build.Path(folder)
            path = work / build.package_name("candidate", number)
            payload = {name: name.encode() for name in NAMES}
            payload["AppxManifest.xml"] = build.manifest(data, number).encode()
            with zipfile.ZipFile(path, "w") as archive:
                for name, content in payload.items():
                    archive.writestr(name, content)
                archive.writestr("AppxBlockMap.xml", "fixture")
                archive.writestr("[Content_Types].xml", "fixture")
            files = {k: build.hashlib.sha256(v).hexdigest() for k, v in payload.items()}
            sha = build.digest(path)
            report = dict(mode="candidate", version=number, target=build.TARGET, signed=False,
                          head="fixture", dirty=False, files=files, package=sha)
            (work / "SHA256SUMS").write_text(f"{sha}  {path.name}\n", encoding="ascii")

            def check(info=data, **changes):
                (work / "report.json").write_text(json.dumps({**report, **changes}), encoding="utf-8")
                build.verify_package(work, info, "candidate", number, "fixture")

            check()
            with self.assertRaisesRegex(ValueError, "Manifest"):
                check(dict(data, Publisher="CN=Other"))
            for bad in (dict(dirty=True), dict(mode="local-test"), dict(head="different"),
                        dict(files={**files, "flow_app.exe": "bad"})):
                with self.assertRaises(ValueError):
                    check(**bad)
            with path.open("ab") as stream:
                stream.write(b"trailing bytes")
            with self.assertRaisesRegex(ValueError, "checksum"):
                check()

    def test_private_paths(self):
        root = build.Path("D:/Flow Test/User Name")
        roots = {root: "/build/home"}
        flags = build.release_flags(roots).split("\x1f")
        self.assertEqual(flags[:2], ["-C", "target-feature=+crt-static"])
        self.assertIn(f"--remap-path-prefix={root}=/build/home", flags)
        self.assertIn("--remap-path-prefix=D:/Flow Test/User Name=/build/home", flags)
        with self.assertRaises(ValueError):
            build.release_flags({build.Path("D:/"): "/build"})
        build.check_build_paths(b"file: /build/home/.cargo/registry/src/lib.rs", roots)
        for directory in (str(root), root.as_posix().lower()):
            for encoding in ("utf-8", "utf-16-le"):
                data = b"\0" + (directory + "/.cargo/registry/src").encode(encoding)
                with self.subTest(directory=directory, encoding=encoding), self.assertRaises(ValueError):
                    build.check_build_paths(data, roots)

    def test_unlicensed_package(self):
        with self.assertRaisesRegex(ValueError, "No notices"):
            build.notices([dict(name="fixture", version="1.2.3", source="fixture",
                                manifest_path=str(build.TOOLS / "Cargo.toml"))])


if __name__ == "__main__":
    unittest.main()
