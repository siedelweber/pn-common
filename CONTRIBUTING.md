# Contributing · `guide:practice:contributing`

**Goal (Local reasons)** · `goal:practice:reasoned-changes` A change records the property it serves, its evidence, and its limit in the statement that owns it. A resolving citation locates a statement; it does not transfer a consumer's policy authority (`cav:practice:imported-citation`).

## Statements and owners · `sec:practice:statements`

**Rule (Statement form)** · `rule:practice:statement-form` Give each prose paragraph one non-structural label at its bold head. Titles, sections, lists, tables and fences use structural labels. Keep each Markdown paragraph, list item and table row on one source line, and choose a kind that matches the claim (`crit:practice:kind-fit`).

**Criterion (Kind fit)** · `crit:practice:kind-fit` Read a proposed statement for what it asks another reader to accept: a fact, premise, definition, requirement, choice, evidence or open question. If changing its kind leaves the meaning unchanged, revise the statement until its role is clear (`rule:practice:statement-form`).

**Rule (Preserve names)** · `rule:practice:preserve-names` Keep a label with its statement across a file move; rename only for a changed subject or meaning, and update citations together. CLICOMMON owns both cli-common and environment-context, TESTKIT owns pn-testkit, and PNCOMMON owns repository practice and gates (`fact:common:policy-import`).

**Fact (Policy import replacement)** · `fact:common:policy-import` The label checker reads locally owned declarations and admitted local citation routes. External provenance facts supply no current policy authority; local support contracts carry the mechanical guarantees that common claims (`cav:practice:imported-citation`).

**Caveat (Imported citation)** · `cav:practice:imported-citation` A resolving citation is a locator, not local adoption of another owner's statement. Domain observation, secret-role admission and application output policy remain with the consumer; common's mechanical support contracts require their own local reasons and evidence (`goal:practice:reasoned-changes`).

## Dependency direction · `sec:common:dependency-direction`

**Invariant (One-way support boundary)** · `inv:common:dependency-direction` pn-common has no direct or transitive Cargo dependency, through normal, development or build edges, on any package whose source is a repository that depends on pn-common directly or transitively through any dependency kind, and none of its build-generation inputs or tools is obtained from any such consumer repository. A build-generation input is a file or program read or executed while resolving, compiling, generating or testing Rust. Bytes committed and maintained in pn-common are pn-common's own inputs; no input is fetched, executed or read from any such consumer repository's checkout or forge. (`dec:common:dependency-direction`)

**Invariant (Consumer-independent support)** · `inv:common:no-consumer-knowledge` pn-common's active code, interfaces, tests, build inputs and normative records contain no built-in consumer identity, domain catalogue or consumer policy authority. Consumer-owned names and choices enter only through explicit validated interfaces, so adding or changing a consumer requires no change to common. Common imports no consumer labels as its normative basis and reads no consumer repository to build or verify support behavior. Names supplied as runtime data are not interpreted as named projects. The admitted-owner and build-input checks and substitution of unrelated synthetic profiles witness the selected boundary; review examines active code and records for concealed domain policy. Factual provenance is confined to (`cav:common:provenance-exception`), and common-owned namespacing remains common's own identity (`guide:common:crates`).

**Decision (Adopt the dependency boundary)** · `dec:common:dependency-direction` The project owner adopts (`inv:common:dependency-direction`) because a support repository must build from its own admitted inputs without a reverse dependency through a consumer. The locked all-kind source walk, configuration and static-input checks, declared runtime-path handoff, and isolated network-disabled gate jointly enforce the selected build; the admission record reviews source identities and aliases. These controls cover the reviewed selected graph and declared environment, while runtime probes sample paths and cannot discover every future consumer. Filesystem isolation is the entry's Bubblewrap allowlist (`ci/check.sh`): its probes sample paths and the reviewed mount list carries the general exclusion; the checkout and declared Cargo home are writable admitted inputs, and a static scan alone does not establish isolation.

**Rule (Invariant routes)** · `rule:practice:invariant-routes` An adopted invariant receives a route here when its location first appears, and that route is removed when the location retains none. The local routes are (`inv:common:dependency-direction`) and (`inv:common:no-consumer-knowledge`) here, and ``inv:cli:catalogue-keys`` in [cli-common's README](packages/cli-common/README.md).

**Rule (Assertions)** · `rule:practice:assertions` A debug assertion cites the adopted invariant it tests and has a deliberate failing control. A test establishes its selected condition and response, while review establishes whether those are the right premises (`rule:practice:invariant-routes`).

## Change and publication · `sec:practice:publication`

**Rule (Consumer notice)** · `rule:practice:consumer-notice` Before changing bytes, names, refusals, bounds or charges used by a known consumer, identify the pinned old behavior, proposed behavior, required adaptation and reviewed tree so that consumer can judge its own consequences (`goal:common:support`).

**Rule (Review and commit)** · `rule:practice:commit-writer` An independent reviewer examines the tree and writes the final message under the authorized maintainer identity. The author may propose a message, but cannot independently review its own change; publication waits for the reviewed tree and message to correspond (`rule:practice:consumer-notice`).

**Gate (Publication)** · `gate:practice:commit-publication` After the independently reviewed unsigned commit, an authorized maintainer signs and verifies tree, message and ordered-parent correspondence before publishing. Private preparation is not public availability, and later custody changes operational authority without changing package owners or labels (`rule:practice:commit-writer`).

**Gate (Local label check)** · `gate:practice:label-check` Run the deployed linter's `check --root .` and Markdown `fmt --check` on the tracked tree, then manually examine paragraph mints, kinds, routes and claim limits. A clean label check does not establish code behavior (`rule:practice:statement-form`).

**Rule (Current linter release)** · `rule:practice:linter-release` The caller supplies the latest published label-linter release through `LINTER_BIN`; the verification entry checks that the supplied path is executable and records its version and available provenance. Take up each release after one passing entry run with it; when a release refuses the tree, correct the tree and rerun rather than retaining an older checker. A lagging checker applies an older label calculus and postpones refusals, leaving contributor checks and the entry in disagreement (`gate:practice:label-check`).
