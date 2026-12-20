// SPDX-License-Identifier: AGPL-3.0-or-later
//! Pure, deterministic network-intent compiler for the initial FRR target.
//!
//! The compiler validates the Network Change Contract and consumes its
//! per-device capability assessments before rendering configuration. It
//! never contacts devices, writes files, changes routes or applies plans.
//!
//! Intent and evidence digests are compared to the contract but not recomputed
//! here. A trusted evidence adapter must hash canonical bytes and authenticate
//! receipts before a later execution stage accepts this plan.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt;
use std::net::Ipv4Addr;

use network_capability::{AssessmentOutcome, FindingOutcome, TargetIdentity};
use network_contract::{
    validate, NetworkChangeContract, ValidationContext, ValidationReport, ValidationStatus,
};

const REQUIRED_COMPILER_SECURITY_CAPABILITIES: [&str; 5] = [
    "bgp",
    "bgp-rfc8212-explicit-policy",
    "bgp-rfc9234-role-otc",
    "bgp-peer-specific-prefix-policy",
    "bgp-ingress-max-prefix-force",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkIntent {
    pub intent_id: String,
    pub intent_type: String,
    pub payload_digest: String,
    pub site_ids: Vec<String>,
    pub service_ids: Vec<String>,
    /// Address pools reserved exclusively for routed-fabric loopback /32s.
    pub loopback_pools: Vec<LoopbackPool>,
    /// Per-device origin authority. v0.2 permits exactly each router's own /32.
    pub route_origins: Vec<RouteOriginAuthorization>,
    pub routers: Vec<RouterIntent>,
    pub links: Vec<LinkIntent>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouterIntent {
    pub device_id: String,
    pub site_id: String,
    pub hostname: String,
    pub autonomous_system: u32,
    pub router_id: Ipv4Addr,
    pub loopback: Ipv4Addr,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkEndpoint {
    pub device_id: String,
    pub interface: String,
    pub address: Ipv4Addr,
    pub prefix_len: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoopbackPool {
    pub network: Ipv4Addr,
    pub prefix_len: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BgpRole {
    Provider,
    Customer,
    RouteServer,
    RouteServerClient,
    Peer,
}

impl BgpRole {
    fn as_frr(self) -> &'static str {
        match self {
            Self::Provider => "provider",
            Self::Customer => "customer",
            Self::RouteServer => "rs-server",
            Self::RouteServerClient => "rs-client",
            Self::Peer => "peer",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouteOriginAuthorization {
    pub device_id: String,
    pub prefix: Ipv4Addr,
    pub prefix_len: u8,
    pub origin_asn: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkIntent {
    pub a: LinkEndpoint,
    pub b: LinkEndpoint,
    pub a_role: BgpRole,
    pub b_role: BgpRole,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DevicePlan {
    pub device_id: String,
    pub site_id: String,
    pub hostname: String,
    pub target: TargetIdentity,
    pub nos: String,
    pub configuration: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledPlan {
    pub plan_version: String,
    pub intent_id: String,
    pub intent_type: String,
    pub intent_digest: String,
    pub capability_assessment_digest: String,
    pub devices: Vec<DevicePlan>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompileError {
    ContractRejected {
        status: ValidationStatus,
        findings: Vec<String>,
    },
    IntentInvalid(String),
    TopologyInvalid(String),
    CapabilityUnavailable(String),
}

impl fmt::Display for CompileError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ContractRejected { status, findings } => write!(
                formatter,
                "network change contract rejected ({status:?}): {}",
                findings.join("; ")
            ),
            Self::IntentInvalid(reason) => write!(formatter, "network intent invalid: {reason}"),
            Self::TopologyInvalid(reason) => {
                write!(formatter, "network topology invalid: {reason}")
            }
            Self::CapabilityUnavailable(reason) => {
                write!(formatter, "required capability unavailable: {reason}")
            }
        }
    }
}

impl std::error::Error for CompileError {}

#[derive(Debug, Clone)]
struct PeerPort {
    interface: String,
    local_address: Ipv4Addr,
    prefix_len: u8,
    peer_device_id: String,
    peer_address: Ipv4Addr,
    peer_asn: u32,
    local_role: BgpRole,
    peer_origin_prefix: Ipv4Addr,
    peer_origin_asn: u32,
}

fn nonempty(value: &str) -> bool {
    !value.trim().is_empty()
}

fn valid_sha256_hex(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn same_set(left: &[String], right: &[String]) -> bool {
    let left_set: BTreeSet<&str> = left.iter().map(String::as_str).collect();
    let right_set: BTreeSet<&str> = right.iter().map(String::as_str).collect();
    left_set.len() == left.len() && right_set.len() == right.len() && left_set == right_set
}

fn validate_identifiers(
    intent: &NetworkIntent,
    contract: &NetworkChangeContract,
) -> Result<(), CompileError> {
    if !nonempty(&intent.intent_id) || intent.intent_id.len() > 128 {
        return Err(CompileError::IntentInvalid(
            "intent_id must be non-empty and at most 128 bytes".into(),
        ));
    }
    if intent.intent_type != contract.intent.intent_type {
        return Err(CompileError::IntentInvalid(
            "intent_type does not match the authorized contract".into(),
        ));
    }
    if !valid_sha256_hex(&intent.payload_digest) {
        return Err(CompileError::IntentInvalid(
            "payload_digest is not a 64-character SHA-256 hex value".into(),
        ));
    }
    if intent.payload_digest != contract.intent.payload_digest {
        return Err(CompileError::IntentInvalid(
            "payload_digest does not match the authorized contract".into(),
        ));
    }
    if !same_set(&intent.site_ids, &contract.scope.sites) {
        return Err(CompileError::IntentInvalid(
            "intent site set does not match the authorized scope".into(),
        ));
    }
    if !same_set(&intent.service_ids, &contract.scope.services) {
        return Err(CompileError::IntentInvalid(
            "intent service set does not match the authorized scope".into(),
        ));
    }

    let device_ids: Vec<String> = intent
        .routers
        .iter()
        .map(|router| router.device_id.clone())
        .collect();
    if !same_set(&device_ids, &contract.scope.devices) {
        return Err(CompileError::IntentInvalid(
            "intent device set does not match the authorized scope".into(),
        ));
    }
    if intent.routers.len() < 2 {
        return Err(CompileError::IntentInvalid(
            "at least two routers are required".into(),
        ));
    }
    if intent.links.is_empty() {
        return Err(CompileError::IntentInvalid(
            "at least one point-to-point link is required".into(),
        ));
    }
    Ok(())
}

fn validate_origin_authorizations(
    intent: &NetworkIntent,
) -> Result<BTreeMap<String, RouteOriginAuthorization>, CompileError> {
    let routers: BTreeMap<&str, &RouterIntent> = intent
        .routers
        .iter()
        .map(|router| (router.device_id.as_str(), router))
        .collect();
    let mut authorizations = BTreeMap::new();

    for authorization in &intent.route_origins {
        let Some(router) = routers.get(authorization.device_id.as_str()) else {
            return Err(CompileError::IntentInvalid(format!(
                "route-origin authorization references out-of-scope device {}",
                authorization.device_id
            )));
        };
        if authorization.prefix_len != 32
            || authorization.prefix != router.loopback
            || authorization.origin_asn != router.autonomous_system
            || !valid_unicast(authorization.prefix)
        {
            return Err(CompileError::IntentInvalid(format!(
                "route-origin authorization for {} must exactly bind its loopback /32 and origin ASN",
                authorization.device_id
            )));
        }
        if authorizations
            .insert(authorization.device_id.clone(), authorization.clone())
            .is_some()
        {
            return Err(CompileError::IntentInvalid(format!(
                "duplicate route-origin authorization for {}",
                authorization.device_id
            )));
        }
    }

    if authorizations.len() != intent.routers.len() {
        return Err(CompileError::IntentInvalid(
            "every router must have exactly one route-origin authorization".into(),
        ));
    }
    Ok(authorizations)
}

fn roles_form_valid_pair(a: BgpRole, b: BgpRole) -> bool {
    matches!(
        (a, b),
        (BgpRole::Provider, BgpRole::Customer)
            | (BgpRole::Customer, BgpRole::Provider)
            | (BgpRole::RouteServer, BgpRole::RouteServerClient)
            | (BgpRole::RouteServerClient, BgpRole::RouteServer)
            | (BgpRole::Peer, BgpRole::Peer)
    )
}

fn valid_hostname(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 63
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        && value
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphanumeric)
        && value
            .as_bytes()
            .last()
            .is_some_and(u8::is_ascii_alphanumeric)
}

fn valid_interface_name(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 15
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
        && value != "lo"
}

fn valid_unicast(address: Ipv4Addr) -> bool {
    !address.is_unspecified()
        && !address.is_multicast()
        && !address.is_loopback()
        && !address.is_link_local()
        && !address.is_broadcast()
}

fn network_address(address: Ipv4Addr, prefix_len: u8) -> u32 {
    let mask = u32::MAX << (32 - u32::from(prefix_len));
    u32::from(address) & mask
}

fn subnet_range(endpoint: &LinkEndpoint) -> (u32, u32) {
    let start = network_address(endpoint.address, endpoint.prefix_len);
    let size = 1u32 << (32 - u32::from(endpoint.prefix_len));
    (start, start + size - 1)
}

fn validate_loopback_pools(pools: &[LoopbackPool]) -> Result<Vec<(u32, u32)>, CompileError> {
    if pools.is_empty() {
        return Err(CompileError::IntentInvalid(
            "at least one reserved loopback pool is required".into(),
        ));
    }

    let mut ranges = Vec::with_capacity(pools.len());
    for pool in pools {
        if !(16..=30).contains(&pool.prefix_len) {
            return Err(CompileError::IntentInvalid(format!(
                "loopback pool {} must use a prefix length between /16 and /30",
                pool.network
            )));
        }
        if !valid_unicast(pool.network)
            || network_address(pool.network, pool.prefix_len) != u32::from(pool.network)
        {
            return Err(CompileError::IntentInvalid(format!(
                "loopback pool {} is not a valid aligned IPv4 network",
                pool.network
            )));
        }
        let size = 1u32 << (32 - u32::from(pool.prefix_len));
        let start = u32::from(pool.network);
        ranges.push((start, start + size - 1));
    }

    ranges.sort_unstable();
    if ranges.windows(2).any(|pair| pair[1].0 <= pair[0].1) {
        return Err(CompileError::IntentInvalid(
            "loopback allocation pools overlap".into(),
        ));
    }
    Ok(ranges)
}

fn address_in_sorted_ranges(ranges: &[(u32, u32)], address: u32) -> bool {
    let index = ranges.partition_point(|(_, end)| *end < address);
    ranges
        .get(index)
        .is_some_and(|(start, end)| *start <= address && address <= *end)
}

fn usable_address_in_sorted_ranges(ranges: &[(u32, u32)], address: u32) -> bool {
    let index = ranges.partition_point(|(_, end)| *end < address);
    ranges
        .get(index)
        .is_some_and(|(start, end)| *start < address && address < *end)
}

fn sorted_ranges_overlap(left: &[(u32, u32)], right: &[(u32, u32)]) -> bool {
    let (mut left_index, mut right_index) = (0, 0);
    while left_index < left.len() && right_index < right.len() {
        let left_range = left[left_index];
        let right_range = right[right_index];
        if left_range.0 <= right_range.1 && right_range.0 <= left_range.1 {
            return true;
        }
        if left_range.1 < right_range.1 {
            left_index += 1;
        } else {
            right_index += 1;
        }
    }
    false
}

fn validate_endpoint(endpoint: &LinkEndpoint) -> Result<(), CompileError> {
    if !nonempty(&endpoint.device_id) {
        return Err(CompileError::TopologyInvalid(
            "link endpoint device_id is empty".into(),
        ));
    }
    if !valid_interface_name(&endpoint.interface) {
        return Err(CompileError::TopologyInvalid(format!(
            "invalid or reserved interface name: {}",
            endpoint.interface
        )));
    }
    if !matches!(endpoint.prefix_len, 30 | 31) {
        return Err(CompileError::TopologyInvalid(format!(
            "link {} on {} must use a /30 or /31 point-to-point prefix",
            endpoint.interface, endpoint.device_id
        )));
    }
    if !valid_unicast(endpoint.address) {
        return Err(CompileError::TopologyInvalid(format!(
            "link address {} is not a permitted unicast address",
            endpoint.address
        )));
    }
    if endpoint.prefix_len == 30 {
        let host_bits = u32::from(endpoint.address) & 0b11;
        if host_bits == 0 || host_bits == 3 {
            return Err(CompileError::TopologyInvalid(format!(
                "link address {} is the network or broadcast address of its /30",
                endpoint.address
            )));
        }
    }
    Ok(())
}

fn validate_topology(
    intent: &NetworkIntent,
    route_origins: &BTreeMap<String, RouteOriginAuthorization>,
) -> Result<BTreeMap<String, Vec<PeerPort>>, CompileError> {
    let loopback_pool_ranges = validate_loopback_pools(&intent.loopback_pools)?;
    let mut routers = BTreeMap::new();
    let mut hostnames = BTreeSet::new();
    let mut asns = BTreeSet::new();
    let mut router_ids = BTreeSet::new();
    let mut loopbacks = BTreeSet::new();

    for router in &intent.routers {
        if !nonempty(&router.device_id) || !nonempty(&router.site_id) {
            return Err(CompileError::IntentInvalid(
                "router device_id and site_id must be non-empty".into(),
            ));
        }
        if !valid_hostname(&router.hostname) {
            return Err(CompileError::IntentInvalid(format!(
                "invalid hostname: {}",
                router.hostname
            )));
        }
        if router.autonomous_system == 0 {
            return Err(CompileError::IntentInvalid(format!(
                "router {} has reserved ASN 0",
                router.device_id
            )));
        }
        if !valid_unicast(router.router_id) || !valid_unicast(router.loopback) {
            return Err(CompileError::IntentInvalid(format!(
                "router {} has an invalid router-id or loopback",
                router.device_id
            )));
        }
        if !hostnames.insert(router.hostname.as_str()) {
            return Err(CompileError::IntentInvalid(format!(
                "duplicate hostname: {}",
                router.hostname
            )));
        }
        if !asns.insert(router.autonomous_system) {
            return Err(CompileError::IntentInvalid(format!(
                "initial eBGP compiler requires unique ASNs; duplicate ASN {}",
                router.autonomous_system
            )));
        }
        if !router_ids.insert(router.router_id) {
            return Err(CompileError::IntentInvalid(format!(
                "duplicate BGP router-id: {}",
                router.router_id
            )));
        }
        if !loopbacks.insert(router.loopback) {
            return Err(CompileError::IntentInvalid(format!(
                "duplicate loopback address: {}",
                router.loopback
            )));
        }
        if routers.insert(router.device_id.as_str(), router).is_some() {
            return Err(CompileError::IntentInvalid(format!(
                "duplicate device_id: {}",
                router.device_id
            )));
        }
    }

    let allowed_sites: BTreeSet<&str> = intent.site_ids.iter().map(String::as_str).collect();
    if intent
        .routers
        .iter()
        .any(|router| !allowed_sites.contains(router.site_id.as_str()))
    {
        return Err(CompileError::IntentInvalid(
            "router references a site outside the intent site set".into(),
        ));
    }

    let mut interfaces = BTreeSet::new();
    let mut addresses = BTreeSet::new();
    let mut subnet_ranges: Vec<(u32, u32)> = Vec::new();
    let mut adjacency: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    let mut peer_ports: BTreeMap<String, Vec<PeerPort>> = BTreeMap::new();
    let mut seen_links = BTreeSet::new();

    for link in &intent.links {
        validate_endpoint(&link.a)?;
        validate_endpoint(&link.b)?;
        if link.a.device_id == link.b.device_id {
            return Err(CompileError::TopologyInvalid(
                "a link cannot connect a router to itself".into(),
            ));
        }
        if !routers.contains_key(link.a.device_id.as_str())
            || !routers.contains_key(link.b.device_id.as_str())
        {
            return Err(CompileError::TopologyInvalid(
                "link references a device outside the intent".into(),
            ));
        }
        if link.a.prefix_len != link.b.prefix_len {
            return Err(CompileError::TopologyInvalid(
                "point-to-point endpoints must use the same prefix length".into(),
            ));
        }
        if link.a.address == link.b.address {
            return Err(CompileError::TopologyInvalid(
                "point-to-point endpoints cannot share an IPv4 address".into(),
            ));
        }
        if !roles_form_valid_pair(link.a_role, link.b_role) {
            return Err(CompileError::TopologyInvalid(
                "BGP peer roles must form a complementary Provider/Customer, RS/RS-Client, or Peer/Peer pair".into(),
            ));
        }
        if network_address(link.a.address, link.a.prefix_len)
            != network_address(link.b.address, link.b.prefix_len)
        {
            return Err(CompileError::TopologyInvalid(
                "point-to-point endpoint addresses are not in the same subnet".into(),
            ));
        }

        let range = subnet_range(&link.a);
        subnet_ranges.push(range);

        for endpoint in [&link.a, &link.b] {
            if !interfaces.insert((endpoint.device_id.as_str(), endpoint.interface.as_str())) {
                return Err(CompileError::TopologyInvalid(format!(
                    "interface {} is assigned more than once on {}",
                    endpoint.interface, endpoint.device_id
                )));
            }
            if !addresses.insert(endpoint.address) {
                return Err(CompileError::TopologyInvalid(format!(
                    "IPv4 address {} is assigned more than once",
                    endpoint.address
                )));
            }
        }

        let mut ends = [
            format!("{}:{}", link.a.device_id, link.a.interface),
            format!("{}:{}", link.b.device_id, link.b.interface),
        ];
        ends.sort();
        if !seen_links.insert((ends[0].clone(), ends[1].clone())) {
            return Err(CompileError::TopologyInvalid(
                "duplicate point-to-point link".into(),
            ));
        }

        let router_a = routers[link.a.device_id.as_str()];
        let router_b = routers[link.b.device_id.as_str()];
        adjacency
            .entry(router_a.device_id.as_str())
            .or_default()
            .insert(router_b.device_id.as_str());
        adjacency
            .entry(router_b.device_id.as_str())
            .or_default()
            .insert(router_a.device_id.as_str());

        let origin_a = route_origins.get(&router_a.device_id).ok_or_else(|| {
            CompileError::IntentInvalid(format!(
                "route-origin authorization missing for {}",
                router_a.device_id
            ))
        })?;
        let origin_b = route_origins.get(&router_b.device_id).ok_or_else(|| {
            CompileError::IntentInvalid(format!(
                "route-origin authorization missing for {}",
                router_b.device_id
            ))
        })?;
        peer_ports
            .entry(router_a.device_id.clone())
            .or_default()
            .push(PeerPort {
                interface: link.a.interface.clone(),
                local_address: link.a.address,
                prefix_len: link.a.prefix_len,
                peer_device_id: router_b.device_id.clone(),
                peer_address: link.b.address,
                peer_asn: router_b.autonomous_system,
                local_role: link.a_role,
                peer_origin_prefix: origin_b.prefix,
                peer_origin_asn: origin_b.origin_asn,
            });
        peer_ports
            .entry(router_b.device_id.clone())
            .or_default()
            .push(PeerPort {
                interface: link.b.interface.clone(),
                local_address: link.b.address,
                prefix_len: link.b.prefix_len,
                peer_device_id: router_a.device_id.clone(),
                peer_address: link.a.address,
                peer_asn: router_a.autonomous_system,
                local_role: link.b_role,
                peer_origin_prefix: origin_a.prefix,
                peer_origin_asn: origin_a.origin_asn,
            });
    }

    // Sort ranges once and compare adjacent intervals. This avoids an
    // O(E^2) overlap scan for large topologies.
    subnet_ranges.sort_unstable();
    for adjacent in subnet_ranges.windows(2) {
        if adjacent[1].0 <= adjacent[0].1 {
            return Err(CompileError::TopologyInvalid(
                "point-to-point subnets overlap".into(),
            ));
        }
    }

    if sorted_ranges_overlap(&loopback_pool_ranges, &subnet_ranges) {
        return Err(CompileError::TopologyInvalid(
            "reserved loopback pool overlaps a point-to-point link subnet".into(),
        ));
    }

    for router in &intent.routers {
        let Some(peers) = peer_ports.get(&router.device_id) else {
            return Err(CompileError::TopologyInvalid(format!(
                "router {} has no point-to-point links",
                router.device_id
            )));
        };
        let unique_peer_devices: BTreeSet<&str> = peers
            .iter()
            .map(|peer| peer.peer_device_id.as_str())
            .collect();
        if unique_peer_devices.len() != peers.len() {
            return Err(CompileError::TopologyInvalid(format!(
                "router {} has duplicate BGP peers; the initial compiler supports one session per peer device",
                router.device_id
            )));
        }
        if !usable_address_in_sorted_ranges(&loopback_pool_ranges, u32::from(router.loopback)) {
            return Err(CompileError::IntentInvalid(format!(
                "router {} loopback {} is outside the reserved loopback pools",
                router.device_id, router.loopback
            )));
        }
        if address_in_sorted_ranges(&subnet_ranges, u32::from(router.router_id)) {
            return Err(CompileError::TopologyInvalid(format!(
                "router {} BGP router-id overlaps a point-to-point link subnet",
                router.device_id
            )));
        }
    }

    let start = intent.routers[0].device_id.as_str();
    let mut visited = BTreeSet::new();
    let mut queue = VecDeque::from([start]);
    while let Some(device_id) = queue.pop_front() {
        if visited.insert(device_id) {
            if let Some(neighbors) = adjacency.get(device_id) {
                queue.extend(neighbors.iter().copied());
            }
        }
    }
    if visited.len() != intent.routers.len() {
        return Err(CompileError::TopologyInvalid(
            "initial FRR plan requires a connected topology".into(),
        ));
    }

    for peers in peer_ports.values_mut() {
        peers.sort_by(|left, right| {
            (
                &left.interface,
                &left.peer_device_id,
                left.peer_asn,
                left.peer_address,
            )
                .cmp(&(
                    &right.interface,
                    &right.peer_device_id,
                    right.peer_asn,
                    right.peer_address,
                ))
        });
    }

    Ok(peer_ports)
}

fn render_frr(router: &RouterIntent, peers: &[PeerPort]) -> String {
    let mut output = String::new();
    output.push_str("frr version 10.7.1\\n");
    output.push_str("frr defaults traditional\\n");
    output.push_str(&format!("hostname {}\\n", router.hostname));
    output.push_str("service integrated-vtysh-config\\n");
    output.push_str("!\\n");
    output.push_str("ip forwarding\\n");
    output.push_str("!\\n");
    output.push_str("interface lo\\n");
    output.push_str(&format!(" ip address {}/32\\n", router.loopback));
    output.push_str("!\\n");

    let mut ordered_peers = peers.to_vec();
    ordered_peers.sort_by(|left, right| {
        (&left.interface, &left.peer_device_id, left.peer_address).cmp(&(
            &right.interface,
            &right.peer_device_id,
            right.peer_address,
        ))
    });
    for peer in &ordered_peers {
        output.push_str(&format!("interface {}\\n", peer.interface));
        output.push_str(&format!(
            " ip address {}/{}\\n",
            peer.local_address, peer.prefix_len
        ));
        output.push_str(" no shutdown\\n");
        output.push_str("!\\n");
    }

    for (index, peer) in ordered_peers.iter().enumerate() {
        output.push_str(&format!(
            "ip prefix-list LUMINOUS-PFX-IN-{:03} seq 10 permit {}/32\\n",
            index, peer.peer_origin_prefix
        ));
        output.push_str(&format!(
            "bgp as-path access-list LUMINOUS-AS-IN-{:03} permit _{}$\\n",
            index, peer.peer_origin_asn
        ));
        output.push_str(&format!(
            "route-map LUMINOUS-IMPORT-{:03} permit 10\\n",
            index
        ));
        output.push_str(&format!(
            " match ip address prefix-list LUMINOUS-PFX-IN-{:03}\\n",
            index
        ));
        output.push_str(&format!(" match as-path LUMINOUS-AS-IN-{:03}\\n", index));
        output.push_str(&format!(
            "route-map LUMINOUS-IMPORT-{:03} deny 100\\n",
            index
        ));
        output.push_str(&format!(
            "ip prefix-list LUMINOUS-OUT-{:03} seq 10 permit {}/32\\n",
            index, router.loopback
        ));
    }
    output.push_str("!\\n");

    output.push_str(&format!("router bgp {}\\n", router.autonomous_system));
    output.push_str(&format!(" bgp router-id {}\\n", router.router_id));
    for (index, peer) in ordered_peers.iter().enumerate() {
        output.push_str(&format!(
            " neighbor {} remote-as {}\\n",
            peer.peer_address, peer.peer_asn
        ));
        output.push_str(&format!(
            " neighbor {} local-role {} strict-mode\\n",
            peer.peer_address,
            peer.local_role.as_frr()
        ));
        output.push_str(&format!(
            " neighbor {} route-map LUMINOUS-IMPORT-{:03} in\\n",
            peer.peer_address, index
        ));
        output.push_str(&format!(
            " neighbor {} prefix-list LUMINOUS-OUT-{:03} out\\n",
            peer.peer_address, index
        ));
        output.push_str(&format!(
            " neighbor {} soft-reconfiguration inbound\\n",
            peer.peer_address
        ));
        output.push_str(&format!(
            " neighbor {} maximum-prefix 1 force\\n",
            peer.peer_address
        ));
    }
    output.push_str(" address-family ipv4 unicast\\n");
    output.push_str(&format!("  network {}/32\\n", router.loopback));
    for peer in &ordered_peers {
        output.push_str(&format!("  neighbor {} activate\\n", peer.peer_address));
    }
    output.push_str(" exit-address-family\\n");
    output.push_str("!\\n");
    output.push_str("line vty\\n");
    output.push('!');
    output
}

fn json_string(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len() + 2);
    escaped.push('"');
    for character in value.chars() {
        match character {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            character if (character as u32) < 0x20 => {
                escaped.push_str(&format!("\\u{:04x}", character as u32));
            }
            character => escaped.push(character),
        }
    }
    escaped.push('"');
    escaped
}

fn optional_json(value: &Option<String>) -> String {
    value
        .as_deref()
        .map(json_string)
        .unwrap_or_else(|| "null".into())
}

fn target_json(target: &TargetIdentity) -> String {
    format!(
        concat!(
            "{{\"platform_id\":{},\"vendor\":{},\"model\":{},",
            "\"board_revision\":{},\"forwarding_silicon\":{},",
            "\"firmware_version\":{},\"nos_name\":{},\"nos_version\":{},",
            "\"kernel_version\":{},\"driver_version\":{},\"sdk_version\":{},",
            "\"sai_version\":{}}}"
        ),
        json_string(&target.platform_id),
        json_string(&target.vendor),
        json_string(&target.model),
        json_string(&target.board_revision),
        json_string(&target.forwarding_silicon),
        optional_json(&target.firmware_version),
        json_string(&target.nos_name),
        json_string(&target.nos_version),
        optional_json(&target.kernel_version),
        json_string(&target.driver_version),
        optional_json(&target.sdk_version),
        optional_json(&target.sai_version),
    )
}

impl CompiledPlan {
    /// Deterministic JSON bytes with fixed key and device ordering.
    /// Hash these exact bytes with the trusted evidence collector.
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut output = String::new();
        output.push_str("{\"plan_version\":");
        output.push_str(&json_string(&self.plan_version));
        output.push_str(",\"intent_id\":");
        output.push_str(&json_string(&self.intent_id));
        output.push_str(",\"intent_type\":");
        output.push_str(&json_string(&self.intent_type));
        output.push_str(",\"intent_digest\":");
        output.push_str(&json_string(&self.intent_digest));
        output.push_str(",\"capability_assessment_digest\":");
        output.push_str(&json_string(&self.capability_assessment_digest));
        output.push_str(",\"devices\":[");
        for (index, device) in self.devices.iter().enumerate() {
            if index > 0 {
                output.push(',');
            }
            output.push_str("{\"device_id\":");
            output.push_str(&json_string(&device.device_id));
            output.push_str(",\"site_id\":");
            output.push_str(&json_string(&device.site_id));
            output.push_str(",\"hostname\":");
            output.push_str(&json_string(&device.hostname));
            output.push_str(",\"nos\":");
            output.push_str(&json_string(&device.nos));
            output.push_str(",\"target\":");
            output.push_str(&target_json(&device.target));
            output.push_str(",\"configuration\":");
            output.push_str(&json_string(&device.configuration));
            output.push('}');
        }
        output.push_str("]}");
        output.into_bytes()
    }
}

/// Validate, capability-gate and render a pure FRR plan.
/// This function never mutates or contacts a device.
pub fn compile(
    intent: &NetworkIntent,
    contract: &NetworkChangeContract,
    context: &ValidationContext<'_>,
) -> Result<CompiledPlan, CompileError> {
    let report: ValidationReport = validate(contract, context);
    if report.status != ValidationStatus::Valid {
        return Err(CompileError::ContractRejected {
            status: report.status,
            findings: report.findings,
        });
    }

    validate_identifiers(intent, contract)?;
    for required in REQUIRED_COMPILER_SECURITY_CAPABILITIES {
        if !contract
            .preconditions
            .required_capabilities
            .iter()
            .any(|capability| capability == required)
        {
            return Err(CompileError::CapabilityUnavailable(format!(
                "Network Change Contract does not bind mandatory compiler security capability: {required}"
            )));
        }
    }
    let route_origins = validate_origin_authorizations(intent)?;
    let peer_ports = validate_topology(intent, &route_origins)?;
    let assessments = context.capability_assessments.ok_or_else(|| {
        CompileError::CapabilityUnavailable("capability assessment set is absent".into())
    })?;

    // Reuse a single exact-device index after NCC validation. This keeps
    // compiler capability resolution O(A log A + R log A), not O(A * R).
    let mut assessment_index: BTreeMap<&str, Vec<_>> = BTreeMap::new();
    for assessment in assessments {
        assessment_index
            .entry(assessment.target.platform_id.as_str())
            .or_default()
            .push(assessment);
    }

    let mut targets = BTreeMap::new();
    for router in &intent.routers {
        let Some(matching) = assessment_index.get(router.device_id.as_str()) else {
            return Err(CompileError::CapabilityUnavailable(format!(
                "capability assessment is missing for {}",
                router.device_id
            )));
        };
        if matching.len() != 1 {
            return Err(CompileError::CapabilityUnavailable(format!(
                "expected exactly one capability assessment for {}",
                router.device_id
            )));
        }
        let assessment = matching[0];
        if assessment.outcome != AssessmentOutcome::Satisfied {
            return Err(CompileError::CapabilityUnavailable(format!(
                "capability assessment for {} is not satisfied",
                router.device_id
            )));
        }
        if !assessment.target.is_complete() {
            return Err(CompileError::CapabilityUnavailable(format!(
                "capability target identity is incomplete for {}",
                router.device_id
            )));
        }

        let mut finding_index: BTreeMap<&str, Vec<_>> = BTreeMap::new();
        for finding in &assessment.findings {
            finding_index
                .entry(finding.capability_id.as_str())
                .or_default()
                .push(finding);
        }
        for required in &contract.preconditions.required_capabilities {
            let Some(findings) = finding_index.get(required.as_str()) else {
                return Err(CompileError::CapabilityUnavailable(format!(
                    "required capability {} is missing on {}",
                    required, router.device_id
                )));
            };
            if findings.len() != 1 {
                return Err(CompileError::CapabilityUnavailable(format!(
                    "required capability {} has duplicate findings on {}",
                    required, router.device_id
                )));
            }
            let finding = findings[0];
            if finding.outcome != FindingOutcome::Satisfied {
                return Err(CompileError::CapabilityUnavailable(format!(
                    "required capability {} is not satisfied on {}: {}",
                    required, router.device_id, finding.reason
                )));
            }
        }
        targets.insert(router.device_id.as_str(), assessment.target.clone());
    }

    let mut routers: Vec<&RouterIntent> = intent.routers.iter().collect();
    routers.sort_by(|left, right| left.device_id.cmp(&right.device_id));
    let mut devices = Vec::with_capacity(routers.len());
    for router in routers {
        let peers = peer_ports.get(&router.device_id).ok_or_else(|| {
            CompileError::TopologyInvalid(format!(
                "peer-port inventory missing for {}",
                router.device_id
            ))
        })?;
        devices.push(DevicePlan {
            device_id: router.device_id.clone(),
            site_id: router.site_id.clone(),
            hostname: router.hostname.clone(),
            target: targets[router.device_id.as_str()].clone(),
            nos: "frr".into(),
            configuration: render_frr(router, peers),
        });
    }

    Ok(CompiledPlan {
        plan_version: "0.1".into(),
        intent_id: intent.intent_id.clone(),
        intent_type: intent.intent_type.clone(),
        intent_digest: intent.payload_digest.clone(),
        capability_assessment_digest: contract.preconditions.capability_assessment_digest.clone(),
        devices,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use network_capability::{
        assess, CapabilityRecord, CapabilityRequirement, CapabilityStatus, EvidenceLevel,
    };
    use network_contract::{
        Authority, AuthorityEvidence, AuthorityStatus, Canary, Intent, Issuer, Preconditions,
        RiskBound, Rollback, Scope, Verification,
    };

    fn target(device_id: &str) -> TargetIdentity {
        TargetIdentity {
            platform_id: device_id.into(),
            vendor: "Reference".into(),
            model: "FRR-container".into(),
            board_revision: "virtual".into(),
            forwarding_silicon: "linux-kernel".into(),
            firmware_version: None,
            nos_name: "FRR".into(),
            nos_version: "10.7.1".into(),
            kernel_version: Some("6.12".into()),
            driver_version: "veth".into(),
            sdk_version: None,
            sai_version: None,
        }
    }

    fn assessments(status: CapabilityStatus) -> Vec<network_capability::CapabilityAssessment> {
        let requirements = [
            "bgp",
            "bgp-rfc8212-explicit-policy",
            "bgp-rfc9234-role-otc",
            "bgp-peer-specific-prefix-policy",
            "bgp-ingress-max-prefix-force",
        ]
        .into_iter()
        .map(|capability_id| CapabilityRequirement {
            capability_id: capability_id.into(),
            minimum_evidence_level: EvidenceLevel::SoftwareLab,
        })
        .collect::<Vec<_>>();
        ["router-a", "router-b", "router-c"]
            .into_iter()
            .map(|device_id| {
                let device_target = target(device_id);
                let records = requirements
                    .iter()
                    .map(|requirement| CapabilityRecord {
                        target: device_target.clone(),
                        capability_id: requirement.capability_id.clone(),
                        status,
                        evidence_level: Some(EvidenceLevel::SoftwareLab),
                        evidence_digest: Some("a".repeat(64)),
                        source_reference: Some(format!("lab-fixture-{device_id}")),
                        observed_at_unix: Some(100),
                        expires_at_unix: Some(10_000),
                    })
                    .collect::<Vec<_>>();
                assess(&device_target, &requirements, &records, 200)
            })
            .collect()
    }

    fn contract() -> NetworkChangeContract {
        NetworkChangeContract {
            contract_id: "ncc-plan-test".into(),
            schema_version: "0.1".into(),
            created_at_unix: 100,
            issuer: Issuer {
                principal_id: "operator".into(),
                key_id: "key-01".into(),
            },
            authority: Authority {
                grant_id: "grant-01".into(),
                scope_digest: "b".repeat(64),
                expires_at_unix: 10_000,
            },
            scope: Scope {
                sites: vec!["site-a".into()],
                devices: vec!["router-a".into(), "router-b".into(), "router-c".into()],
                services: vec!["routed-fabric".into()],
            },
            intent: Intent {
                intent_type: "routed-fabric".into(),
                payload_digest: "c".repeat(64),
            },
            preconditions: Preconditions {
                observed_state_digest: "d".repeat(64),
                required_capabilities: vec![
                    "bgp".into(),
                    "bgp-rfc8212-explicit-policy".into(),
                    "bgp-rfc9234-role-otc".into(),
                    "bgp-peer-specific-prefix-policy".into(),
                    "bgp-ingress-max-prefix-force".into(),
                ],
                capability_assessment_digest: "e".repeat(64),
            },
            risk_bound: RiskBound {
                max_devices: 3,
                max_sites: 1,
                max_affected_services: 1,
            },
            canary: Canary {
                device_ids: vec!["router-a".into()],
                promotion_policy_digest: "f".repeat(64),
            },
            rollback: Rollback {
                known_good_state_digest: "1".repeat(64),
                trigger_policy_digest: "2".repeat(64),
            },
            verification: Verification {
                required_invariants: vec!["no-route-leak".into()],
                observer_policy_digest: "3".repeat(64),
            },
        }
    }

    fn authority() -> AuthorityEvidence {
        AuthorityEvidence {
            status: AuthorityStatus::Verified,
            grant_id: "grant-01".into(),
            scope_digest: "b".repeat(64),
            valid_until_unix: 10_000,
        }
    }

    fn context<'a>(
        grant: &'a AuthorityEvidence,
        assessments: &'a [network_capability::CapabilityAssessment],
        digest: &'a str,
    ) -> ValidationContext<'a> {
        ValidationContext {
            now_unix: 200,
            authority: grant,
            observed_state_digest: Some(
                "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd",
            ),
            capability_assessments: Some(assessments),
            capability_assessment_digest: Some(digest),
        }
    }

    fn intent() -> NetworkIntent {
        NetworkIntent {
            intent_id: "fabric-001".into(),
            intent_type: "routed-fabric".into(),
            payload_digest: "c".repeat(64),
            site_ids: vec!["site-a".into()],
            service_ids: vec!["routed-fabric".into()],
            loopback_pools: vec![LoopbackPool {
                network: Ipv4Addr::new(192, 0, 2, 0),
                prefix_len: 24,
            }],
            route_origins: vec![
                RouteOriginAuthorization {
                    device_id: "router-a".into(),
                    prefix: Ipv4Addr::new(192, 0, 2, 1),
                    prefix_len: 32,
                    origin_asn: 65001,
                },
                RouteOriginAuthorization {
                    device_id: "router-b".into(),
                    prefix: Ipv4Addr::new(192, 0, 2, 2),
                    prefix_len: 32,
                    origin_asn: 65002,
                },
                RouteOriginAuthorization {
                    device_id: "router-c".into(),
                    prefix: Ipv4Addr::new(192, 0, 2, 3),
                    prefix_len: 32,
                    origin_asn: 65003,
                },
            ],
            routers: vec![
                RouterIntent {
                    device_id: "router-a".into(),
                    site_id: "site-a".into(),
                    hostname: "r1".into(),
                    autonomous_system: 65001,
                    router_id: Ipv4Addr::new(192, 0, 2, 1),
                    loopback: Ipv4Addr::new(192, 0, 2, 1),
                },
                RouterIntent {
                    device_id: "router-b".into(),
                    site_id: "site-a".into(),
                    hostname: "r2".into(),
                    autonomous_system: 65002,
                    router_id: Ipv4Addr::new(192, 0, 2, 2),
                    loopback: Ipv4Addr::new(192, 0, 2, 2),
                },
                RouterIntent {
                    device_id: "router-c".into(),
                    site_id: "site-a".into(),
                    hostname: "r3".into(),
                    autonomous_system: 65003,
                    router_id: Ipv4Addr::new(192, 0, 2, 3),
                    loopback: Ipv4Addr::new(192, 0, 2, 3),
                },
            ],
            links: vec![
                LinkIntent {
                    a: LinkEndpoint {
                        device_id: "router-a".into(),
                        interface: "eth1".into(),
                        address: Ipv4Addr::new(10, 0, 12, 1),
                        prefix_len: 30,
                    },
                    b: LinkEndpoint {
                        device_id: "router-b".into(),
                        interface: "eth1".into(),
                        address: Ipv4Addr::new(10, 0, 12, 2),
                        prefix_len: 30,
                    },
                    a_role: BgpRole::Peer,
                    b_role: BgpRole::Peer,
                },
                LinkIntent {
                    a: LinkEndpoint {
                        device_id: "router-b".into(),
                        interface: "eth2".into(),
                        address: Ipv4Addr::new(10, 0, 23, 1),
                        prefix_len: 30,
                    },
                    b: LinkEndpoint {
                        device_id: "router-c".into(),
                        interface: "eth1".into(),
                        address: Ipv4Addr::new(10, 0, 23, 2),
                        prefix_len: 30,
                    },
                    a_role: BgpRole::Peer,
                    b_role: BgpRole::Peer,
                },
                LinkIntent {
                    a: LinkEndpoint {
                        device_id: "router-c".into(),
                        interface: "eth2".into(),
                        address: Ipv4Addr::new(10, 0, 31, 2),
                        prefix_len: 30,
                    },
                    b: LinkEndpoint {
                        device_id: "router-a".into(),
                        interface: "eth2".into(),
                        address: Ipv4Addr::new(10, 0, 31, 1),
                        prefix_len: 30,
                    },
                    a_role: BgpRole::Peer,
                    b_role: BgpRole::Peer,
                },
            ],
        }
    }

    #[test]
    fn compiles_three_router_fabric_with_explicit_prefix_filters() {
        let grant = authority();
        let assessments = assessments(CapabilityStatus::Verified);
        let compiled = compile(
            &intent(),
            &contract(),
            &context(&grant, &assessments, &"e".repeat(64)),
        )
        .expect("valid fabric intent compiles");
        assert_eq!(compiled.devices.len(), 3);
        assert_eq!(compiled.devices[0].device_id, "router-a");
        assert!(compiled.devices[0]
            .configuration
            .contains("neighbor 10.0.12.2 remote-as 65002"));
        assert!(compiled.devices[0]
            .configuration
            .contains("neighbor 10.0.31.2 remote-as 65003"));
        assert!(compiled.devices[0]
            .configuration
            .contains("neighbor 10.0.12.2 route-map LUMINOUS-IMPORT-000 in"));
        assert!(compiled.devices[0]
            .configuration
            .contains("neighbor 10.0.12.2 prefix-list LUMINOUS-OUT-000 out"));
        assert!(compiled.devices[0]
            .configuration
            .contains("ip prefix-list LUMINOUS-PFX-IN-000 seq 10 permit 192.0.2.2/32"));
        assert!(compiled.devices[0]
            .configuration
            .contains("bgp as-path access-list LUMINOUS-AS-IN-000 permit _65002$"));
        assert!(compiled.devices[0]
            .configuration
            .contains(" match as-path LUMINOUS-AS-IN-000"));
        assert!(compiled.devices[0]
            .configuration
            .contains("ip prefix-list LUMINOUS-OUT-000 seq 10 permit 192.0.2.1/32"));
        assert!(compiled.devices[0]
            .configuration
            .contains("neighbor 10.0.12.2 local-role peer strict-mode"));
        assert!(compiled.devices[0]
            .configuration
            .contains("neighbor 10.0.12.2 soft-reconfiguration inbound"));
        assert!(compiled.devices[0]
            .configuration
            .contains("neighbor 10.0.12.2 maximum-prefix 1 force"));
    }

    #[test]
    fn compiler_output_is_deterministic_under_input_reordering() {
        let grant = authority();
        let assessments = assessments(CapabilityStatus::Verified);
        let base = intent();
        let first = compile(
            &base,
            &contract(),
            &context(&grant, &assessments, &"e".repeat(64)),
        )
        .unwrap();
        let mut reordered = intent();
        reordered.routers.reverse();
        reordered.links.reverse();
        reordered.loopback_pools.reverse();
        for link in &mut reordered.links {
            std::mem::swap(&mut link.a, &mut link.b);
        }
        let second = compile(
            &reordered,
            &contract(),
            &context(&grant, &assessments, &"e".repeat(64)),
        )
        .unwrap();
        assert_eq!(first.canonical_bytes(), second.canonical_bytes());
    }

    #[test]
    fn plan_is_blocked_when_authority_is_unavailable() {
        let mut grant = authority();
        grant.status = AuthorityStatus::Unavailable;
        let assessments = assessments(CapabilityStatus::Verified);
        let error = compile(
            &intent(),
            &contract(),
            &context(&grant, &assessments, &"e".repeat(64)),
        )
        .unwrap_err();
        assert!(matches!(
            error,
            CompileError::ContractRejected {
                status: ValidationStatus::Inconclusive,
                ..
            }
        ));
    }

    #[test]
    fn contract_must_bind_all_compiler_security_capabilities() {
        let grant = authority();
        let assessments = assessments(CapabilityStatus::Verified);

        for required in REQUIRED_COMPILER_SECURITY_CAPABILITIES {
            let mut incomplete_contract = contract();
            incomplete_contract
                .preconditions
                .required_capabilities
                .retain(|capability| capability != required);
            assert!(
                matches!(
                    compile(
                        &intent(),
                        &incomplete_contract,
                        &context(&grant, &assessments, &"e".repeat(64))
                    ),
                    Err(CompileError::CapabilityUnavailable(reason))
                        if reason.contains("mandatory compiler security capability")
                ),
                "omitting {required} must block compilation"
            );
        }
    }

    #[test]
    fn unsupported_capability_blocks_plan() {
        let grant = authority();
        let assessments = assessments(CapabilityStatus::Unsupported);
        let error = compile(
            &intent(),
            &contract(),
            &context(&grant, &assessments, &"e".repeat(64)),
        )
        .unwrap_err();
        assert!(matches!(
            error,
            CompileError::ContractRejected {
                status: ValidationStatus::Invalid,
                ..
            }
        ));
    }

    #[test]
    fn mismatched_intent_digest_blocks_plan() {
        let grant = authority();
        let assessments = assessments(CapabilityStatus::Verified);
        let mut changed = intent();
        changed.payload_digest = "9".repeat(64);
        assert!(matches!(
            compile(
                &changed,
                &contract(),
                &context(&grant, &assessments, &"e".repeat(64))
            ),
            Err(CompileError::IntentInvalid(_))
        ));
    }

    #[test]
    fn rejects_broadcast_address_on_a_slash_thirty_link() {
        let mut invalid = intent();
        invalid.links[1].b.address = Ipv4Addr::new(10, 0, 23, 3);
        let grant = authority();
        let assessments = assessments(CapabilityStatus::Verified);
        assert!(matches!(
            compile(
                &invalid,
                &contract(),
                &context(&grant, &assessments, &"e".repeat(64))
            ),
            Err(CompileError::TopologyInvalid(reason)) if reason.contains("broadcast address")
        ));
    }

    #[test]
    fn accepts_rfc_3021_slash_thirty_one_point_to_point_link() {
        let mut valid = intent();
        valid.links[0].a.address = Ipv4Addr::new(10, 0, 12, 0);
        valid.links[0].a.prefix_len = 31;
        valid.links[0].b.address = Ipv4Addr::new(10, 0, 12, 1);
        valid.links[0].b.prefix_len = 31;
        let grant = authority();
        let assessments = assessments(CapabilityStatus::Verified);
        let compiled = compile(
            &valid,
            &contract(),
            &context(&grant, &assessments, &"e".repeat(64)),
        )
        .expect("valid RFC 3021 /31 point-to-point addresses compile");
        assert!(compiled.devices[0]
            .configuration
            .contains("ip address 10.0.12.0/31"));
    }

    #[test]
    fn mismatched_subnet_is_rejected() {
        let mut invalid = intent();
        invalid.links[0].b.address = Ipv4Addr::new(10, 0, 99, 2);
        let grant = authority();
        let assessments = assessments(CapabilityStatus::Verified);
        assert!(matches!(
            compile(
                &invalid,
                &contract(),
                &context(&grant, &assessments, &"e".repeat(64))
            ),
            Err(CompileError::TopologyInvalid(_))
        ));
    }

    #[test]
    fn peer_cannot_originate_another_routers_loopback_inside_the_pool() {
        let mut invalid = intent();
        invalid.route_origins[1].prefix = Ipv4Addr::new(192, 0, 2, 3);
        let grant = authority();
        let assessments = assessments(CapabilityStatus::Verified);
        assert!(matches!(
            compile(
                &invalid,
                &contract(),
                &context(&grant, &assessments, &"e".repeat(64))
            ),
            Err(CompileError::IntentInvalid(reason)) if reason.contains("exactly bind its loopback /32")
        ));
    }

    #[test]
    fn wrong_origin_asn_is_rejected() {
        let mut invalid = intent();
        invalid.route_origins[1].origin_asn = 65003;
        let grant = authority();
        let assessments = assessments(CapabilityStatus::Verified);
        assert!(matches!(
            compile(
                &invalid,
                &contract(),
                &context(&grant, &assessments, &"e".repeat(64))
            ),
            Err(CompileError::IntentInvalid(_))
        ));
    }

    #[test]
    fn missing_route_origin_authorization_is_rejected() {
        let mut invalid = intent();
        invalid.route_origins.pop();
        let grant = authority();
        let assessments = assessments(CapabilityStatus::Verified);
        assert!(matches!(
            compile(&invalid, &contract(), &context(&grant, &assessments, &"e".repeat(64))),
            Err(CompileError::IntentInvalid(reason)) if reason.contains("every router must have exactly one")
        ));
    }

    #[test]
    fn invalid_bgp_role_pair_is_rejected() {
        let mut invalid = intent();
        invalid.links[0].a_role = BgpRole::Provider;
        invalid.links[0].b_role = BgpRole::Peer;
        let grant = authority();
        let assessments = assessments(CapabilityStatus::Verified);
        assert!(matches!(
            compile(&invalid, &contract(), &context(&grant, &assessments, &"e".repeat(64))),
            Err(CompileError::TopologyInvalid(reason)) if reason.contains("complementary")
        ));
    }

    #[test]
    fn loopback_outside_reserved_pool_is_rejected() {
        let mut invalid = intent();
        invalid.routers[2].loopback = Ipv4Addr::new(198, 51, 100, 3);
        invalid.route_origins[2].prefix = Ipv4Addr::new(198, 51, 100, 3);
        let grant = authority();
        let assessments = assessments(CapabilityStatus::Verified);
        assert!(matches!(
            compile(
                &invalid,
                &contract(),
                &context(&grant, &assessments, &"e".repeat(64))
            ),
            Err(CompileError::IntentInvalid(reason)) if reason.contains("outside the reserved loopback pools")
        ));
    }

    #[test]
    fn overlapping_loopback_pools_are_rejected() {
        let mut invalid = intent();
        invalid.loopback_pools.push(LoopbackPool {
            network: Ipv4Addr::new(192, 0, 0, 0),
            prefix_len: 17,
        });
        let grant = authority();
        let assessments = assessments(CapabilityStatus::Verified);
        assert!(matches!(
            compile(
                &invalid,
                &contract(),
                &context(&grant, &assessments, &"e".repeat(64))
            ),
            Err(CompileError::IntentInvalid(reason)) if reason.contains("pools overlap")
        ));
    }

    #[test]
    fn loopback_pool_overlapping_link_subnet_is_rejected() {
        let mut invalid = intent();
        invalid.loopback_pools = vec![LoopbackPool {
            network: Ipv4Addr::new(10, 0, 0, 0),
            prefix_len: 16,
        }];
        let grant = authority();
        let assessments = assessments(CapabilityStatus::Verified);
        assert!(matches!(
            compile(
                &invalid,
                &contract(),
                &context(&grant, &assessments, &"e".repeat(64))
            ),
            Err(CompileError::TopologyInvalid(reason)) if reason.contains("overlaps a point-to-point link subnet")
        ));
    }

    #[test]
    fn unused_loopback_pools_do_not_change_peer_specific_configuration() {
        let grant = authority();
        let assessments = assessments(CapabilityStatus::Verified);
        let baseline = compile(
            &intent(),
            &contract(),
            &context(&grant, &assessments, &"e".repeat(64)),
        )
        .expect("single pool intent compiles");

        let mut input = intent();
        input.loopback_pools.push(LoopbackPool {
            network: Ipv4Addr::new(198, 18, 0, 0),
            prefix_len: 16,
        });
        input.loopback_pools.reverse();
        let compiled = compile(
            &input,
            &contract(),
            &context(&grant, &assessments, &"e".repeat(64)),
        )
        .expect("additional unused reserved pool is permitted");

        for (baseline_device, compiled_device) in
            baseline.devices.iter().zip(compiled.devices.iter())
        {
            assert_eq!(baseline_device.configuration, compiled_device.configuration);
            assert!(compiled_device
                .configuration
                .contains("LUMINOUS-PFX-IN-000"));
            assert!(!compiled_device.configuration.contains("LUMINOUS-FABRIC"));
        }
    }

    #[test]
    fn command_injection_through_interface_name_is_rejected() {
        let mut invalid = intent();
        invalid.links[0].a.interface = "eth1\nrouter bgp 1".into();
        let grant = authority();
        let assessments = assessments(CapabilityStatus::Verified);
        assert!(matches!(
            compile(
                &invalid,
                &contract(),
                &context(&grant, &assessments, &"e".repeat(64))
            ),
            Err(CompileError::TopologyInvalid(_))
        ));
    }

    #[test]
    fn disconnected_topology_is_rejected() {
        let mut invalid = intent();
        invalid.links.truncate(1);
        let grant = authority();
        let assessments = assessments(CapabilityStatus::Verified);
        assert!(matches!(
            compile(
                &invalid,
                &contract(),
                &context(&grant, &assessments, &"e".repeat(64))
            ),
            Err(CompileError::TopologyInvalid(_))
        ));
    }

    #[test]
    fn duplicate_interface_assignment_is_rejected() {
        let mut invalid = intent();
        invalid.links[1].a.interface = "eth1".into();
        let grant = authority();
        let assessments = assessments(CapabilityStatus::Verified);
        assert!(matches!(
            compile(
                &invalid,
                &contract(),
                &context(&grant, &assessments, &"e".repeat(64))
            ),
            Err(CompileError::TopologyInvalid(_))
        ));
    }

    #[test]
    fn canonical_plan_json_escapes_untrusted_intent_identifiers() {
        let grant = authority();
        let assessments = assessments(CapabilityStatus::Verified);
        let mut input = intent();
        input.intent_id = "fabric\"001".into();
        let compiled = compile(
            &input,
            &contract(),
            &context(&grant, &assessments, &"e".repeat(64)),
        )
        .unwrap();
        let json = String::from_utf8(compiled.canonical_bytes()).unwrap();
        assert!(json.contains("fabric\\\"001"));
    }
}
