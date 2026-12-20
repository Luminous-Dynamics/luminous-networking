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

topology = (ROOT / "lab/three-router-frr/topology.clab.yml").read_text(encoding="utf-8")
require(topology.count("kind: frr") == 3, "three FRR nodes in lab topology")
require(
    topology.count("quay.io/frrouting/frr:containerlab-10.7.1") == 3,
    "FRR image pinned to explicit release tag",
)
for node in ("r1", "r2", "r3"):
    config = ROOT / f"lab/three-router-frr/configs/{node}.frr.conf"
    require(config.is_file(), f"{node} FRR startup config exists")

print("PASS: JSON/TOML schema structure, NOT_RUN fixture and FRR lab topology")
