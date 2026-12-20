#!/usr/bin/env python3
"""Software-lab smoke checks for the three-router FRR eBGP triangle."""
from __future__ import annotations

import argparse
import ipaddress
import json
import re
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


def parse_peer_expectations(raw: str) -> dict[str, int]:
    parsed: dict[str, int] = {}
    for item in raw.split(","):
        node, separator, value = item.partition("=")
        if not separator or node not in CONTAINERS:
            raise argparse.ArgumentTypeError("expected peers must look like r1=2,r2=2,r3=2")
        if node in parsed:
            raise argparse.ArgumentTypeError(f"duplicate peer expectation for {node}")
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


def parse_next_hops(raw: str) -> dict[tuple[str, str], str]:
    parsed: dict[tuple[str, str], str] = {}
    if not raw:
        return parsed
    for item in raw.split(","):
        left, separator, next_hop = item.partition("@")
        node, equals, prefix = left.partition("=")
        if not separator or not equals or node not in CONTAINERS or not next_hop:
            raise argparse.ArgumentTypeError(
                "next hops must look like r1=192.0.2.2@10.0.31.2"
            )
        key = (node, prefix)
        if key in parsed:
            raise argparse.ArgumentTypeError(f"duplicate next-hop expectation for {node}/{prefix}")
        if prefix not in LOOPBACKS.values():
            raise argparse.ArgumentTypeError(f"unknown destination loopback: {prefix}")
        try:
            ipaddress.IPv4Address(next_hop)
        except ipaddress.AddressValueError as exc:
            raise argparse.ArgumentTypeError(f"invalid IPv4 next hop: {next_hop}") from exc
        parsed[key] = next_hop
    return parsed


def extract_next_hop(route_output: str) -> str:
    match = re.search(r"\bvia\s+(\S+)", route_output)
    if match is None:
        raise ValueError(f"route has no via next hop: {route_output.strip()}")
    return match.group(1)


def parse_missing_routes(raw: str) -> set[tuple[str, str]]:
    parsed: set[tuple[str, str]] = set()
    if not raw:
        return parsed
    for item in raw.split(","):
        node, separator, prefix = item.partition("=")
        if not separator or node not in CONTAINERS:
            raise argparse.ArgumentTypeError(
                "missing routes must look like r1=192.0.2.2,r2=192.0.2.1"
            )
        if prefix not in LOOPBACKS.values() or prefix == LOOPBACKS[node]:
            raise argparse.ArgumentTypeError(f"invalid remote loopback for {node}: {prefix}")
        key = (node, prefix)
        if key in parsed:
            raise argparse.ArgumentTypeError(f"duplicate missing-route expectation: {node}/{prefix}")
        parsed.add(key)
    return parsed


def check_node(
    node: str,
    expected_peers: int,
    expected_next_hops: dict[tuple[str, str], str],
    expected_missing_routes: set[tuple[str, str]],
) -> dict[str, Any]:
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

    routes: dict[str, dict[str, str]] = {}
    for other, address in LOOPBACKS.items():
        if other == node:
            continue
        if (node, address) in expected_missing_routes:
            output = run(node, "ip", "route", "show", f"{address}/32").strip()
            if output:
                raise RuntimeError(
                    f"{node}: expected {address}/32 to be withdrawn, but route remains: {output}"
                )
            routes[address] = {"state": "withdrawn", "route": output}
            continue

        output = run(node, "ip", "route", "get", address).strip()
        match = re.search(r"\bvia\s+(\S+)", output)
        if match is None:
            raise RuntimeError(f"{node}: no routed path to {address}: {output}")
        observed_next_hop = match.group(1)
        expected = expected_next_hops.get((node, address))
        if expected is not None and observed_next_hop != expected:
            raise RuntimeError(
                f"{node}: route to {address} used next hop {observed_next_hop}, "
                f"expected {expected}; route: {output}"
            )
        routes[address] = {"state": "installed", "next_hop": observed_next_hop, "route": output}

    return {"node": node, "established_peers": peers, "remote_loopback_routes": routes}



def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--expected-peers",
        type=parse_peer_expectations,
        default=parse_peer_expectations("r1=2,r2=2,r3=2"),
        help="expected Established eBGP peers, e.g. r1=1,r2=1,r3=2",
    )
    parser.add_argument(
        "--expect-missing-route",
        type=parse_missing_routes,
        default=set(),
        help="assert exact /32 routes are withdrawn, e.g. r1=192.0.2.2,r2=192.0.2.1",
    )
    parser.add_argument(
        "--require-next-hop",
        type=parse_next_hops,
        default={},
        help="assert exact route next hops, e.g. r1=192.0.2.2@10.0.31.2",
    )
    args = parser.parse_args()
    try:
        report = [
            check_node(
                node,
                args.expected_peers[node],
                args.require_next_hop,
                args.expect_missing_route,
            )
            for node in ("r1", "r2", "r3")
        ]
    except (RuntimeError, OSError) as exc:
        print(f"FAIL: {exc}", file=sys.stderr)
        return 1
    print(
        json.dumps(
            {"status": "PASS", "class": "software_lab", "nodes": report},
            indent=2,
        )
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
