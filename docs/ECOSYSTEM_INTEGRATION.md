# Ecosystem Integration Strategy

Luminous Networking should compose mature open and commercial systems. Our core should own the change contract, authority boundary, capability declarations, evidence envelope and lifecycle gates—not duplicate every network tool.

## NetBox — inventory and intended topology

NetBox is an open-source infrastructure resource model covering network inventory, sites, devices, connections and IPAM, exposed through REST/GraphQL APIs and plugins.

**Use it for:** sites, racks, device inventory, interfaces, circuits, IP prefixes, VLANs, VRFs, tenancy and intended cabling.

**Do not treat it as:** live network truth, a routing controller, a packet monitor or an authorization oracle.

A proposed NCC should reference a versioned NetBox snapshot or export digest. Actual network state must be observed separately so drift can be detected rather than overwritten by assumption.

## Batfish — pre-deployment static network analysis

Batfish analyzes network-device configuration to model routing and packet behavior, and can answer reachability, security and compliance questions without direct device access. Its published supported-device list includes FRR and SONiC.

**Use it for:** pre-change reachability, ACL/security policy checks, route analysis, forwarding equivalence and configuration regression questions where the required syntax is supported.

**Limit:** model coverage is not universal; a successful static analysis does not prove a physical ASIC, optics, driver, firmware, cabling or real traffic path behaves correctly. Unsupported syntax, unmodeled hardware behavior or incomplete input must yield INCONCLUSIVE for the relevant claim.

## FRRouting — routing protocol execution

Use FRR as the initial edge and lab routing implementation. Preserve its native protocol configuration and operational interfaces; let Luminous compile a constrained plan and independently observe the route state.

## SONiC / SAI — switching execution

Use supported SONiC/SAI platforms for whitebox switching. Qualification must be keyed to the exact board, ASIC, SDK, SAI, NOS image and feature set. Generic SONiC support does not prove a specific ASIC feature works.

## OpenConfig — standardized management interfaces

Use gNMI for model-based configuration and streaming telemetry; use gNOI for supported device operations; use gRIBI only where the target implements the required forwarding integration. Record model-path and operation coverage by device and version.

## P4Runtime — specialized programmable data planes

P4Runtime is an API for controlling P4-defined data planes. It is useful for target-specific programmable switching/NIC work; it is not a universal management API for ordinary merchant-silicon switches.

## Containerlab and TRex — reproducible experimentation

Containerlab provides repeatable virtual network topologies, including a first-class FRR node kind. TRex is a candidate DPDK-based stateful/stateless traffic generator. A generator's saturation and timestamp limitations must be measured and captured in the run manifest.

## Luminous-owned layer

The intended differentiator is to connect these systems through one auditable lifecycle:

Inventory snapshot → Intent → Independent authority → Capability-aware compile → Batfish preflight → Canary deployment → Runtime observations → Independent probes → Evidence receipt → Controlled reconciliation.

Each upstream tool retains its domain role. Luminous owns the contract and the evidence chain that connects them.


## Batfish format support boundary (verified against pybatfish 0.36.0 docs, 2026-12-20)

Batfish's documented device formats include Cumulus Linux and SONiC but do **not** list standalone FRRouting as a vendor format. Cumulus snapshots concatenate hostname, /etc/network/interfaces, /etc/cumulus/ports.conf and /etc/frr/frr.conf into one config file per device. SONiC snapshots use sonic_configs/<device>/config_db.json and may include frr.conf, resolv.conf and snmp.yml.

Therefore the current plain FRR Containerlab node configs must not be sent to Batfish and reported as analyzed unless a parser experiment confirms support. The new adapter rejects a vendor value of frr and returns INCONCLUSIVE for unsupported formats, partial parse results, any initialization issue, missing BGP model rows or failed service queries. Use it with an explicitly supported Cumulus or SONiC snapshot.

A Batfish PASS is limited to the static configuration/model questions actually executed. It is not runtime verification, physical hardware qualification or proof of ASIC/driver behavior.
