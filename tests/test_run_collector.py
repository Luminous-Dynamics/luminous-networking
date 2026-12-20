from __future__ import annotations

import importlib.util
import pathlib
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]
SCRIPT = ROOT / "scripts/collect-lab-run.py"
SPEC = importlib.util.spec_from_file_location("collect_lab_run", SCRIPT)
assert SPEC is not None and SPEC.loader is not None
collector = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(collector)


class DigestTests(unittest.TestCase):
    def test_sha256_bytes_matches_known_vector(self):
        self.assertEqual(
            collector.sha256_bytes(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        )

    def test_canonical_digest_ignores_dictionary_insertion_order(self):
        left = {"b": 2, "a": 1}
        right = {"a": 1, "b": 2}
        self.assertEqual(collector.canonical_digest(left), collector.canonical_digest(right))

    def test_artifact_digest_is_order_independent(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = pathlib.Path(temporary)
            (root / "a.txt").write_text("alpha", encoding="utf-8")
            (root / "b.txt").write_text("beta", encoding="utf-8")
            left = collector.aggregate_artifact_digest(root, ["a.txt", "b.txt"])
            right = collector.aggregate_artifact_digest(root, ["b.txt", "a.txt"])
            self.assertEqual(left, right)

    def test_artifact_digest_binds_path_and_content(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = pathlib.Path(temporary)
            (root / "a.txt").write_text("alpha", encoding="utf-8")
            original = collector.aggregate_artifact_digest(root, ["a.txt"])
            (root / "a.txt").rename(root / "b.txt")
            renamed = collector.aggregate_artifact_digest(root, ["b.txt"])
            self.assertNotEqual(original, renamed)

    def test_receipt_digest_excludes_its_own_value(self):
        manifest = {
            "run_id": "test-run",
            "result": {"status": "PASS"},
            "evidence": {
                "raw_data_digest": "a" * 64,
                "analysis_digest": "b" * 64,
                "receipt_digest": None,
            },
        }
        receipt = collector.compute_receipt_digest(manifest)
        manifest["evidence"]["receipt_digest"] = receipt
        self.assertEqual(collector.compute_receipt_digest(manifest), receipt)


class ImageDigestTests(unittest.TestCase):
    def test_resolves_digest_for_exact_repository(self):
        digest = "sha256:" + "a" * 64
        resolved = collector.resolve_oci_digest(
            "quay.io/frrouting/frr:containerlab-10.7.1",
            [f"other.example/frr@{digest}", f"quay.io/frrouting/frr@{digest}"],
        )
        self.assertEqual(resolved, digest)

    def test_does_not_accept_digest_for_different_repository(self):
        digest = "sha256:" + "a" * 64
        resolved = collector.resolve_oci_digest(
            "quay.io/frrouting/frr:containerlab-10.7.1",
            [f"mirror.example/frr@{digest}"],
        )
        self.assertIsNone(resolved)

    def test_rejects_malformed_digest(self):
        resolved = collector.resolve_oci_digest(
            "quay.io/frrouting/frr:containerlab-10.7.1",
            ["quay.io/frrouting/frr@sha256:bad"],
        )
        self.assertIsNone(resolved)


if __name__ == "__main__":
    unittest.main()
