# Three-router FRR software lab

This is the first deterministic routing lab for Luminous Networking. It is a **software lab**, not hardware qualification.

## Topology

Three FRR 10.7.1 nodes form an eBGP triangle:

- R1: AS 65001, loopback 192.0.2.1/32
- R2: AS 65002, loopback 192.0.2.2/32
- R3: AS 65003, loopback 192.0.2.3/32

Point-to-point addressing:
- R1–R2: 10.0.12.1/30 ↔ 10.0.12.2/30
- R2–R3: 10.0.23.1/30 ↔ 10.0.23.2/30
- R3–R1: 10.0.31.2/30 ↔ 10.0.31.1/30

These are valid /30 host addresses (network and broadcast addresses are not assigned). Each router has two directly connected eBGP peers and advertises its loopback. Explicit inbound and outbound prefix lists restrict routing to the three fabric loopbacks; the lab does not disable FRR's eBGP policy safeguard. A single inter-router link failure should leave an alternate path through the third router.

Containerlab's native FRR node kind is used. Require Containerlab 0.80 or newer and Docker with permission to create containers and network links. The image uses the versioned FRR 10.7.1 containerlab tag. A real test run must also record the resolved OCI image digest; a version tag alone is not an immutable content identifier.

## Commands

From the repository root:

    ./scripts/lab-up.sh
    python3 scripts/lab-smoke.py
    ./scripts/lab-fault-link.sh r1 eth1
    ./scripts/lab-down.sh

The fault script interrupts R1's R1-R2 link, checks that the remaining peer relationships and R2 loopback reachability survive through R3, and restores the link on exit.

## Evidence and limits

The smoke script checks BGP adjacency state, kernel route lookup and optional exact next-hop expectations. The R1/eth1 fault profile asserts that R1 reaches R2 through R3 (next hop 10.0.31.2) while the direct link is down, and that the direct next hop returns after restoration. It does not measure forwarding throughput, wire latency, packet loss under load, physical link behavior, power, thermal behavior or hardware failover.

A successful run proves only the tested software topology under the recorded image, configuration and host environment. It is not a hardware benchmark, standards certification or production availability claim.

Use the benchmark run manifest schema at schemas/benchmark-run-manifest-v0.1.schema.json. Populate raw evidence and image digests before assigning PASS. The supplied example fixture is explicitly NOT_RUN.
