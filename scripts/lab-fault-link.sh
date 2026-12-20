#!/usr/bin/env bash
set -euo pipefail
if [[ $# -ne 2 || "$1:$2" != "r1:eth1" ]]; then
  echo "usage: $0 r1 eth1 (the only initially supported failover case)" >&2
  exit 2
fi
NODE="$1"
IFACE="$2"
CONTAINER="clab-lns-frr-triangle-$NODE"
command -v docker >/dev/null || { echo "docker is required" >&2; exit 127; }
restore() {
  docker exec "$CONTAINER" ip link set dev "$IFACE" up >/dev/null 2>&1 || true
}
trap restore EXIT INT TERM
docker exec "$CONTAINER" ip link set dev "$IFACE" down
echo "Injected link failure: $NODE/$IFACE"
sleep 8
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
python3 "$ROOT/scripts/lab-smoke.py" \
  --expected-peers r1=1,r2=1,r3=2 \
  --require-next-hop r1=192.0.2.2@10.0.31.2,r2=192.0.2.1@10.0.23.2
restore
trap - EXIT INT TERM
sleep 8
python3 "$ROOT/scripts/lab-smoke.py" \
  --require-next-hop r1=192.0.2.2@10.0.12.2,r2=192.0.2.1@10.0.12.1
echo "PASS: alternate next hops observed during fault and direct paths restored"
