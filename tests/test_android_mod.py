import io
import tempfile
import tomllib
import unittest
import zipfile
from pathlib import Path

from tools import android_mod
from tools.android_mod import Refused

MANIFEST = """id = "carry"
name = "Carry"
version = "0.3.0"
api = "0.2"

[native] # built by the launcher
game = "26.3"
horizon = "dd67b76"

[[settings]]
key = "slow"

[native.extra]
a = 1

[dependencies]
lib = ">=1"
"""


class AndroidMod(unittest.TestCase):
    def test_only_the_native_tables_leave_the_manifest(self):
        left = tomllib.loads(android_mod.without_native(MANIFEST))
        self.assertEqual(left, {
            "id": "carry", "name": "Carry", "version": "0.3.0", "api": "0.2",
            "settings": [{"key": "slow"}], "dependencies": {"lib": ">=1"},
        })

    def test_a_mod_that_edits_the_game_is_refused(self):
        with self.assertRaisesRegex(Refused, r"\[\[native\.mixin\]\]"):
            android_mod.check({"native": {"game": "26.3", "mixin": [{"id": "x"}]}})

    def test_a_lost_permission_is_a_warning(self):
        self.assertEqual(android_mod.check({"native": {"game": "26.3"}}), [])
        self.assertIn("websocket", android_mod.check({"native": {"websocket": True}})[0])

    def test_the_sdk_comes_from_the_checkout(self):
        root = Path("/game")
        for line in (
            'horizon-mod-api = { path = ".horizon/sdk/api/crates/horizon-mod-api" }',
            'mod_api = { package = "horizon-mod-api", path = ".horizon/sdk/api/crates/horizon-mod-api" }',
        ):
            text = android_mod.for_checkout(f'[package]\nname = "m"\n[dependencies]\n{line}\nserde = "1"\n', root)
            cargo = tomllib.loads(text)
            self.assertEqual(cargo["dependencies"]["horizon-mod-api"]["path"], "/game/crates/horizon-mod-api")
            self.assertEqual(cargo["dependencies"]["serde"], "1")
            self.assertEqual(cargo["workspace"], {})

    def test_an_unknown_api_dependency_is_refused(self):
        with self.assertRaises(Refused):
            android_mod.for_checkout('[dependencies]\nhorizon-mod-api = "1"\n', Path("/game"))

    def test_a_package_cannot_write_outside_its_folder(self):
        for name in ("../evil", "/evil", "a/../../evil", "C:evil"):
            data = io.BytesIO()
            with zipfile.ZipFile(data, "w") as package:
                package.writestr(name, "x")
            with tempfile.TemporaryDirectory() as folder, self.assertRaises(Refused, msg=name):
                android_mod.unpack(data.getvalue(), Path(folder))


if __name__ == "__main__":
    unittest.main()
