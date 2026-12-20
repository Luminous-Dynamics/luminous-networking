# BGP Route-Origin and Route-Leak Assurance

## Why the reserved pool is not enough

The initial FRR compiler reserves loopback address pools and emits a /32-constrained prefix list for those ranges. This limits the address space accepted by the policy, but it does not prove that a particular peer is authorized to originate a particular /32 inside the pool.

A peer could still claim another device's address within the pool. Address allocation, peer authorization, AS-path relationship, and cryptographic route-origin authorization are distinct properties.

## Standards-based control layers

### 1. Explicit eBGP import/export policy — RFC 8212

RFC 8212 defines default-reject behavior for eBGP sessions that do not have import or export policies. Luminous should preserve this fail-closed behavior and require explicit, independently checked policy on every eBGP session. A permissive route policy is not an acceptable compatibility fallback.

### 2. Relationship-aware leak prevention — RFC 9234

RFC 9234 defines the BGP Role capability negotiated in OPEN messages and the Only-to-Customer (OTC) path attribute. This can prevent and detect route leaks when peer relationships (provider, customer, peer, route-server roles) are accurately configured and supported by both endpoints.

Do not turn on a role or OTC policy from an assumption. The relationship must be represented in intent, negotiated/observed on the session, and tested against the exact FRR/NOS version and peer implementation. A mismatched role should fail closed.

### 3. RPKI route-origin authorization — RFC 9582 and RFC 8893

RFC 9582 defines the current Route Origin Authorization (ROA) profile. RFC 8893 explains RPKI origin validation on BGP export and the importance of the effective origin AS after path transformations.

RPKI is appropriate where the address holder and origin ASN can be represented in the RPKI system. Do not invent ROAs for private or special-use address space, and do not conflate a local reserved pool with an externally validated ROA.

### 4. Internal/private network route authorization

For private fabrics where RPKI does not apply, require:
- an authoritative address-allocation snapshot,
- per-peer exact prefix allowlists and maximum-prefix bounds,
- explicit route import/export policy,
- route provenance/owner binding in the control plane,
- rejection of unauthorized /32s even when they are within the same aggregate pool,
- independent observation of the installed RIB and FIB/forwarding state.

The compiler currently emits pool-bounded prefixes. It does **not** yet generate peer-specific origin authorization or RPKI validation configuration.

## Next implementation boundary

The intent model needs an explicit peer relationship and route-authorization declaration. The capability inventory must report whether the exact device/NOS/firmware supports each required mechanism. Compilation must refuse to claim protection when the platform lacks the required feature.

A verifier should compare:
1. intended origins and peer relationships,
2. generated import/export policy,
3. negotiated BGP roles and observed received routes,
4. RPKI validation state where applicable,
5. installed RIB/FIB and independent active probes.

A route leak is not disproved by a successful BGP session or an advertised prefix list. It is disproved by seeded negative route propagation tests and independent observation of what was actually accepted and installed.

## Benchmark campaign

See `profile.bgp_origin_and_leak_assurance` in `benchmarks/profiles.toml`. It includes missing import/export policy, valid/invalid/not-found ROA, wrong origin, unauthorized prefix, role mismatch and OTC leak scenarios. Acceptance is based on zero unexpected route accepts and explicit negative controls, not on a successful configuration render alone.
