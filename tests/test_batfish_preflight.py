from __future__ import annotations

import importlib.util
import pathlib
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]
SCRIPT = ROOT / "scripts/batfish-preflight.py"
SPEC = importlib.util.spec_from_file_location("batfish_preflight", SCRIPT)
assert SPEC is not None and SPEC.loader is not None
batfish = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(batfish)


class BatfishPreflightTests(unittest.TestCase):
    def test_clean_cumulus_bgp_model_passes(self):
        result = batfish.evaluate_preflight(
            [{"File_Name": "r1.cfg", "Status": "PASSED"}],
            [],
            [{"Node": "r1", "Remote_Node": "r2", "Configured_Status": "UNIQUE_MATCH"}],
            [{"Node": "r1", "Remote_Node": "r2", "Established_Status": "ESTABLISHED"}],
        )
        self.assertEqual(result["status"], "PASS")

    def test_parse_warning_is_inconclusive(self):
        result = batfish.evaluate_preflight(
            [{"File_Name": "r1.cfg", "Status": "PARTIALLY_UNRECOGNIZED"}],
            [],
            [{"Configured_Status": "UNIQUE_MATCH"}],
            [{"Established_Status": "ESTABLISHED"}],
        )
        self.assertEqual(result["status"], "INCONCLUSIVE")

    def test_any_initialization_issue_is_inconclusive(self):
        result = batfish.evaluate_preflight(
            [{"File_Name": "r1.cfg", "Status": "PASSED"}],
            [{"Type": "Parse warning", "Details": "Unrecognized syntax"}],
            [{"Configured_Status": "UNIQUE_MATCH"}],
            [{"Established_Status": "ESTABLISHED"}],
        )
        self.assertEqual(result["status"], "INCONCLUSIVE")

    def test_bgp_configuration_mismatch_fails(self):
        result = batfish.evaluate_preflight(
            [{"File_Name": "r1.cfg", "Status": "PASSED"}],
            [],
            [{"Node": "r1", "Remote_Node": "r2", "Configured_Status": "NO_MATCH_FOUND"}],
            [{"Node": "r1", "Remote_Node": "r2", "Established_Status": "NOT_COMPATIBLE"}],
        )
        self.assertEqual(result["status"], "FAIL")

    def test_missing_bgp_rows_are_inconclusive(self):
        result = batfish.evaluate_preflight(
            [{"File_Name": "r1.cfg", "Status": "PASSED"}],
            [],
            [],
            [],
        )
        self.assertEqual(result["status"], "INCONCLUSIVE")

    def test_missing_parse_status_is_inconclusive(self):
        result = batfish.evaluate_preflight([], [], [], [], require_bgp=False)
        self.assertEqual(result["status"], "INCONCLUSIVE")

    def test_standalone_frr_remains_unqualified_pending_parser_probe(self):
        with tempfile.TemporaryDirectory() as temporary:
            snapshot = pathlib.Path(temporary)
            (snapshot / "configs").mkdir()
            (snapshot / "configs/r1.cfg").write_text(
                "frr version 10.7.1\nhostname r1\n", encoding="utf-8"
            )
            errors = batfish.validate_snapshot_layout("frr", snapshot)
            self.assertTrue(errors)
            self.assertIn("not in this adapter", errors[0])

    def test_sonic_layout_requires_config_db(self):
        with tempfile.TemporaryDirectory() as temporary:
            snapshot = pathlib.Path(temporary)
            (snapshot / "sonic_configs/r1").mkdir(parents=True)
            errors = batfish.validate_snapshot_layout("sonic", snapshot)
            self.assertTrue(errors)
            self.assertIn("config_db.json", errors[0])

    def test_cumulus_layout_requires_concatenated_configuration(self):
        with tempfile.TemporaryDirectory() as temporary:
            snapshot = pathlib.Path(temporary)
            (snapshot / "configs").mkdir()
            (snapshot / "configs/r1.cfg").write_text(
                "hostname r1\nfrr version 10.7.1\n", encoding="utf-8"
            )
            self.assertEqual(batfish.validate_snapshot_layout("cumulus", snapshot), [])


if __name__ == "__main__":
    unittest.main()
