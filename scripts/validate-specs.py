#!/usr/bin/env python3
"""Dependency-free structural checks for repository schemas and fixtures."""
from __future__ import annotations

import json
import pathlib
import re
import tomllib

ROOT = pathlib.Path(__file__).resolve().parents[1]


def load_json(path: pathlib.Path):
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        raise SystemExit(f"FAIL: {path.relative_to(ROOT)}: {exc}") from exc


def require(condition: bool, message: str) -> None:
    if not condition:
        raise SystemExit(f"FAIL: {message}")


ncc = load_json(ROOT / "schemas/network-change-contract-v0.1.schema.json")
manifest_schema = load_json(ROOT / "schemas/benchmark-run-manifest-v0.1.schema.json")
fixture = load_json(ROOT / "tests/fixtures/benchmark-run-manifest-software-lab-not-run.json")
manifest_v2 = load_json(ROOT / "schemas/network-test-run-manifest-v0.2.schema.json")
fixture_v2 = load_json(ROOT / "tests/fixtures/network-test-run-manifest-fault-injection-not-run-v0.2.json")
profiles = tomllib.loads((ROOT / "benchmarks/profiles.toml").read_text(encoding="utf-8"))

draft = "https://json-schema.org/draft/2020-12/schema"
require(ncc.get("$schema") == draft, "NCC schema draft")
require(
    set(ncc["required"]) >= {"contract_id", "schema_version", "authority", "scope", "intent"},
    "NCC top-level required fields",
)
require(
    set(ncc["properties"]["scope"]["required"]) == {"sites", "devices", "services"},
    "NCC scope schema matches Rust model",
)
require(
    "capability_assessment_digest" in ncc["properties"]["preconditions"]["required"],
    "NCC preconditions bind per-device capability assessment digest",
)
require(manifest_schema.get("$schema") == draft, "benchmark manifest schema draft")

required_manifest = {
    "schema_version", "run_id", "run_class", "source", "target", "topology",
    "profile", "traffic_generator", "calibration", "measurement", "timestamps",
    "result", "evidence",
}
require(set(manifest_schema["required"]) >= required_manifest, "benchmark manifest required fields")
require(
    set(manifest_schema["properties"]["result"]["properties"]["status"]["enum"])
    == {"PASS", "FAIL", "INCONCLUSIVE", "NOT_RUN"},
    "benchmark status vocabulary",
)

require(fixture["schema_version"] == "0.1", "fixture schema version")
require(fixture["run_class"] == "software_lab", "fixture run class")
require(fixture["result"]["status"] == "NOT_RUN", "fixture must not imply an executed test")
require(
    fixture["timestamps"]["started_at"] is None and fixture["timestamps"]["ended_at"] is None,
    "NOT_RUN timestamps must be null",
)
require(fixture["evidence"]["raw_data_digest"] is None, "NOT_RUN fixture cannot claim raw evidence")
revision = fixture["source"]["revision"]
require(
    revision is None or re.fullmatch(r"[A-Fa-f0-9]{40}([A-Fa-f0-9]{24})?", revision) is not None,
    "source revision format",
)
require("profile" in profiles and len(profiles["profile"]) >= 5, "benchmark profiles present")
for profile_name in ("bgp_data_plane_convergence", "controller_control_plane_scale", "telemetry_overhead"):
    require(profile_name in profiles["profile"], f"{profile_name} benchmark profile present")
require(
    "RFC 7747" in profiles["profile"]["bgp_data_plane_convergence"]["methodology"],
    "BGP data-plane convergence profile identifies RFC 7747",
)
require(
    "RFC 8455" in profiles["profile"]["controller_control_plane_scale"]["methodology"],
    "controller profile identifies RFC 8455 terminology",
)
require(
    "RFC 9232" in profiles["profile"]["telemetry_overhead"]["methodology"],
    "telemetry profile identifies RFC 9232 framework",
)
isolation_profile = profiles["profile"]["routing_origin_isolation"]
require(
    isolation_profile["scenario"] == "single-direct-link-failure-with-explicit-route-withdrawal-and-restoration",
    "routing-origin isolation profile explicitly expects route withdrawal",
)
require(
    "no-transit" in isolation_profile["notes"].lower(),
    "routing-origin isolation profile does not claim transit failover",
)
route_security = profiles["profile"]["bgp_origin_and_leak_assurance"]
for standard in ("RFC 8212", "RFC 9234", "RFC 9582", "RFC 8893"):
    require(standard in route_security["methodology"], f"route security profile identifies {standard}")
require(
    "no-accept-of-invalid-origin" in route_security["acceptance_invariants"]
    and "no-accept-of-unauthorized-prefix" in route_security["acceptance_invariants"],
    "route-origin profile contains negative security invariants",
)
require(
    "complex-peer-uses-prefix-policy" in route_security["scenarios"],
    "route-origin profile avoids BGP roles for complex peer relationships",
)
require(
    "role-absent-compatibility-mode" in route_security["scenarios"],
    "route-origin profile distinguishes strict role negotiation from compatibility behavior",
)
scale_profile = profiles["profile"]["intent_compile_scaling"]
require(
    scale_profile["router_counts"] == [3, 10, 100, 1000],
    "intent compiler scaling baseline sizes",
)
require(
    scale_profile["stretch_router_counts"] == [5000, 10000],
    "intent compiler stretch sizes are explicitly separated",
)
require(
    scale_profile["minimum_repetitions"] == 30,
    "intent compiler scaling repetition count",
)
require(
    "compile_latency_p99_ns" in scale_profile["report"]
    and "canonical_plan_bytes" in scale_profile["report"]
    and "metamorphic_mutation_variants" in scale_profile["report"],
    "intent compiler scaling records latency and output growth",
)
determinism_profile = profiles["profile"]["intent_compile_determinism"]
require(
    determinism_profile["minimum_repetitions"] == 1000,
    "intent compiler determinism repetition count",
)
require(
    "reverse-loopback-pool-order" in determinism_profile["equivalent_input_mutations"],
    "loopback pool order is a metamorphic compiler input",
)
require(
    set(determinism_profile["acceptance_invariants"])
    == {
        "zero-canonical-digest-mismatches",
        "zero-unexpected-accepts",
        "zero-unexpected-rejects",
    },
    "compiler determinism acceptance invariants",
)

require(manifest_v2.get("$schema") == draft, "network test manifest v0.2 schema draft")
require(manifest_v2["properties"]["schema_version"]["const"] == "0.2", "network test manifest schema version")
require(
    set(manifest_v2["properties"]["test_kind"]["enum"])
    == {"functional", "fault_injection", "performance_benchmark", "security", "conformance"},
    "network test kind vocabulary",
)
pass_rules = [
    rule for rule in manifest_v2["allOf"]
    if rule.get("if", {}).get("properties", {}).get("result", {}).get("properties", {}).get("status", {}).get("const") == "PASS"
]
base_pass = next(
    rule for rule in pass_rules
    if "test_kind" not in rule.get("if", {}).get("properties", {})
    and "run_class" not in rule.get("if", {}).get("properties", {})
)
performance_pass = next(
    rule for rule in pass_rules
    if rule.get("if", {}).get("properties", {}).get("test_kind", {}).get("const") == "performance_benchmark"
)
require("traffic_generator" not in base_pass.get("then", {}).get("required", []), "functional PASS does not require a traffic generator")
require("calibration" not in base_pass.get("then", {}).get("required", []), "functional PASS does not require calibration")
require(
    set(performance_pass["then"]["required"]) >= {"traffic_generator", "calibration"},
    "performance PASS requires traffic generator and calibration",
)
require(
    performance_pass["then"]["properties"]["traffic_generator"]["properties"]["saturated"]["const"] is False,
    "performance PASS rejects a saturated generator",
)
require(
    performance_pass["then"]["properties"]["calibration"]["properties"]["valid"]["const"] is True,
    "performance PASS requires valid calibration",
)
require(fixture_v2["schema_version"] == "0.2", "v0.2 fixture schema version")
require(fixture_v2["test_kind"] == "fault_injection", "v0.2 fixture test kind")
require(fixture_v2["result"]["status"] == "NOT_RUN", "v0.2 fixture must remain NOT_RUN")
require("traffic_generator" not in fixture_v2 and "calibration" not in fixture_v2, "functional fixture need not contain benchmark-only evidence")
require(fixture_v2["timestamps"]["started_at"] is None and fixture_v2["timestamps"]["ended_at"] is None, "v0.2 NOT_RUN timestamps")
require(fixture_v2["evidence"]["raw_data_digest"] is None, "v0.2 NOT_RUN fixture has no raw evidence digest")

topology = (ROOT / "lab/three-router-frr/topology.clab.yml").read_text(encoding="utf-8")
require(topology.count("kind: frr") == 3, "three FRR nodes in lab topology")
require(
    topology.count("quay.io/frrouting/frr@sha256:f7d98e4faa24333c1fdb638f72678111de07a7aef90566132655dbadceca86c7") == 3,
    "FRR image pinned to explicit release tag",
)
for node in ("r1", "r2", "r3"):
    config = ROOT / f"lab/three-router-frr/configs/{node}.frr.conf"
    require(config.is_file(), f"{node} FRR startup config exists")
    config_text = config.read_text(encoding="utf-8")
    require(config_text.count("local-role peer strict-mode") == 2, f"{node} configures strict roles on each peer")
    require(
        len(re.findall(r"^route-map LUMINOUS-IMPORT-\d{3} permit 10$", config_text, re.MULTILINE)) == 2,
        f"{node} has two per-peer import permit entries",
    )
    require(
        len(re.findall(r"^route-map LUMINOUS-IMPORT-\d{3} deny 100$", config_text, re.MULTILINE)) == 2,
        f"{node} has two per-peer import deny entries",
    )
    require(
        len(re.findall(r"^ neighbor \S+ route-map LUMINOUS-IMPORT-\d{3} in$", config_text, re.MULTILINE)) == 2,
        f"{node} attaches two per-peer import route maps",
    )
    require(config_text.count("bgp as-path access-list LUMINOUS-AS-IN-") == 2, f"{node} binds each peer to an origin ASN filter")
    require(config_text.count("ip prefix-list LUMINOUS-OUT-") == 2, f"{node} exports only its own loopback to each peer")
    require(config_text.count("soft-reconfiguration inbound") == 2, f"{node} retains inbound updates for forced maximum-prefix accounting")
    require(config_text.count("maximum-prefix 1 force") == 2, f"{node} bounds all received prefixes, including filtered ones")
    require("LUMINOUS-FABRIC" not in config_text, f"{node} does not use a pool-wide prefix allowlist")
    require("no bgp ebgp-requires-policy" not in config_text, f"{node} does not disable eBGP policy safety")

print("PASS: v0.1/v0.2 manifest structure, test-kind gates, NOT_RUN fixtures and FRR lab topology")
