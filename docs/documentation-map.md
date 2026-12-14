# CIX documentation map

This map describes the current CIX source and the documentation that governs
work on it. It is a navigation aid. Source, test, release and deployment
evidence remain separate and must be verified for the selected revision.

## Start with the applicable boundary

| Work | Read | Current boundary |
| --- | --- | --- |
| Repository work | [AGENTS](../AGENTS.md), [contributing](../CONTRIBUTING.md), [Gitflow](gitflow.md) | The owner activation record and current branch rules govern work. |
| Product activation | [Owner activation](activation.md) | Activation is not approved. The repository variable remains `false`. |
| Native CLI and SDK | [Native guide](../rust/cix-native/README.md), workspace manifests and Makefiles | Native and portable crates have different capability boundaries. |
| Formats and streams | [Compatibility](../rust/cix-native/docs/formats/COMPATIBILITY.md), selected format contract and implementation | Read the implementation and its selected compatibility evidence before changing a format. |
| Bindings and adapters | The selected guide in `rust/cix-native/bindings` or `rust/cix-native/adapters` | Each language or host integration has its own dependencies and qualification. |
| Packaging and release | [Release procedure](../rust/cix-native/docs/release/RELEASING.md), selected package guide and notices | Source recipes do not establish a released artifact or supported platform. |
| Security and support | [Security](../SECURITY.md), [support](../SUPPORT.md), native [security guide](../rust/cix-native/SECURITY.md) | Use the designated private route for security reports. No public release support commitment exists. |
| Automation assistance | [Capability routing](agent-capabilities.md) | Assistance tools do not add a runtime dependency or change approval controls. |

## Document classes

| Class | Location | Maintenance rule |
| --- | --- | --- |
| Current product and governance guidance | Repository root, `docs/`, `rust/cix-native/` | Update when the governing source, policy or supported interface changes. |
| Interface contracts | `rust/cix-native/docs/formats/`, headers and matching implementation | Preserve protocol names, compatibility limits and linked source. Do not substitute an example for a contract. |
| Third-party notices and upstream records | Notice, vendor and licence paths | Keep under their applicable source terms. Do not rewrite attribution as product guidance. |
| Fixtures and tests | `rust/cix-native/tests/fixtures/` and source tests | Keep provenance with the fixture. A fixture description does not certify a newly run test. |
| Archived evidence | `docs/archive/` | Excluded from active navigation. Retain only when it identifies a source-bound prior record that current work must reference. |

## Current source layout

- `rust/cix-native` contains the native CLI, process-free SDK, package recipes,
  optional adapters and native bridges.
- `rust/cix-portable` contains the bounded pure-Rust portable/WASM subset.
- `rust/cix-native/docs/formats` contains format and protocol contracts.
- `rust/cix-native/packaging` contains package and staging inputs.

The root README introduces the product and build boundary. The native README is
the build and runtime reference. Use `docs/agents/index.md` to find scoped
instruction material, then read the selected document in full.

## Archive

[The December 2026 inventory](archive/2026-12-15/documentation-inventory.md)
records a source-bound documentation inspection. It is archival evidence, not
current product guidance. Current work uses the documents above and the selected
source revision.

## Maintenance

Keep links local and relative. On a documentation change, verify affected
anchors, the governing source revision and the project checks. Do not turn a
catalogue entry, archived observation or accessible tool into a claim of product
qualification, approval or deployment.
