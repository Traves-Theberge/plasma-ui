"""Exercise the update workflow on a private copy of Blood and Rust sources."""
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

from drift import inventory


class SyncTest(unittest.TestCase):
    def setUp(self):
        sandbox = tempfile.TemporaryDirectory()
        self.addCleanup(sandbox.cleanup)
        root = Path(sandbox.name)
        here = Path(__file__).resolve().parent
        self.source = root / "plasma"
        self.port = root / "rust"
        shutil.copytree(here.parent / "plasma", self.source)
        (self.port / "plasma/src").mkdir(parents=True)
        for name in ["drift.py", "sync.py"]:
            shutil.copy(here / name, self.port / name)
        # Measure only this test's mutations. The live inventory can legitimately
        # have pending entries while Blood is being developed in parallel.
        (self.port / "blood-sources.json").write_text(json.dumps(inventory(self.source)))
        self.generated = self.port / "plasma/src/tokens.rs"
        self.sync()

    def sync(self, *args, success=True):
        process = subprocess.run([sys.executable, "sync.py", *args], cwd=self.port,
                                 text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        self.assertEqual(process.returncode, 0 if success else 1, process.stdout)
        return process.stdout

    def test_gallery_icons(self):
        icons = self.source.parent / "examples/gallery/icons.blood"
        icons.parent.mkdir(parents=True)
        icons.write_text("namespace gallery")
        self.assertIn("icons.blood", self.sync("--check", success=False))
        self.sync("--record-reviewed", "../examples/gallery/icons.blood")
        icons.write_text("namespace gallery // changed")
        self.assertIn("changed Blood source", self.sync("--check", success=False))

    def test_placement_card_tracks_gallery_changes(self):
        card = self.source.parent / "examples/gallery/placement.blood"
        card.parent.mkdir(parents=True)
        card.write_text("namespace gallery")
        self.assertIn("../examples/gallery/placement.blood",self.sync("--check",success=False))
        self.sync("--record-reviewed","../examples/gallery/placement.blood")
        card.write_text("namespace gallery // move")
        self.assertIn("changed Blood source",self.sync("--check",success=False))

    def test_popover_card_tracks_gallery_changes(self):
        card = self.source.parent / "examples/gallery/popover.blood"
        card.parent.mkdir(parents=True)
        card.write_text("namespace gallery")
        self.assertIn("../examples/gallery/popover.blood",self.sync("--check",success=False))
        self.sync("--record-reviewed","../examples/gallery/popover.blood")
        card.write_text("namespace gallery // move")
        self.assertIn("changed Blood source",self.sync("--check",success=False))

    def test_dialog_gallery_sources_are_independent_of_library_sources(self):
        gallery=self.source.parent/"examples/gallery"
        gallery.mkdir(parents=True)
        for name in ["focus.blood","alert.blood"]:
            with self.subTest(name=name):
                key=f"../examples/gallery/{name}"
                (gallery/name).write_text("namespace gallery")
                self.assertIn(key,self.sync("--check",success=False))
                self.sync("--record-reviewed",key)
                self.sync("--check")
                (gallery/name).write_text("namespace gallery // changed")
                self.assertIn(key,self.sync("--check",success=False))
                self.sync("--record-reviewed",key)
                self.sync("--check")

    def test_visual_change(self):
        old = self.generated.read_bytes()
        controls = self.source / "controls.blood"
        controls.write_text(controls.read_text().replace("0x00e5ff", "0x12abcd"))
        self.assertIn("Stale Rust defaults", self.sync("--check", success=False))
        self.assertEqual(old, self.generated.read_bytes())
        self.sync("--preview")
        self.assertIn("0x12abcd", self.generated.read_text())
        self.assertIn("controls.blood", self.sync("--check", success=False))
        self.sync("--record-reviewed", "controls.blood")
        self.sync("--check")

    def test_switch_geometry(self):
        controls = self.source / "controls.blood"
        text = controls.read_text()
        start = text.index('v.row("rail"', text.index("pub fn switch_row"))
        text = text[:start] + text[start:].replace(".Fixed(30.0)", ".Fixed(34.0)", 1)
        controls.write_text(text)
        self.assertIn("Stale Rust defaults", self.sync("--check", success=False))
        self.sync("--preview")
        self.assertIn("SWITCH_RAIL_WIDTH: f32 = 34.0", self.generated.read_text())

    def test_component_changes(self):
        (self.source / "new.blood").touch()
        (self.source / "level.blood").unlink()
        with (self.source / "toggle.blood").open("a") as f:
            f.write("\n// Component change\n")
        report = self.sync("--check", success=False)
        for message in ["added Blood source: plasma/new.blood", "removed Blood source: plasma/level.blood",
                        "changed Blood source: plasma/toggle.blood"]:
            self.assertIn(message, report)
        self.sync("--record-reviewed", "new.blood", success=False)
        self.assertIn("2 pending review", self.sync("--check", success=False))
