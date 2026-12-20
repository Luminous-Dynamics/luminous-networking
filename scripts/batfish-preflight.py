#!/usr/bin/env python3
"""Fail-closed Batfish snapshot preflight for qualified configuration formats.

This is static model analysis, not runtime verification or hardware
qualification. Batfish's supported-device index mentions FRR, but its
configuration-format guide does not document a standalone FRR snapshot
layout. This adapter keeps standalone FRR unqualified until a version-pinned
parser and modeled-behavior experiment is completed.
"""
from __future__ import annotations

import argparse
import json
import pathlib
import sys
from typing import Any

SUPPORTED_VENDORS = {
    "a10",
    "arista",
    "aws",
    "azure",
    "cisco",
    "checkpoint",
    "cumulus",
    "f5",
    "fortinet",
    "juniper",
    "paloalto",
    "sonic",
}


def json_records(frame: Any) -> list[dict[str, Any]]:
    """Convert a Batfish pandas frame to JSON-safe records."""
    try:
        text = frame.to_json(orient="records", date_format="iso")
        value = json.loads(text)
    except Exception as exc:
        raise RuntimeError(f"could not serialize Batfish answer frame: {exc}") from exc
    if not isinstance(value, list):
        raise RuntimeError("Batfish answer did not produce a record list")
    return value


def evaluate_preflight(
    parse_records: list[dict[str, Any]],
    issue_records: list[dict[str, Any]],
    bgp_compat_records: list[dict[str, Any]],
    bgp_status_records: list[dict[str, Any]],
    require_bgp: bool = True,
) -> dict[str, Any]:
    """Classify model preflight without inferring success from missing data."""
    reasons: list[str] = []

    if not parse_records:
        reasons.append("Batfish returned no configuration parse-status records")
    else:
        for record in parse_records:
            status = str(record.get("Status", "")).upper()
            if status != "PASSED":
                reasons.append(
                    f"configuration did not parse completely: "
                    f"{record.get('File_Name', record.get('Filename', '<unknown>'))}: "
                    f"{status or 'missing parse status'}"
                )

    if issue_records:
        reasons.append(
            f"Batfish reported {len(issue_records)} initialization issue(s); "
            "review warnings and parser/model limitations"
        )

    failed_bgp: list[str] = []
    if require_bgp:
        if not bgp_compat_records:
            reasons.append("Batfish returned no BGP session compatibility records")
        if not bgp_status_records:
            reasons.append("Batfish returned no BGP session status records")

        for record in bgp_compat_records:
            status = str(record.get("Configured_Status", "")).upper()
            if status not in {"UNIQUE_MATCH", "DYNAMIC_MATCH"}:
                failed_bgp.append(
                    f"{record.get('Node', '<unknown>')} -> "
                    f"{record.get('Remote_Node', '<unknown>')}: "
                    f"configuration status {status or 'missing'}"
                )

        for record in bgp_status_records:
            status = str(record.get("Established_Status", "")).upper()
            if status != "ESTABLISHED":
                failed_bgp.append(
                    f"{record.get('Node', '<unknown>')} -> "
                    f"{record.get('Remote_Node', '<unknown>')}: "
                    f"modeled status {status or 'missing'}"
                )

    if failed_bgp:
        return {
            "status": "FAIL",
            "reasons": failed_bgp + reasons,
        }
    if reasons:
        return {
            "status": "INCONCLUSIVE",
            "reasons": reasons,
        }
    return {
        "status": "PASS",
        "reasons": [],
    }


def validate_snapshot_layout(vendor: str, snapshot: pathlib.Path) -> list[str]:
    if vendor not in SUPPORTED_VENDORS:
        return [
            f"vendor format '{vendor}' is not in this adapter's qualified format allowlist; "
            "standalone FRR support requires an exact parser qualification"
        ]

    if not snapshot.is_dir():
        return [f"snapshot directory does not exist: {snapshot}"]

    if vendor == "sonic":
        sonic_root = snapshot / "sonic_configs"
        if not sonic_root.is_dir():
            return ["SONiC snapshots require a sonic_configs directory"]
        device_dirs = [path for path in sonic_root.iterdir() if path.is_dir()]
        if not device_dirs:
            return ["SONiC snapshot contains no device directories"]
        for device_dir in device_dirs:
            if not (device_dir / "config_db.json").is_file():
                return [f"SONiC device directory lacks config_db.json: {device_dir.name}"]
    elif vendor == "cumulus":
        config_root = snapshot / "configs"
        config_files = list(config_root.glob("*.cfg")) if config_root.is_dir() else []
        if not config_files:
            return ["Cumulus snapshots require concatenated per-device .cfg files under configs/"]
        for path in config_files:
            text = path.read_text(encoding="utf-8", errors="replace")
            if "frr version" not in text or "hostname " not in text:
                return [f"Cumulus config lacks hostname or FRR section marker: {path.name}"]
    else:
        config_root = snapshot / "configs"
        if not config_root.is_dir() or not any(path.is_file() for path in config_root.rglob("*")):
            return [f"{vendor} snapshot contains no device configuration files under configs/"]

    return []


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Run Batfish parser/model preflight on an explicitly supported network snapshot."
    )
    parser.add_argument("--snapshot", type=pathlib.Path, required=True)
    parser.add_argument("--vendor", required=True, choices=sorted(SUPPORTED_VENDORS))
    parser.add_argument("--host", default="localhost")
    parser.add_argument("--port", type=int, default=9996)
    parser.add_argument("--network", default="luminous-preflight")
    parser.add_argument("--snapshot-name", default="candidate")
    parser.add_argument("--output", type=pathlib.Path, default=pathlib.Path("batfish-preflight-report.json"))
    parser.add_argument("--skip-bgp", action="store_true", help="only run parser/model initialization checks")
    args = parser.parse_args()

    snapshot = args.snapshot.resolve()
    layout_errors = validate_snapshot_layout(args.vendor, snapshot)
    if layout_errors:
        report = {"status": "INCONCLUSIVE", "reasons": layout_errors, "vendor": args.vendor}
        args.output.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
        print(json.dumps(report, indent=2))
        return 2

    try:
        from pybatfish.client.session import Session
    except ImportError:
        report = {
            "status": "INCONCLUSIVE",
            "reasons": ["pybatfish is not installed; install requirements-batfish.txt"],
            "vendor": args.vendor,
        }
        args.output.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
        print(json.dumps(report, indent=2))
        return 2

    raw: dict[str, Any] = {}
    try:
        bf = Session(host=args.host, port=args.port)
        bf.set_network(args.network)
        bf.init_snapshot(str(snapshot), name=args.snapshot_name, overwrite=True)
        raw["file_parse_status"] = json_records(bf.q.fileParseStatus().answer().frame())
        raw["init_issues"] = json_records(bf.q.initIssues().answer().frame())
        raw["bgp_session_compatibility"] = (
            [] if args.skip_bgp else json_records(bf.q.bgpSessionCompatibility().answer().frame())
        )
        raw["bgp_session_status"] = (
            [] if args.skip_bgp else json_records(bf.q.bgpSessionStatus().answer().frame())
        )
    except Exception as exc:
        report = {
            "status": "INCONCLUSIVE",
            "reasons": [f"Batfish service or query failed: {type(exc).__name__}: {exc}"],
            "vendor": args.vendor,
            "snapshot": str(snapshot),
            "raw": raw,
        }
        args.output.write_text(json.dumps(report, indent=2, default=str) + "\n", encoding="utf-8")
        print(json.dumps(report, indent=2, default=str))
        return 2

    classification = evaluate_preflight(
        raw["file_parse_status"],
        raw["init_issues"],
        raw["bgp_session_compatibility"],
        raw["bgp_session_status"],
        require_bgp=not args.skip_bgp,
    )
    report = {
        **classification,
        "test_kind": "conformance",
        "run_class": "software_lab",
        "vendor": args.vendor,
        "network": args.network,
        "snapshot_name": args.snapshot_name,
        "snapshot": str(snapshot),
        "limitations": [
            "Static configuration/model preflight only; no live device was contacted.",
            "Batfish parser support does not prove hardware ASIC, firmware, driver, optics or physical link behavior.",
            "A PASS applies only to the model and questions executed, not to complete network correctness.",
            "Unsupported config syntax and any initialization warning remain INCONCLUSIVE.",
        ],
        "raw": raw,
    }
    args.output.write_text(json.dumps(report, indent=2, default=str) + "\n", encoding="utf-8")
    print(json.dumps(report, indent=2, default=str))
    return 0 if report["status"] == "PASS" else (1 if report["status"] == "FAIL" else 2)


if __name__ == "__main__":
    raise SystemExit(main())
