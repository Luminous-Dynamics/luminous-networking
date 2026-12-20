# Reference Architecture

## Layer model

    Operator / Fleet UX
            |
    Network intent and policy API
            |
    Authority, identity and consent
            |
    Typed intent compiler + capability negotiation
            |
    Staged change executor / local agent
            |
    Platform adapters
       |       |       |
     Linux    FRR    SONiC / OpenConfig / P4Runtime
       |       |       |
    Kernel / NIC / ASIC / switch fabric
            |
    Observation and telemetry
            |
    Independent verification + evidence receipt

Symthaea may analyse, predict and recommend. Mycelix may supply identity, authority and provenance services. Neither becomes the source of physical truth or an implicit authorization bypass.

## Control plane versus data plane

The data plane must remain useful without the fleet controller. An established configuration remains active during controller loss. New changes require local authority and policy; expired or unreachable central authorization does not imply permission to mutate.

The network controller is not a mandatory forwarding dependency.

## Core components

| Component | Responsibility | Trust requirement |
|---|---|---|
| Intent API | Desired connectivity, segmentation and QoS | Typed input; no direct device commands |
| Authority service | Authenticate actor and scope permission | Explicit grants, expiry and revocation |
| Capability model | Describe device/NOS feature support | Evidence-backed per-platform declarations |
| Compiler | Map intent to concrete configuration plan | Deterministic output; explain unsupported requirements |
| Change executor | Canary, stage, apply and rollback | Bounded blast radius and idempotent steps |
| Local agent | Execute permitted local actions | Least privilege; safe when isolated |
| Adapters | FRR, Linux, SONiC, gNMI, P4Runtime | Versioned interface and conformance tests |
| Observer | Collect state, counters and events | Timestamp/source/calibration metadata |
| Verifier | Compare intent with observed state | Independent read path where possible |
| Evidence builder | Bind actions and measurements into receipts | Content digests and provenance |

## Integration boundaries

- luminous-platform: host lifecycle, NixOS integration, machine contracts and platform composition.
- luminous-edge: NixOS meta-flake that composes validated modules.
- luminous-networking: routing, switching, network policy, adapters, telemetry and network qualification.
- xenia-peer / xenia-wire: secure remote session and application-layer communication; not replacements for IP, Ethernet or physical networking.
- mycelix: optional identity, authority, provenance and governance integrations.
- symthaea: analysis and optimization recommendations, never self-authorization.

Avoid circular dependencies. Networking must remain independently buildable and operable.

## Hardware strategy

Use merchant silicon and established carrier platforms first. Maintain a compatibility tuple:

    {board, ASIC/NIC, firmware, NOS, driver, SDK, protocol features, thermal profile}

A feature is not considered supported merely because it exists in a generic API. Record target-specific coverage.

## Architecture decision rules

1. Prefer standards-based interfaces when device implementations are testable.
2. Prefer mature protocol implementations over reimplementations.
3. Keep policy and control services restartable without disrupting packet forwarding.
4. Make state transitions explicit and idempotent.
5. Treat stale telemetry as stale, never as healthy.
6. Require explicit capability negotiation and reject unsupported critical requirements.
7. Keep the measurement harness separate from the DUT where feasible.


## Failure and lifecycle semantics

The Network Change Contract state machine is explicit: Draft → Validated → Authorized → Staged → Canary → RollingOut → Verifying → Committed. A failed active rollout may transition to RollingBack → RolledBack when a previously authorized rollback plan and known-good state remain available. Missing evidence blocks forward progress. Abort is available before rollout has begun. A terminal state cannot be reopened; a new mutation requires a new contract.

The pure transition guard does not perform cryptographic verification or persist events. The caller must bind each evidence item to the current contract and persist every accepted transition in an auditable log.


## Capability assurance

The `network-capability` crate performs exact-target capability resolution before device-specific compilation. Its evidence level is explicit (software lab, hardware-in-loop or physical deployment). A vendor claim cannot satisfy a required capability. The NCC adapter should only translate a Satisfied capability assessment into the capability list presented to the contract validator.


## Capability assessment is a deployment precondition

Before an NCC can validate, the caller supplies one capability assessment for every scoped device. Each assessment carries the exact hardware/software target tuple and evidence level. The contract's capability-assessment digest binds the set. Missing or uncertain capability records block validation; explicitly unsupported required functions invalidate it. The trusted collector remains responsible for hashing/canonicalizing the records and authenticating evidence provenance.


## Deterministic plan compiler (initial FRR target)

The `network-plan` crate accepts a typed routed-fabric intent, its Network Change Contract and the NCC validation context. It refuses to compile unless contract validation is `Valid`, the intent scope and declared payload digest match the contract, every scoped device has a satisfied exact-target capability assessment, and the topology passes address, interface and graph checks.

The first compiler target is FRRouting eBGP over an explicit point-to-point IPv4 fabric. It emits stable per-device configurations with explicit inbound and outbound prefix filters for fabric loopbacks. It does not configure or contact devices. Canonical plan bytes are deterministic and are hashed by the trusted evidence collector rather than by a duplicate in-crate SHA-256 implementation.

The compiler compares the intent's declared payload digest with the NCC digest but does not recompute it. The intent-ingestion boundary must hash canonical intent bytes and verify this binding before the plan can be considered by a later execution stage.


## Reserved loopback allocation and peer-specific policy

The FRR intent compiler requires explicit, non-overlapping reserved IPv4 loopback pools. Every router loopback must be a usable host address inside a pool, and pools cannot overlap point-to-point link subnets. Pools are an allocation constraint; they are not emitted as a shared allowlist and do not authenticate route origin.

Each router must have exactly one route-origin authorization binding its own loopback /32 and origin ASN. Each neighbor receives an import route-map that matches the neighbor's exact authorized /32 and expected AS_PATH origin ASN. Outbound policy permits only the local router's own /32. The compiler also emits an explicit BGP Role with strict negotiation and a one-prefix maximum per peer. The initial profile has no transit re-advertisement.

The NCC must explicitly require bgp, bgp-rfc8212-explicit-policy, bgp-rfc9234-role-otc, bgp-peer-specific-prefix-policy and bgp-ingress-max-prefix-force. Every capability must be Satisfied on every exact target. The trusted ingestion boundary must hash the complete canonical intent and authenticate authority/capability evidence; the compiler only compares supplied digests. RPKI validation is not implemented.

## Compiler benchmark protocol

The `scale-bench` executable times the actual pure compile plus canonical serialization for synthetic connected rings. It is software-only and does not claim data-plane performance. The profile separates 3–1,000 router baseline sizes from 5,000/10,000 stretch sizes, records full latency samples/output bytes/RSS, and requires byte-for-byte stability under equivalent input reorderings.


## Route-origin and relationship-aware leak controls

A reserved loopback pool is not origin authentication. The compiler's current pool prefix-list accepts /32s within the pool but does not prove which peer may originate each address. Production policy needs explicit per-peer origin authorization, and RPKI ROA validation only where the resource/ASN is eligible for a valid ROA.

The next design boundary is a typed peer relationship plus route authorization. Qualify RFC 8212 fail-closed import/export behavior, RFC 9234 BGP Roles/OTC when supported, and RFC 9582/8893 RPKI origin validation where applicable. Capability support must be exact-target and verified; an unsupported or unknown feature cannot be silently replaced with an unqualified policy.


### Bound raw inbound route volume

Each peer configuration also enables inbound soft-reconfiguration and a forced maximum-prefix of one. FRR's force mode counts rejected prefixes as well as accepted ones, preventing an inbound deny route-map from hiding a large route flood from the prefix-count limit. The cost is additional Adj-RIB-In memory. The compiler therefore requires a fifth exact-target capability, bgp-ingress-max-prefix-force, and the hardware-in-loop campaign must measure memory and verify the configured shutdown behavior.
