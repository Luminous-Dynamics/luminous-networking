# Research and Source Register

**Snapshot date:** 2026-12-20. Verify versions and support claims again before design or procurement decisions.

## Open hardware and networking systems

- Open Compute Project Networking: https://www.opencompute.org/projects/networking/
- SONiC repository and architecture: https://github.com/sonic-net/SONiC
- SONiC architecture overview: https://developer.cisco.com/docs/sonic/sonic-architecture/
- FRRouting documentation: https://docs.frrouting.org/en/latest/
- DPDK documentation: https://doc.dpdk.org/guides/
- Linux AF_XDP documentation: https://docs.kernel.org/networking/af_xdp.html

## Programmable forwarding and management

- P4 specifications: https://p4.org/specifications/
- P4Runtime specification: https://p4lang.github.io/p4runtime/spec/main/P4Runtime-Spec.html
- OpenConfig RPCs (gNMI, gNOI, gRIBI): https://openconfig.net/rpc/
- OpenConfig models: https://github.com/openconfig/public

## Standards and measurement

- RFC 2544 — Benchmarking Methodology for Network Interconnect Devices: https://www.rfc-editor.org/rfc/rfc2544
- RFC 2889 — Benchmarking Methodology for LAN Switching Devices: https://www.rfc-editor.org/rfc/rfc2889
- RFC 6349 — Framework for TCP Throughput Testing: https://www.rfc-editor.org/rfc/rfc6349
- RFC 8986 — Segment Routing over IPv6: https://www.rfc-editor.org/rfc/rfc8986
- IEEE 802.11 working-group timeline: https://www.ieee802.org/11/Reports/802.11_Timelines.htm

## Traffic generation

- TRex: https://trex-tgn.cisco.com/
- MoonGen: https://github.com/emmericp/MoonGen

## Interpretation rules

- Vendor datasheets and announcements describe vendor claims; they are not independent comparative measurements.
- A reference design is not a product-wide performance guarantee.
- Standards compliance does not prove good operational behavior.
- Feature presence in a NOS does not prove support on a particular board, ASIC, driver or firmware.
- Simulation is not hardware qualification.
- Record publication date separately from event or standard effective date when tracking evolving technical claims.


## Measurement and test frameworks

- RFC 7747 — Basic BGP Convergence Benchmarking Methodology for Data-Plane Convergence: https://www.rfc-editor.org/rfc/rfc7747. It uses RFC 4098 convergence terminology and explicitly does not define control-plane convergence methodology.
- RFC 8455 — Terminology for Benchmarking SDN Controller Performance: https://www.rfc-editor.org/rfc/rfc8455. Useful for path provisioning rate and topology-change detection concepts.
- RFC 9232 — Network Telemetry Framework: https://www.rfc-editor.org/rfc/rfc9232. Provides architecture/taxonomy for data generation, collection, correlation and consumption.
- OpenConfig Ondatra: https://github.com/openconfig/ondatra. Test runner for real and containerized network devices.
- OpenConfig KNE: https://github.com/openconfig/kne. Kubernetes-based network emulation.

## Methodological caveats

RFC 7747 measures BGP data-plane convergence; it does not provide a complete control-plane convergence benchmark. Controller provisioning and topology-change metrics need a separately defined control-plane test. RFC 9232 is a telemetry architecture, not a single performance benchmark. Project-specific test procedures must record their own assumptions and acceptance thresholds.


## Batfish format-support discrepancy (pybatfish 0.36.0 documentation, checked 2026-12-20)

Batfish's current documentation is inconsistent at the support-list versus input-format level:
- The supported-device index explicitly lists Free-Range Routing (FRR).
- The vendor-format guide's enumerated configuration formats omits standalone FRR. It does document `frr.conf` as one component of Cumulus snapshots and includes `frr.conf` among the supported SONiC snapshot files.

This is not enough evidence to declare all standalone FRR configurations unsupported, nor enough to claim the exact FRR 10.7.1 Containerlab configuration is modeled correctly. The adapter therefore keeps standalone FRR **unqualified** until a parser experiment is run against a pinned Batfish service version. The experiment must retain snapshot initialization issues, parse status, modeled BGP session rows and raw answer artifacts. Only complete parsing and all expected model assertions may earn PASS.

Sources:
- Supported-device index: https://batfish.readthedocs.io/en/latest/supported_devices.html
- Input-format guide: https://batfish.readthedocs.io/en/latest/formats.html

A Batfish PASS remains limited to the static configuration/model questions actually executed. It is not runtime verification, physical hardware qualification or proof of ASIC/driver behavior.
