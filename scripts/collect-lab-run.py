#!/usr/bin/env python3
"""Opt-in FRR triangle lab runner and v0.2 evidence manifest collector.

This script deploys only the named Containerlab topology in this repository.
It refuses to proceed when a lab with the same container name is already
running, and it attempts to destroy only the lab it deployed. It does not
configure physical switches, routers, host routes or production networks.
"""
from __future__ import annotations

import argparse
import copy
import hashlib
import json
import pathlib
import platform
import shutil
import subprocess
import sys
import time
import uuid
from datetime import datetime, timezone
from typing import Any

IMAGE_REF = "quay.io/frrouting/frr@sha256:f7d98e4faa24333c1fdb638f72678111de07a7aef90566132655dbadceca86c7"
REPOSITORY_URL = "https://github.com/Luminous-Dynamics/luminous-networking"
TOPOLOGY_NAME = "three-router-ebgp-triangle"
PROFILE_NAME = "routing_origin_isolation"


def utc_now() -> str:
    return datetime.now(timezone.utc).isoformat(timespec="milliseconds").replace("+00:00", "Z")


def sha256_bytes(value: bytes) -> str:
    return hashlib.sha256(value).hexdigest()


def canonical_digest(value: Any) -> str:
    encoded = json.dumps(
        value,
        sort_keys=True,
        separators=(",", ":"),
        ensure_ascii=False,
    ).encode("utf-8")
    return sha256_bytes(encoded)


def digest_files(root: pathlib.Path, files: list[pathlib.Path]) -> str:
    """Hash a stable sequence of relative paths and file-content digests."""
    digest = hashlib.sha256()
    for path in sorted(files, key=lambda item: item.relative_to(root).as_posix()):
        relative = path.relative_to(root).as_posix()
        content_digest = sha256_bytes(path.read_bytes())
        digest.update(relative.encode("utf-8"))
        digest.update(b"\0")
        digest.update(content_digest.encode("ascii"))
        digest.update(b"\0")
    return digest.hexdigest()


def aggregate_artifact_digest(run_dir: pathlib.Path, artifact_paths: list[str]) -> str:
    digest = hashlib.sha256()
    for relative in sorted(artifact_paths):
        path = run_dir / relative
        if not path.is_file():
            raise FileNotFoundError(f"raw artifact is missing: {relative}")
        digest.update(relative.encode("utf-8"))
        digest.update(b"\0")
        digest.update(sha256_bytes(path.read_bytes()).encode("ascii"))
        digest.update(b"\0")
    return digest.hexdigest()


def compute_receipt_digest(manifest: dict[str, Any]) -> str:
    """Hash canonical manifest fields while excluding the receipt's own digest."""
    snapshot = copy.deepcopy(manifest)
    snapshot["evidence"]["receipt_digest"] = None
    return canonical_digest(snapshot)


def resolve_oci_digest(image_ref: str, repo_digests: list[str]) -> str | None:
    """Resolve an image's immutable digest only for the exact repository name."""
    image_name = image_ref.split("@", 1)[0]
    last_slash = image_name.rfind("/")
    last_colon = image_name.rfind(":")
    if last_colon > last_slash:
        image_name = image_name[:last_colon]

    for entry in repo_digests:
        repository, separator, digest = entry.partition("@")
        if separator and repository == image_name:
            algorithm, colon, value = digest.partition(":")
            if algorithm == "sha256" and colon and len(value) == 64:
                if all(character in "0123456789abcdefABCDEF" for character in value):
                    return digest
    return None


def write_json(path: pathlib.Path, value: Any) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def record_command(
    repo_root: pathlib.Path,
    artifact_dir: pathlib.Path,
    artifact_name: str,
    command: list[str],
    timeout_seconds: int = 300,
) -> dict[str, Any]:
    started = time.monotonic_ns()
    try:
        completed = subprocess.run(
            command,
            cwd=repo_root,
            check=False,
            capture_output=True,
            text=True,
            timeout=timeout_seconds,
        )
        result = {
            "command": command,
            "exit_code": completed.returncode,
            "stdout": completed.stdout,
            "stderr": completed.stderr,
            "duration_ns": time.monotonic_ns() - started,
        }
    except subprocess.TimeoutExpired as exc:
        result = {
            "command": command,
            "exit_code": 124,
            "stdout": exc.stdout.decode() if isinstance(exc.stdout, bytes) else (exc.stdout or ""),
            "stderr": exc.stderr.decode() if isinstance(exc.stderr, bytes) else (exc.stderr or ""),
            "error": f"command timed out after {timeout_seconds} seconds",
            "duration_ns": time.monotonic_ns() - started,
        }
    except OSError as exc:
        result = {
            "command": command,
            "exit_code": 127,
            "stdout": "",
            "stderr": str(exc),
            "error": "command could not be started",
            "duration_ns": time.monotonic_ns() - started,
        }

    write_json(artifact_dir / f"{artifact_name}.json", result)
    return result


def command_output(result: dict[str, Any]) -> str:
    return str(result.get("stdout", "")).strip()


def parse_repo_digests(result: dict[str, Any]) -> list[str]:
    try:
        parsed = json.loads(command_output(result))
    except json.JSONDecodeError:
        return []
    if isinstance(parsed, list):
        return [value for value in parsed if isinstance(value, str)]
    return []


def main() -> int:
    parser = argparse.ArgumentParser(
        description="Execute the isolated FRR triangle software lab and produce a v0.2 evidence manifest."
    )
    parser.add_argument(
        "--execute",
        action="store_true",
        help="required explicit opt-in to deploy, fault-inject and destroy this named Containerlab topology",
    )
    parser.add_argument(
        "--repo-root",
        type=pathlib.Path,
        default=pathlib.Path(__file__).resolve().parents[1],
    )
    parser.add_argument(
        "--output-root",
        type=pathlib.Path,
        default=pathlib.Path("artifacts/lab-runs"),
        help="output directory relative to repo root unless absolute",
    )
    args = parser.parse_args()

    if not args.execute:
        parser.error("deployment is opt-in; pass --execute to run the isolated FRR lab")

    root = args.repo_root.resolve()
    output_root = args.output_root
    if not output_root.is_absolute():
        output_root = root / output_root
    output_root = output_root.resolve()

    required_commands = ["docker", "containerlab", "git", "python3"]
    missing = [name for name in required_commands if shutil.which(name) is None]
    if missing:
        print(
            "NOT RUN: missing required commands: " + ", ".join(missing),
            file=sys.stderr,
        )
        return 2

    topology_path = root / "lab/three-router-frr/topology.clab.yml"
    config_paths = [
        root / "lab/three-router-frr/configs/r1.frr.conf",
        root / "lab/three-router-frr/configs/r2.frr.conf",
        root / "lab/three-router-frr/configs/r3.frr.conf",
    ]
    profile_path = root / "benchmarks/profiles.toml"
    required_files = [topology_path, profile_path, *config_paths]
    absent = [str(path.relative_to(root)) for path in required_files if not path.is_file()]
    if absent:
        print("NOT RUN: required lab files are missing: " + ", ".join(absent), file=sys.stderr)
        return 2

    # Do not destroy or silently adopt an existing lab with the same name.
    existing = subprocess.run(
        ["docker", "ps", "--filter", "name=clab-lns-frr-triangle", "--format", "{{.Names}}"],
        cwd=root,
        check=False,
        capture_output=True,
        text=True,
    )
    if existing.returncode != 0:
        print("NOT RUN: could not inspect Docker containers safely", file=sys.stderr)
        return 2
    if existing.stdout.strip():
        print(
            "NOT RUN: an FRR triangle lab container already exists; inspect it and clean it up manually before retrying.",
            file=sys.stderr,
        )
        return 2

    run_id = datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ") + "-" + uuid.uuid4().hex[:8]
    run_dir = output_root / run_id
    artifact_dir = run_dir / "raw"
    artifact_dir.mkdir(parents=True, exist_ok=False)

    artifact_paths: list[str] = []
    command_results: dict[str, dict[str, Any]] = {}
    started_at = utc_now()
    deployment_attempted = False
    try:
        commands = [
            ("git_revision", ["git", "rev-parse", "HEAD"]),
            ("git_status", ["git", "status", "--porcelain", "--untracked-files=all"]),
            ("kernel", ["uname", "-a"]),
            ("containerlab_version", ["containerlab", "version"]),
            ("docker_version", ["docker", "version", "--format", "{{json .}}"]),
        ]
        for name, command in commands:
            result = record_command(root, artifact_dir, name, command)
            command_results[name] = result
            artifact_paths.append(f"raw/{name}.json")

        deployment_attempted = True
        deploy = record_command(
            root, artifact_dir, "deploy",
            ["./scripts/lab-up.sh"], timeout_seconds=900
        )
        command_results["deploy"] = deploy
        artifact_paths.append("raw/deploy.json")
        deployed = deploy["exit_code"] == 0

        if deployed:
            image_result = record_command(
                root, artifact_dir, "image_inspect",
                ["docker", "image", "inspect", IMAGE_REF, "--format", "{{json .RepoDigests}}"],
            )
            command_results["image_inspect"] = image_result
            artifact_paths.append("raw/image_inspect.json")

            baseline = record_command(
                root, artifact_dir, "baseline_smoke",
                ["python3", "scripts/lab-smoke.py"], timeout_seconds=180
            )
            command_results["baseline_smoke"] = baseline
            artifact_paths.append("raw/baseline_smoke.json")

            if baseline["exit_code"] == 0:
                fault = record_command(
                    root, artifact_dir, "fault_recovery",
                    ["./scripts/lab-fault-link.sh", "r1", "eth1"], timeout_seconds=240
                )
            else:
                fault = {
                    "command": ["./scripts/lab-fault-link.sh", "r1", "eth1"],
                    "exit_code": None,
                    "stdout": "",
                    "stderr": "skipped because baseline smoke failed",
                    "skipped": True,
                }
            command_results["fault_recovery"] = fault
            write_json(artifact_dir / "fault_recovery.json", fault)
            artifact_paths.append("raw/fault_recovery.json")

            version_result = record_command(
                root, artifact_dir, "frr_version",
                ["docker", "exec", "clab-lns-frr-triangle-r1", "vtysh", "-c", "show version"],
            )
            command_results["frr_version"] = version_result
            artifact_paths.append("raw/frr_version.json")
    finally:
        if deployment_attempted:
            cleanup = record_command(
                root, artifact_dir, "cleanup",
                ["./scripts/lab-down.sh"], timeout_seconds=300
            )
            command_results["cleanup"] = cleanup
            artifact_paths.append("raw/cleanup.json")

    ended_at = utc_now()
    revision = command_output(command_results["git_revision"])
    revision = revision if len(revision) in (40, 64) else None
    git_status = command_output(command_results["git_status"])
    worktree_clean = git_status == ""
    repo_digests = parse_repo_digests(command_results["image_inspect"]) if "image_inspect" in command_results else []
    image_digest = resolve_oci_digest(IMAGE_REF, repo_digests)

    topology_digest = sha256_bytes(topology_path.read_bytes())
    configuration_digest = digest_files(root, [topology_path, *config_paths])
    profile_digest = sha256_bytes(profile_path.read_bytes())

    baseline_exit = command_results.get("baseline_smoke", {}).get("exit_code")
    fault_exit = command_results.get("fault_recovery", {}).get("exit_code")
    deploy_exit = command_results.get("deploy", {}).get("exit_code")
    cleanup_exit = command_results.get("cleanup", {}).get("exit_code")

    failures: list[str] = []
    if deploy_exit != 0:
        failures.append("Containerlab deployment failed")
    if baseline_exit is not None and baseline_exit != 0:
        failures.append("baseline FRR adjacency/route smoke test failed")
    if fault_exit is not None and fault_exit != 0:
        failures.append("R1/eth1 fault-injection and route-withdrawal/recovery test failed")
    if cleanup_exit is not None and cleanup_exit != 0:
        failures.append("Containerlab cleanup failed")

    evidence_gaps: list[str] = []
    if not revision:
        evidence_gaps.append("exact Git revision could not be established")
    if not worktree_clean:
        evidence_gaps.append("working tree was not clean at test start")
    if image_digest is None:
        evidence_gaps.append("immutable OCI image digest could not be resolved")

    all_tests_passed = (
        deployed
        and deploy_exit == 0
        and baseline_exit == 0
        and fault_exit == 0
        and cleanup_exit == 0
    )

    if failures:
        status = "FAIL"
        reasons = failures + evidence_gaps
    elif all_tests_passed and not evidence_gaps:
        status = "PASS"
        reasons = []
    else:
        status = "INCONCLUSIVE"
        reasons = evidence_gaps or ["the full test sequence did not complete"]

    metrics = [
        {"name": "deploy_exit_code", "value": deploy_exit if deploy_exit is not None else -1, "unit": "exit_code"},
        {"name": "baseline_smoke_exit_code", "value": baseline_exit if baseline_exit is not None else -1, "unit": "exit_code"},
        {"name": "fault_recovery_exit_code", "value": fault_exit if fault_exit is not None else -1, "unit": "exit_code"},
        {"name": "cleanup_exit_code", "value": cleanup_exit if cleanup_exit is not None else -1, "unit": "exit_code"},
    ]
    analysis = {
        "run_id": run_id,
        "status": status,
        "reasons": reasons,
        "command_exit_codes": {
            name: result.get("exit_code") for name, result in command_results.items()
        },
        "image_digest": image_digest,
        "topology_digest": topology_digest,
        "configuration_digest": configuration_digest,
    }
    write_json(run_dir / "analysis.json", analysis)

    raw_data_digest = aggregate_artifact_digest(run_dir, artifact_paths) if artifact_paths else None
    analysis_digest = sha256_bytes((run_dir / "analysis.json").read_bytes())
    manifest = {
        "schema_version": "0.2",
        "run_id": run_id,
        "test_kind": "fault_injection",
        "run_class": "software_lab",
        "source": {
            "repository": REPOSITORY_URL,
            "revision": revision,
            "worktree_clean": worktree_clean,
        },
        "target": {
            "dut_id": "containerlab-lns-frr-triangle",
            "vendor": None,
            "model": "FRRouting container nodes",
            "hardware_revision": None,
            "asic_or_nic": None,
            "firmware_version": None,
            "firmware_digest": None,
            "nos_version": "FRR 10.7.1",
            "kernel_version": platform.release(),
            "driver_version": None,
            "image_ref": IMAGE_REF,
            "image_digest": image_digest,
            "configuration_digest": configuration_digest,
        },
        "topology": {
            "name": TOPOLOGY_NAME,
            "digest": topology_digest,
            "link_profile": "R1-R2 direct-link interruption; two dependent /32 routes withdrawn; direct-origin routes restored; no transit claim",
        },
        "profile": {
            "name": PROFILE_NAME,
            "digest": profile_digest,
        },
        "measurement": {
            "duration_seconds": None,
            "samples": None,
            "tx_frames": None,
            "rx_frames": None,
            "goodput_bps": None,
            "loss_ppm": None,
            "p50_latency_ns": None,
            "p99_latency_ns": None,
            "p999_latency_ns": None,
            "watts": None,
            "metrics": metrics,
            "raw_artifacts": artifact_paths,
        },
        "timestamps": {
            "created_at": started_at,
            "started_at": started_at,
            "ended_at": ended_at,
        },
        "result": {
            "status": status,
            "reasons": reasons,
        },
        "evidence": {
            "raw_data_digest": raw_data_digest,
            "analysis_digest": analysis_digest,
            "receipt_digest": None,
        },
    }
    manifest["evidence"]["receipt_digest"] = compute_receipt_digest(manifest)
    write_json(run_dir / "network-test-run-manifest-v0.2.json", manifest)

    print(json.dumps({
        "run_id": run_id,
        "status": status,
        "manifest": str((run_dir / "network-test-run-manifest-v0.2.json").relative_to(root))
        if run_dir.is_relative_to(root) else str(run_dir / "network-test-run-manifest-v0.2.json"),
        "image_digest": image_digest,
        "reasons": reasons,
    }, indent=2))

    return 0 if status == "PASS" else (1 if status == "FAIL" else 2)


if __name__ == "__main__":
    raise SystemExit(main())
