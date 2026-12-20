# BGP Route-Origin and Route-Leak Assurance

## Current compiler behavior

The network-plan compiler has an initial direct-origin eBGP profile. It requires:
- one route-origin authorization per router;
- an exact match between the authorized /32, the router's declared loopback, and its origin ASN;
- explicit local BGP roles at both ends of each link;
- complementary role pairs only: Provider/Customer, RouteServer/RouteServerClient, or Peer/Peer;
- all mandatory security capability identifiers to be explicitly named in the Network Change Contract and satisfied for every exact-target device.

For every peer, the generated FRR configuration:
- imports only that peer's authorized loopback /32;
- matches the received AS_PATH against the authorized origin ASN at the rightmost end;
- explicitly denies any route that does not match both conditions;
- exports only the local router's own loopback /32 to that peer;
- applies a one-prefix maximum to the peer;
- configures the local BGP role in strict mode.

The first three-router software profile uses Peer/Peer relationships. This is direct-origin-only: a router cannot re-advertise a route learned from another peer. When a direct peer fails, its authorized /32 route is withdrawn; the route is not forwarded through the third node. Transit failover is a separate future profile.

## Standards and controls

### RFC 8212 — explicit eBGP policy

The compiler emits per-peer inbound and outbound policy rather than disabling FRR's default eBGP policy safeguard. An import route-map must match both the exact peer-authorized prefix and the expected origin ASN. A missing or nonmatching route-map has no permit path.

### RFC 9234 — BGP Roles and OTC

The compiler represents the local role at each endpoint and configures strict role negotiation. FRR documents that its BGP Role capability is negotiated in OPEN messages, mismatched roles can reject a session, and OTC processing is automatically applied based on the configured role. Actual role negotiation and OTC propagation still require an executed test against the pinned FRR 10.7.1 image and a compatible peer. The generated configuration and passing Rust tests do not establish live protocol behavior. <Cite refs={["turn160996search0","turn160996search3"]}/>

Roles must not be assigned to complex per-prefix relationships. Those require explicit per-prefix import/export policy and do not receive the same in-band mutual role check.

### RPKI — RFC 9582 and RFC 8893

RPKI origin validation is not implemented by this compiler. ROAs must only be used where the address resource and origin ASN are legitimately represented in the RPKI system. Never invent ROAs for private or special-use address space. The sample uses 192.0.2.0/24 documentation addresses and carries no ROA claim. <Cite refs={["turn945302search0","turn973286search6"]}/>

## Required capability identifiers

Every NCC must explicitly require the following capabilities, and every scoped device must provide current, authenticated exact-target evidence:
- bgp
- bgp-rfc8212-explicit-policy
- bgp-rfc9234-role-otc
- bgp-peer-specific-prefix-policy
- bgp-ingress-max-prefix-force
- bgp-ingress-max-prefix-force

The compiler refuses to proceed if the NCC omits any of these identifiers or any device assessment is not Satisfied. CI uses synthetic SoftwareLab assessments only. A real deployment must qualify the exact hardware/NOS/FRR/kernel/driver tuple and authenticate the evidence.

## Trust limits and remaining work

The compiler compares declared payload digests; it does not recompute canonical intent bytes or authenticate signatures. A trusted ingestion boundary must hash the complete intent, including route origins, roles and reserved pools, verify its binding to the NCC, and authenticate the capability and authority receipts.

An AS_PATH match is a protocol policy check, not a cryptographic proof of route origin. A peer that controls its own routing process may be able to manipulate path attributes subject to session checks and protocol behavior. RPKI, authenticated control-plane identity, or a stronger attestation mechanism may be needed for a higher assurance tier.

The following are not yet proven:
1. FRR 10.7.1 parses and accepts every generated route-map, AS-path and role command.
2. Strict peer-role negotiation completes on the live lab.
3. OTC attributes are attached, validated and propagated exactly as expected.
4. Unauthorized prefixes and origin ASNs are rejected in received routes and absent from installed RIB/FIB state.
5. The expected route withdrawals and restorations occur under the live fault test.
6. Any RPKI validation is active or qualified.

The current lab is a software-lab route-withdrawal test, not transit failover or hardware qualification. The benchmark campaign remains adversarial: seed unauthorized /32s inside the pool, wrong origin ASNs, missing policy, role mismatches, OTC leaks and invalid/not-found ROA state where eligible. A PASS requires independent observation of actual received and installed routes, not merely a successful configuration render.


## Inbound max-prefix accounting

The compiler emits inbound soft-reconfiguration plus a forced maximum-prefix of one on each peer. FRR's force option counts all received prefixes, including those rejected by inbound policy; it requires inbound soft-reconfiguration and retains received updates in memory. This closes a gap where a peer could send a large number of filtered prefixes without reaching an accepted-prefix-only limit, but introduces a measurable Adj-RIB-In memory cost. The hardware-in-loop campaign must measure that cost and test maximum-prefix shutdown behavior. See the FRR 10.7 BGP documentation: https://docs.frrouting.org/en/stable-10.7/bgp.html


## Native parser correction

The first native FRR parser attempt rejected the initial `ip as-path access-list` spelling. FRR 10.7 documents the correct command as `bgp as-path access-list WORD permit|deny LINE`. The compiler and all three startup configurations now use that BGP command form. This is why parser validation is kept as a separate CI gate rather than assuming that plausible-looking configuration text is valid FRR syntax. See https://docs.frrouting.org/en/stable-10.7/bgp.html
