# Compatibility Matrix

**Status:** inventory template. No platform below is currently qualified by this repository.

| Platform / interface | Intended use | Evidence required | Current status |
|---|---|---|---|
| Linux kernel networking | Edge routing and host datapath | Kernel, NIC, driver, offload matrix and reproducible packet tests | Candidate; unqualified |
| nftables | Stateful filtering and NAT | Kernel/userspace versions, ruleset semantics, load and failover tests | Candidate; unqualified |
| FRRouting | BGP, OSPF, IS-IS, EVPN and routing control | Exact release, protocol feature matrix and convergence tests | Candidate; unqualified |
| WireGuard | Secure routed tunnels | Kernel/userspace implementation, crypto throughput and failure tests | Candidate; unqualified |
| AF_XDP | High-performance userspace packet path | NIC/driver/queue mode, zero-copy support and loss/latency tests | Candidate; per-device |
| DPDK | Userspace datapath and traffic generation | NIC PMD, firmware, NUMA and CPU-pinning tests | Candidate; per-device |
| SONiC / SAI | Data-centre switching | Exact whitebox, ASIC, SAI, NOS release and feature coverage | Candidate; per-platform |
| OpenConfig gNMI | Configuration and streaming telemetry | Model path coverage, subscription semantics and write/read behavior | Candidate; per-device |
| P4 / P4Runtime | Programmable forwarding | Target architecture, compiler, pipeline and conformance tests | Candidate; hardware-dependent |

## Required row fields before qualification

Record vendor, model, board revision, ASIC/NIC, bootloader, firmware, NOS, kernel, driver, SDK, SAI and P4 runtime versions as applicable, supported and unsupported features, topology, traffic generator, calibration, raw measurements, source revision, evidence receipt, errata and recovery limitations.

A feature marked candidate is not a product commitment. A feature must not be advertised as supported based solely on upstream source code or a generic API.


## Exact-target qualification

A capability matrix row is qualified only for the exact tuple recorded by `network-capability`: platform ID, vendor/model, board revision, forwarding silicon, firmware, NOS/version, kernel, driver, SDK and SAI. Optional versions are exact values, not wildcards.

Vendor documentation and generic API exposure are `Advertised`, not `Verified`. Software-lab evidence is lower assurance than hardware-in-loop evidence; neither automatically qualifies a physical deployment. Missing, stale, mismatched or duplicate records produce INCONCLUSIVE. Known unsupported capabilities block a plan.
