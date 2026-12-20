# Lab Runbook and Measurement Discipline

## Lab classes

- **simulation:** modeled behavior; no OS network stack or device execution.
- **software_lab:** containers, namespaces, virtual interfaces or emulated network operating systems.
- **hardware_in_loop:** software harness drives physical DUT ports or hardware forwarding platforms.
- **physical_deployment:** a deployed operational network with documented site, change window and safety controls.

Never compare a software-lab forwarding result directly to a hardware data-sheet rate.

## Three-router FRR lab

See lab/three-router-frr/README.md. The first scenario is a three-node eBGP triangle. It establishes direct peer adjacencies, loopback prefix advertisement and kernel route installation, safe withdrawal of routes whose only authorized origin peer is disconnected, and recovery after link restoration.

The scenario is intentionally small and inspectable. It is not yet a scale or performance benchmark.

## Evidence collection

A test runner should retain:
- source revision and worktree status,
- topology and configuration files plus SHA-256 digests,
- OCI image reference and resolved image digest,
- Containerlab and Docker versions,
- host kernel, CPU, NIC and network driver metadata,
- wall-clock and monotonic timestamps,
- pre-fault, during-fault and post-recovery route state,
- command output, exit codes and tool versions,
- explicit fault injection and restoration events.

A NOT_RUN result is appropriate until a real test completes.

## Failure injection rules

- Fault scripts use an allowlist of node/interface pairs.
- Always restore injected failure in a shell trap.
- Preserve raw output before deriving summary metrics.
- A failed restoration is a hard failure and must be surfaced.
- Do not inject faults into shared or production networks.
- The first triangle fault profile supports R1/eth1 only; other links must not be advertised as qualified until independently tested.

## Next lab extensions

1. Add traffic generation with TRex and record generator saturation.
2. Add deterministic tc netem delay, loss and reordering profiles.
3. Add route-policy negative controls and route-leak checks.
4. Add controller partition and reconciliation scenarios.
5. Add scale topologies only after the baseline harness is stable.


## Lab smoke harness unit tests

The Python lab checker has offline unit tests for peer-count parsing, duplicate rejection, next-hop syntax, malformed route output and FRR peer-state counting. These run in CI without Docker. They validate the harness logic, not the live topology.


Use the v0.2 manifest for new lab results. The FRR triangle is a functional/fault-injection test, not a performance benchmark, so its successful execution must not be forced to supply a traffic-generator or latency-calibration record. The sample fixture remains NOT_RUN until an actual lab run is captured.


## Evidence collection

The opt-in collector is `scripts/collect-lab-run.py`. It requires an explicit `--execute` flag, Docker and Containerlab. It refuses to proceed if a lab with the same Containerlab name already exists, deploys only the named FRR triangle, runs baseline and R1/eth1 direct-origin route-withdrawal/recovery checks, and attempts cleanup in a `finally` path.

Example from a clean checkout:

    python3 scripts/collect-lab-run.py --execute

The collector writes under `artifacts/lab-runs/<run-id>/`:
- command stdout/stderr and exit codes,
- exact Git revision and worktree status,
- resolved OCI image digest,
- topology/configuration/profile digests,
- raw-data digest, analysis digest and canonical receipt digest,
- a v0.2 fault-injection manifest.

The receipt is an unkeyed SHA-256 integrity digest, not a digital signature or proof that a source device told the truth. A trusted evidence collector must independently verify the provenance of image metadata and raw outputs. The collector does not measure throughput, latency, power or physical hardware behavior.


## Addressing correction

The original draft used 10.0.23.3 and 10.0.31.3 as endpoint addresses on /30s. Both are broadcast addresses for their respective subnets. The topology and startup configurations now use valid hosts:
- R2–R3: 10.0.23.1 and 10.0.23.2
- R3–R1: 10.0.31.2 and 10.0.31.1

The lab configurations now use explicit prefix lists for permitted fabric loopbacks rather than disabling FRR's eBGP policy safeguard. The route-withdrawal smoke test asserts that direct-origin routes disappear while the peer is disconnected and return after restoration. This correction is software/configuration validation only; live convergence remains NOT RUN until the container lab is executed.


## Route-origin lab profile

The initial FRR triangle is a direct-origin-only profile: each router exports only its own loopback /32 to each neighbor, and accepts only that neighbor's exact loopback /32 with the expected origin ASN. BGP Roles are explicitly configured as Peer/Peer with strict negotiation, relying on FRR's RFC 9234 OTC procedures where the peer supports them.

Because this profile intentionally forbids transit re-advertisement, its single-link fault test checks withdrawal of the two routes dependent on the failed direct session, not alternate-path forwarding through the third router. A future provider/customer transit profile must define explicit relationships and route-propagation policy before failover-through-transit can be claimed.
