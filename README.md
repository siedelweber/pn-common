# pn-common · `guide:common:readme`

**Goal (Shared support crates)** · `goal:common:support` This repository owns cli-common, pn-environment-context and pn-testkit as a pinned support layer for independently reviewed consumers. The [extraction design](docs/design/extraction.md) explains the boundary, and the [guide](docs/extraction-guide.md) explains how to build and adopt it (`dec:common:dependency-direction`).

**Fact (Source)** · `fact:common:source` The initial implementation is extracted from peer-network-rs commit `5ed9532d24700ee4a3830c90c65d4514524e6119`; the public repository location is `https://github.com/siedelweber/pn-common`. Current support evidence belongs to locally admitted support contracts (`fact:common:policy-import`).

**Document (Crates)** · `guide:common:crates` `cli-common` owns command output and observation scaffolding, `pn-environment-context` owns parsed and guarded environment values, and `pn-testkit` owns reusable seeded and runtime-path test support. Their package READMEs state their contracts. Consumer domain policy remains with each consumer (`dec:common:dependency-direction`). The [PostgreSQL transport design](docs/design/postgresql.md) proposes an additional package, without changing these implemented boundaries (`guide:common:postgresql-design`).
