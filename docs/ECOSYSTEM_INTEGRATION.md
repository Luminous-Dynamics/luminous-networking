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


## Batfish format-support discrepancy (pybatfish 0.36.0 documentation, checked 2026-12-20)

Batfish's current documentation is inconsistent at the support-list versus input-format level:
- The supported-device index explicitly lists Free-Range Routing (FRR).
- The vendor-format guide's enumerated configuration formats omits standalone FRR. It does document `frr.conf` as one component of Cumulus snapshots and includes `frr.conf` among the supported SONiC snapshot files.

This is not enough evidence to declare all standalone FRR configurations unsupported, nor enough to claim the exact FRR 10.7.1 Containerlab configuration is modeled correctly. The adapter therefore keeps standalone FRR **unqualified** until a parser experiment is run against a pinned Batfish service version. The experiment must retain snapshot initialization issues, parse status, modeled BGP session rows and raw answer artifacts. Only complete parsing and all expected model assertions may earn PASS.

Sources:
- Supported-device index: https://batfish.readthedocs.io/en/latest/supported_devices.html
- Input-format guide: https://batfish.readthedocs.io/en/latest/formats.html

A Batfish PASS remains limited to the static configuration/model questions actually executed. It is not runtime verification, physical hardware qualification or proof of ASIC/driver behavior.


## Loopback pool does not authenticate origin

The current FRR compiler uses an explicitly reserved loopback pool and a /32-constrained prefix list. This bounds the address space that the policy will accept/advertise, but any peer allowed to send a /32 from that pool could still claim another device's loopback. A pool is not RPKI and is not a cryptographic identity.

Production qualification must bind the pool to a trusted address allocation/source-of-truth record, constrain peer import/export behavior, and test seeded route-leak and unauthorized-origin cases. Use RPKI origin validation where its data and deployment model are applicable; do not label the pool filter itself as origin authentication.


## Route-origin assurance standards

The next compiler/security iteration should use:
- RFC 8212 for default-reject eBGP import/export policy without explicit policy.
- RFC 9234 for negotiated BGP roles and the OTC attribute to prevent/detect relationship-based route leaks.
- RFC 9582 for the current ROA profile.
- RFC 8893 for RPKI origin validation on BGP export, including the effective origin AS.

RPKI applies only where the address resource and origin ASN have valid RPKI authorization. Private/internal address plans need authoritative address allocation and exact per-peer route authorization instead; a prefix pool is not a ROA or proof of origin.

See ROUTE_ORIGIN_AND_LEAK_ASSURANCE.md for scope and acceptance tests.


### RFC 9234 role applicability

Do not apply BGP Roles to every adjacency. RFC 9234 roles represent normal provider/customer, peer and route-server relationships; they MUST NOT be configured for complex per-prefix relationships. The route policy compiler needs an explicit relationship type. Complex relationships require per-prefix policy and separate evidence. OTC procedures are specified for IPv4/IPv6 unicast by default; other AFI/SAFI must not inherit them silently.
