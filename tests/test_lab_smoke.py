from __future__ import annotations

import importlib.util
import pathlib
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]
SCRIPT = ROOT / "scripts/lab-smoke.py"
SPEC = importlib.util.spec_from_file_location("lab_smoke", SCRIPT)
assert SPEC is not None and SPEC.loader is not None
lab_smoke = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(lab_smoke)


class PeerExpectationTests(unittest.TestCase):
    def test_complete_peer_expectation_parses(self):
        self.assertEqual(
            lab_smoke.parse_peer_expectations("r1=2,r2=2,r3=2"),
            {"r1": 2, "r2": 2, "r3": 2},
        )

    def test_missing_peer_is_rejected(self):
        with self.assertRaises(lab_smoke.argparse.ArgumentTypeError):
            lab_smoke.parse_peer_expectations("r1=2,r2=2")

    def test_duplicate_peer_is_rejected(self):
        with self.assertRaises(lab_smoke.argparse.ArgumentTypeError):
            lab_smoke.parse_peer_expectations("r1=2,r1=1,r2=2,r3=2")

    def test_peer_count_out_of_range_is_rejected(self):
        with self.assertRaises(lab_smoke.argparse.ArgumentTypeError):
            lab_smoke.parse_peer_expectations("r1=3,r2=2,r3=2")


class NextHopExpectationTests(unittest.TestCase):
    def test_expected_next_hops_parse(self):
        self.assertEqual(
            lab_smoke.parse_next_hops(
                "r1=192.0.2.2@10.0.31.2,r2=192.0.2.1@10.0.23.2"
            ),
            {
                ("r1", "192.0.2.2"): "10.0.31.2",
                ("r2", "192.0.2.1"): "10.0.23.2",
            },
        )

    def test_unknown_destination_is_rejected(self):
        with self.assertRaises(lab_smoke.argparse.ArgumentTypeError):
            lab_smoke.parse_next_hops("r1=203.0.113.99@10.0.31.2")

    def test_invalid_next_hop_is_rejected(self):
        with self.assertRaises(lab_smoke.argparse.ArgumentTypeError):
            lab_smoke.parse_next_hops("r1=192.0.2.2@not-an-ip")

    def test_duplicate_next_hop_is_rejected(self):
        with self.assertRaises(lab_smoke.argparse.ArgumentTypeError):
            lab_smoke.parse_next_hops(
                "r1=192.0.2.2@10.0.31.2,r1=192.0.2.2@10.0.12.2"
            )

    def test_route_output_extracts_expected_next_hop(self):
        self.assertEqual(
            lab_smoke.extract_next_hop("192.0.2.2 via 10.0.12.2 dev eth1 src 10.0.12.1"),
            "10.0.12.2",
        )

    def test_route_without_next_hop_is_rejected(self):
        with self.assertRaises(ValueError):
            lab_smoke.extract_next_hop("RTNETLINK answers: Network is unreachable")


class MissingRouteExpectationTests(unittest.TestCase):
    def test_missing_route_expectations_parse(self):
        self.assertEqual(
            lab_smoke.parse_missing_routes("r1=192.0.2.2,r2=192.0.2.1"),
            {("r1", "192.0.2.2"), ("r2", "192.0.2.1")},
        )

    def test_own_loopback_cannot_be_expected_missing(self):
        with self.assertRaises(lab_smoke.argparse.ArgumentTypeError):
            lab_smoke.parse_missing_routes("r1=192.0.2.1")

    def test_unknown_loopback_is_rejected(self):
        with self.assertRaises(lab_smoke.argparse.ArgumentTypeError):
            lab_smoke.parse_missing_routes("r1=203.0.113.7")

    def test_duplicate_missing_route_is_rejected(self):
        with self.assertRaises(lab_smoke.argparse.ArgumentTypeError):
            lab_smoke.parse_missing_routes("r1=192.0.2.2,r1=192.0.2.2")


class PeerJsonTests(unittest.TestCase):
    def test_only_established_peers_are_counted(self):
        summary = {
            "ipv4Unicast": {
                "peers": {
                    "10.0.12.2": {"remoteAs": 65002, "state": "Established"},
                    "10.0.31.2": {"remoteAs": 65003, "state": "Idle"},
                }
            }
        }
        self.assertEqual(lab_smoke.established_peers(summary), 1)


if __name__ == "__main__":
    unittest.main()
