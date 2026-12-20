#!/usr/bin/env python3
"""Software-lab smoke checks for the three-router FRR eBGP triangle."""
from __future__ import annotations
import argparse
import json
import subprocess
import sys
from typing import Any

CONTAINERS = {
    "r1": "clab-lns-frr-triangle-r1",
    "r2": "clab-lns-frr-triangle-r2",
    "r3": "clab-lns-frr-triangle-r3",
}
LOOPBACKS = {"r1": "192.0.2.1", "r2": "192.0.2.2", "r3": "192.0.2.3"}


def run(node: str, *command: str) -> str:
    result = subprocess.run(
        ["docker", "exec", CONTAINERS[node], *command],
        check=False,
        capture_output=True,
        text=True,
    )
    if result.returncode != 0:
        raise RuntimeError(
            f"{node}: command failed ({result.returncode}): {' '.join(command)}\n"
            f"{result.stderr.strip()}"
        )
    return result.stdout


def established_peers(value: Any) -> int:
    if isinstance(value, dict):
        count = 1 if value.get("state") == "Established" and "remoteAs" in value else 0
        return count + sum(established_peers(child) for child in value.values())
    if isinstance(value, list):
        return sum(established_peers(child) for child in value)
    return 0


def check_node(node: str, expected_peers: int) -> dict[str, Any]:
    raw = run(node, "vtysh", "-c", "show bgp ipv4 unicast summary json")
    try:
        summary = json.loads(raw)
    except json.JSONDecodeError as exc:
        raise RuntimeError(f"{node}: FRR returned invalid summary JSON: {exc}") from exc

    peers = established_peers(summary)
    if peers != expected_peers:
        raise RuntimeError(
            f"{node}: expected {expected_peers} Established peers, observed {peers}"
        )

    routes = {}
    for other, address in LOOPBACKS.items():
        if other == node:
            continue
        output = run(node, "ip", "route", "get", address)
        if " via " not in output:
            raise RuntimeError(f"{node}: no routed path to {address}: {output.strip()}")
        routes[address] = output.strip()
    return {"node": node, "established_peers": peers, "remote_loopback_routes": routes}


def parse_expectations(raw: str) -> dict[str, int]:
    parsed: dict[str, int] = {}
    for item in raw.split(","):
        node, separator, value = item.partition("=")
        if not separator or node not in CONTAINERS:
            raise argparse.ArgumentTypeError("expected peers must look like r1=2,r2=2,r3=2")
        try:
            count = int(value)
        except ValueError as exc:
            raise argparse.ArgumentTypeError("peer counts must be integers") from exc
        if count < 0 or count > 2:
            raise argparse.ArgumentTypeError("peer counts must be between 0 and 2")
        parsed[node] = count
    if set(parsed) != set(CONTAINERS):
        raise argparse.ArgumentTypeError("provide peer counts for r1, r2 and r3")
    return parsed


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--expected-peers",
        type=parse_expectations,
        default=parse_expectations("r1=2,r2=2,r3=2"),
        help="expected Established eBGP peers, e.g. r1=1,r2=1,r3=2",
    )
    args = parser.parse_args()
    try:
        report = [check_node(node, args.expected_peers[node]) for node in ("r1", "r2", "r3")]
    except (RuntimeError, OSError) as exc:
        print(f"FAIL: {exc}", file=sys.stderr)
        return 1
    print(json.dumps({"status": "PASS", "class": "software_lab", "nodes": report}, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
