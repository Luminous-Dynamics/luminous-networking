#!/usr/bin/env python3
"""Standards-conformant validation of all versioned JSON Schemas and fixtures."""
from __future__ import annotations

import copy
import json
import pathlib
import sys
from typing import Any

from jsonschema import Draft202012Validator, FormatChecker

ROOT = pathlib.Path(__file__).resolve().parents[1]
FORMAT_CHECKER = FormatChecker()


def load_json(relative_path: str) -> Any:
    path = ROOT / relative_path
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        raise SystemExit(f"FAIL: cannot load {relative_path}: {exc}") from exc


def validate_schema(relative_path: str) -> Draft202012Validator:
    schema = load_json(relative_path)
    if schema.get("$schema") != "https://json-schema.org/draft/2020-12/schema":
        raise SystemExit(f"FAIL: {relative_path} does not declare Draft 2020-12")
    try:
        Draft202012Validator.check_schema(schema)
    except Exception as exc:  # jsonschema SchemaError provides rich details
        raise SystemExit(f"FAIL: invalid JSON Schema {relative_path}: {exc}") from exc
    return Draft202012Validator(schema, format_checker=FORMAT_CHECKER)


def validate_instance(
    validator: Draft202012Validator,
    instance: Any,
    label: str,
    should_pass: bool,
) -> None:
    errors = sorted(
        validator.iter_errors(instance),
        key=lambda error: (
            tuple(str(part) for part in error.absolute_path),
            error.message,
        ),
    )
    if should_pass and errors:
        summary = "\n".join(
            f"  at {list(error.absolute_path)}: {error.message}" for error in errors[:12]
        )
        raise SystemExit(f"FAIL: {label} should validate but did not:\n{summary}")
    if not should_pass and not errors:
        raise SystemExit(f"FAIL: {label} should have been rejected but validated")


def digest(character: str) -> str:
    return character * 64


def valid_ncc() -> dict[str, Any]:
    return {
        "contract_id": "ncc-schema-test-001",
        "schema_version": "0.1",
        "created_at": "2026-12-20T15:00:00Z",
        "issuer": {
            "principal_id": "operator-test",
            "key_id": "test-key-01",
        },
        "authority": {
            "grant_id": "grant-test-01",
            "scope_digest": digest("a"),
            "expires_at": "2026-12-20T16:00:00Z",
        },
        "scope": {
            "sites": ["site-a"],
            "devices": ["router-a", "router-b"],
            "services": ["test-service"],
        },
        "intent": {
            "intent_type": "route-policy-update",
            "payload_digest": digest("b"),
        },
        "preconditions": {
            "observed_state_digest": digest("c"),
            "required_capabilities": ["bgp", "graceful-restart"],
            "capability_assessment_digest": digest("d"),
        },
        "risk_bound": {
            "max_devices": 2,
            "max_sites": 1,
            "max_affected_services": 1,
        },
        "canary": {
            "device_ids": ["router-a"],
            "promotion_policy_digest": digest("e"),
        },
        "rollback": {
            "known_good_state_digest": digest("f"),
            "trigger_policy_digest": digest("1"),
        },
        "verification": {
            "required_invariants": ["no-route-leak", "service-reachable"],
            "observer_policy_digest": digest("2"),
        },
    }


def valid_functional_pass(template: dict[str, Any]) -> dict[str, Any]:
    instance = copy.deepcopy(template)
    instance["source"]["revision"] = "a" * 40
    instance["source"]["worktree_clean"] = True
    instance["target"]["image_digest"] = "sha256:" + "b" * 64
    instance["target"]["configuration_digest"] = digest("c")
    instance["measurement"]["raw_artifacts"] = ["artifacts/route-smoke.json"]
    instance["timestamps"]["created_at"] = "2026-12-20T15:00:00Z"
    instance["timestamps"]["started_at"] = "2026-12-20T15:00:01Z"
    instance["timestamps"]["ended_at"] = "2026-12-20T15:00:20Z"
    instance["result"] = {"status": "PASS", "reasons": []}
    instance["evidence"] = {
        "raw_data_digest": digest("d"),
        "analysis_digest": digest("e"),
        "receipt_digest": digest("f"),
    }
    return instance


def valid_performance_pass(functional: dict[str, Any]) -> dict[str, Any]:
    instance = copy.deepcopy(functional)
    instance["test_kind"] = "performance_benchmark"
    instance["traffic_generator"] = {
        "tool": "TRex",
        "version": "pinned-build",
        "build_digest": digest("1"),
        "host_id": "traffic-generator-01",
        "saturated": False,
    }
    instance["calibration"] = {
        "valid": True,
        "clock_sync": "synchronized",
        "clock_offset_ns": 100,
        "record_digest": digest("2"),
    }
    instance["measurement"].update(
        {
            "duration_seconds": 120,
            "samples": 1000,
            "tx_frames": 100000,
            "rx_frames": 100000,
            "goodput_bps": 1000000000,
            "p99_latency_ns": 5000,
        }
    )
    return instance


def main() -> int:
    ncc_validator = validate_schema("schemas/network-change-contract-v0.1.schema.json")
    legacy_validator = validate_schema("schemas/benchmark-run-manifest-v0.1.schema.json")
    manifest_validator = validate_schema("schemas/network-test-run-manifest-v0.2.schema.json")

    ncc_fixture = valid_ncc()
    validate_instance(ncc_validator, ncc_fixture, "valid NCC v0.1", True)

    bad_ncc = copy.deepcopy(ncc_fixture)
    del bad_ncc["preconditions"]["capability_assessment_digest"]
    validate_instance(ncc_validator, bad_ncc, "NCC without capability-assessment binding", False)

    bad_ncc = copy.deepcopy(ncc_fixture)
    bad_ncc["preconditions"]["capability_assessment_digest"] = "not-a-digest"
    validate_instance(ncc_validator, bad_ncc, "NCC with malformed capability-assessment digest", False)

    legacy_fixture = load_json(
        "tests/fixtures/benchmark-run-manifest-software-lab-not-run.json"
    )
    validate_instance(legacy_validator, legacy_fixture, "legacy benchmark v0.1 NOT_RUN fixture", True)

    functional_template = load_json(
        "tests/fixtures/network-test-run-manifest-fault-injection-not-run-v0.2.json"
    )
    validate_instance(
        manifest_validator,
        functional_template,
        "network test v0.2 fault-injection NOT_RUN fixture",
        True,
    )

    functional_pass = valid_functional_pass(functional_template)
    # Functional tests must not be forced to invent a traffic generator or
    # latency calibration record just to report an independently evidenced PASS.
    validate_instance(
        manifest_validator,
        functional_pass,
        "network test v0.2 functional PASS without benchmark-only fields",
        True,
    )

    bad_functional = copy.deepcopy(functional_pass)
    bad_functional["target"]["configuration_digest"] = None
    validate_instance(
        manifest_validator,
        bad_functional,
        "functional PASS without configuration digest",
        False,
    )

    bad_functional = copy.deepcopy(functional_pass)
    bad_functional["measurement"]["raw_artifacts"] = []
    validate_instance(
        manifest_validator,
        bad_functional,
        "functional PASS without raw artifacts",
        False,
    )

    performance_pass = valid_performance_pass(functional_pass)
    validate_instance(
        manifest_validator,
        performance_pass,
        "network test v0.2 calibrated performance PASS",
        True,
    )

    bad_performance = copy.deepcopy(performance_pass)
    bad_performance["traffic_generator"]["saturated"] = True
    validate_instance(
        manifest_validator,
        bad_performance,
        "performance PASS with saturated traffic generator",
        False,
    )

    bad_performance = copy.deepcopy(performance_pass)
    bad_performance["calibration"]["valid"] = False
    validate_instance(
        manifest_validator,
        bad_performance,
        "performance PASS with invalid calibration",
        False,
    )

    bad_performance = copy.deepcopy(performance_pass)
    bad_performance["target"]["image_digest"] = None
    validate_instance(
        manifest_validator,
        bad_performance,
        "software-lab performance PASS without immutable image digest",
        False,
    )

    print(
        "PASS: Draft 2020-12 schemas and 10 positive/negative NCC, functional, "
        "fault-injection and performance manifest cases"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
