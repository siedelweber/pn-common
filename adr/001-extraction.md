# Extraction · `rec:common:extraction`

**Decision (Shared package ownership)** · `dec:common:package-ownership` cli-common and pn-environment-context retain CLICOMMON ownership; pn-testkit retains TESTKIT ownership. The extracted code and its 316 package statements are adopted locally, while the source repository retains its domain records and policy authority (`rule:practice:preserve-names`), (`fact:common:policy-import`).

**Fact (Source boundary)** · `fact:common:extraction-source` The code, package READMEs and package tests derive from peer-network-rs commit `5ed9532d24700ee4a3830c90c65d4514524e6119`; some tooling was first copied from that source. The old `meson.build` and registry-generated `observation_operations.rs` are not support inputs.

**Fact (Pack provenance)** · `fact:common:pack-provenance` cli-common began with `pack-0.2.0`, offered under MIT OR Apache-2.0; MIT was selected and its complete notice remains in `packages/cli-common/LICENSE-MIT`. Subsequent first-party modified code is maintained as AGPL-3.0-only. The extraction source commit identifies this move, not the original pack's independent identity (`fact:common:extraction-source`).

**Caveat (Factual provenance)** · `cav:common:provenance-exception` Workspace author credit in `Cargo.toml`, required licence notices, and the factual source and extraction accounts in (`fact:common:extraction-source`), (`fact:common:pack-provenance`) and (`fact:common:source`) preserve where the bytes came from. They supply no current support policy, test expectation, selector or imported authority. Git history is untouched; no normative statement rests on an exempt historical mention (`inv:common:no-consumer-knowledge`).

**Decision (Direct documents)** · `dec:common:direct-documents` Package READMEs and this repository's records are directly authored Markdown. No template, renderer, dataset or document generator is needed for the support layer; the source repository retains its own document machinery and domain data (`dec:common:package-ownership`).

**Caveat (Consumer work)** · `cav:common:consumer-adaptation` Consumers supply a checked observation profile when installing observation and runtime metadata to pn-testkit callers; they independently review output, observation, secrecy, feature and dependency effects before changing a pin (`rule:practice:consumer-notice`). The [generic support design](../docs/design/generic-support.md) records the generic boundary (`guide:common:generic-support`).
