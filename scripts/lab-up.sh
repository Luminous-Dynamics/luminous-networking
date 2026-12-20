#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TOPOLOGY="$ROOT/lab/three-router-frr/topology.clab.yml"
command -v containerlab >/dev/null || { echo "containerlab is required (>= 0.80)" >&2; exit 127; }
command -v docker >/dev/null || { echo "docker is required" >&2; exit 127; }
containerlab deploy --topo "$TOPOLOGY"
