# Extraction design · `guide:common:extraction-design`

**Goal (One-way support)** · `goal:common:design` Three support packages provide command observation, guarded environment values and test runners to consumers without acquiring consumer packages or generated inputs (`inv:common:dependency-direction`). The [PostgreSQL design](postgresql.md) proposes a further support package; it does not expand the implemented package set (`guide:common:postgresql-design`).

**Argument (Direction)** · `arg:common:direction` A normal, development or build edge back to any repository that depends on pn-common closes the release graph in practice. The same is true of a consumer-owned generator or runtime test input even when Cargo reports no reverse package edge. Local support declarations carry their own reasons and do not adopt external policy (`dec:common:dependency-direction`).

**Decision (Package boundaries)** · `dec:common:interfaces` cli-common accepts a finite immutable observation profile from the consumer while retaining recorder and outcome forms. Dependency-origin metering preserves each selected kind's exact string-recorded origin and distinct claim predicates, output and metric stem through consumer supply, without admitting another origin implicitly. pn-testkit accepts caller-selected Cargo workspace metadata and keeps generic path containment; consumer-specific uses remain with the consumer. pn-environment-context keeps its guarded-value and parse contract (`dec:common:package-ownership`).

**Caveat (Observation ownership)** · `cav:common:observation-ownership` Domain metric stems, measures and dimensions remain each consumer's vocabulary, including attribution and distinct claims for observed dependency origins. Each consumer reviews its own selection. Common's local contracts govern mechanical support; they do not delegate domain adjudication or admit a consumer secret exit (`cav:practice:imported-citation`).

**Caveat (Limits)** · `cav:common:design-limits` A static source check cannot prove arbitrary runtime reads; the build gate also needs declared runtime paths, an allowlisted filesystem and disabled network. The selected graph and negative probes are bounded evidence, not proof about future source identities (`dec:common:dependency-direction`).

**Decision (Revision admission)** · `dec:common:revision-admission` Consumers admit a full support revision under their own dependency rules while no stable registry release exists; the exceptional revision selection ends at the first published stable release. A new revision renews that admission, and its source and feature effects require review (`arg:common:revision-selection`).

**Decision (Fixture exits)** · `dec:common:fixture-exits` The six fixture-only secret exits are registered locally by label, path, function, method and fixture flag. Their local generic justifications preserve fixture-only scope, and the gate joins every site to its local reason; no production exit is granted by that join (`dec:common:role-adjudication`).

**Decision (Role adjudication)** · `dec:common:role-adjudication` Adding a common secret carrier variant requires review of its mechanical protection and allowed exits. A consumer's classification and production role admission remain its own responsibility; using an existing variant cannot widen a common exit, and no role token grants disclosure authority (`dec:common:interfaces`).

**Decision (Catalogue generation)** · `dec:common:catalogue-generation` pn-common accepts only an explicit validated observation profile and carries no consumer vocabulary generator. Each consumer chooses how to produce its own immutable profile and admits its contents before installation (`dec:common:interfaces`); the validation contract is ``rule:cli:profile-validation`` in [cli-common's README](../../packages/cli-common/README.md).

**Fact (Consumer runtime handoff)** · `fact:common:runtime-handoff` The direct verification entry exports one fresh Cargo metadata file to all selected test steps, including protected-package tests. A non-entry runner uses its own selected metadata output; neither route may silently recover a compiled workspace path; the package contract is ``def:testkit:runtime-path`` in [pn-testkit's README](../../packages/testkit/README.md) (`dec:common:interfaces`).

**Decision (Owned namespacing)** · `dec:common:owned-namespacing` The pn-common crate names, PNCOMMON owner and existing PN_ environment inputs name support interfaces, not consumers. Event field keys are common schema; values identifying work come from checked caller inputs (`inv:common:no-consumer-knowledge`).

**Decision (Local linter identities)** · `dec:common:linter-identities` The four local declarations use pn-common.linter namespaces with the same configuration version and owner meanings. No former namespace alias remains, because each namespace identifies common's own checked configuration (`dec:common:owned-namespacing`).

**Decision (Local exposure rows)** · `dec:common:local-exposure-rows` The six fixture exposure rows are source-review inputs, not runtime permits. The existing discipline check joins each local label, path, function, method and fixture flag to a local justification and source site, refusing stale or unresolved rows; consumers own production custody (`dec:common:fixture-exits`).
