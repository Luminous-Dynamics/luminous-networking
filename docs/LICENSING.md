# Licensing Policy

## Default software license

Unless a file or directory says otherwise, software in this repository is licensed under **GNU Affero General Public License v3.0 or later (AGPL-3.0-or-later)**. The canonical license text is in the repository root LICENSE.

The intent is to keep improvements to network management and control-plane software available to the community, including when a modified version is operated as a network service.

## Explicit exceptions

A future library, protocol specification or SDK may use a more permissive license when interoperability and adoption justify it. Such an exception must:
1. Be approved and documented before the component is published.
2. Include a clear SPDX identifier in source headers and package metadata.
3. Include its own license text or an unambiguous reference to the applicable license.
4. Be listed in this document and the component README.
5. Preserve all third-party notices and obligations.

No component is dual-licensed merely because a dependency uses a permissive license.

## Hardware designs

The root software license is not a substitute for an appropriate hardware-design license. Before publishing original schematics, PCB layouts, mechanical CAD or FPGA source, select and place an explicit hardware license in the relevant design directory. CERN-OHL-S-2.0 is a candidate for reciprocal hardware designs; the choice must be reviewed for the actual files and distribution model.

No hardware design files are currently represented as released product designs.

## Third-party software and firmware

- Respect upstream licenses and trademark rules.
- Do not assume vendor SDKs, firmware blobs, FPGA bitstreams or board-support packages may be redistributed.
- Maintain an SBOM and third-party notice inventory before distributing images.
- Record firmware provenance and redistribution constraints in hardware qualification records.

## Commercial use

AGPL does not prohibit commercial use or paid distribution. A separate commercial license may be offered only under terms approved by the rights holders. Do not promise proprietary exceptions or support terms that have not been documented and authorized.
