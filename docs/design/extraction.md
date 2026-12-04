# Extraction design · `guide:common:extraction-design`

**Goal (One-way support)** · `goal:common:design` Three support packages provide command observation, guarded environment values and test runners to consumers without acquiring consumer packages or generated inputs (`inv:common:dependency-direction`).

**Argument (Direction)** · `arg:common:direction` A normal, development or build edge back to any repository that depends on pn-common closes the release graph in practice. The same is true of a consumer-owned generator or runtime test input even when Cargo reports no reverse package edge. Local committed imports identify external policy but are not a build-generation fetch (`dec:common:dependency-direction`).

**Decision (Package boundaries)** · `dec:common:interfaces` cli-common accepts a finite immutable operation catalogue from the consumer while retaining the current recorder, outcomes and metric stems. pn-testkit accepts caller-selected Cargo workspace metadata and keeps generic path containment; consumer credential receipt binding stays with the consumer. pn-environment-context keeps its guarded-value and parse contract (`dec:common:package-ownership`).

**Caveat (Observation ownership)** · `cav:common:observation-ownership` The current metric stems and RECORDS/HOST measures remain the source domain vocabulary; a different observation consumer must review whether it needs its own stems and measures. Secret roles and output policy continue to cite the PEERNETWORK import, whose labels do not delegate domain adjudication (`fact:common:policy-import`).

**Caveat (Limits)** · `cav:common:design-limits` A static source check cannot prove arbitrary runtime reads; the build gate also needs declared runtime paths, an allowlisted filesystem and disabled network. The selected graph and negative probes are bounded evidence, not proof about future source identities (`dec:common:dependency-direction`).

**Decision (Revision admission)** · `dec:common:revision-admission` Consumers admit a full support revision under their own dependency rules while no stable registry release exists; the exceptional revision selection ends at the first published stable release. A new revision renews that admission, and its source and feature effects require review (`arg:common:revision-selection`).

**Decision (Fixture exits)** · `dec:common:fixture-exits` The six moved fixture-only secret exits are registered locally by label, path, function, method and fixture flag. Their reasons and closed production role authority remain with the imported PEERNETWORK record, and the gate joins each local site to that import (`fact:common:policy-import`).

**Decision (Role adjudication)** · `dec:common:role-adjudication` Adding a pn-common secret carrier variant requires adjudication under the imported closed-role register; a consumer's use of an existing variant cannot widen a pn-common exit (`[PEERNETWORK-reg:observe:secret-exits]`).

**Fact (Consumer fixture choice)** · `fact:common:fixture-retirement` The source-owned fixture dataset and its template copy can be retired after their two readers move to local constants and the public support fixture at this pin is exercised. The source repository owns that reader change; pn-common retains the byte-identical fixture used by its tests (`[PEERNETWORK-dec:decomposition:fixtures]`) (`fact:common:extraction-source`).

**Decision (Catalogue generation)** · `dec:common:catalogue-generation` Consumer operation vocabulary remains generated at the consumer root and included by its retained entry routes; pn-common accepts only the resulting explicit immutable catalogue and carries no vocabulary generator (`dec:common:interfaces`).

**Fact (Consumer transport choice)** · `fact:common:transport-selection` Transport-bound examples that execute no RECORDS operation select an explicit empty catalogue, with consumer notice and evidence for the changed declared series (`rule:practice:consumer-notice`).

**Fact (Consumer runtime handoff)** · `fact:common:runtime-handoff` The direct verification entry exports one fresh Cargo metadata file to all selected test steps, including protected-package tests. A non-entry runner uses its own selected metadata output; neither route may silently recover a compiled workspace path; the package contract is ``def:testkit:runtime-path`` in [pn-testkit's README](../../packages/testkit/README.md) (`[PEERNETWORK-amend:harness:runtime-paths]`).
