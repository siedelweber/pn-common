# Environment context · `guide:environment:context`

This library holds the selected environment decision and the values bound to it under (`rule:environment:selection`). Denied values format and serialize as the fixed withheld marker without invoking the value's formatter or serializer. Operational borrowing does not grant observation.

The optional parse feature supplies the shared option and full-command parser. Only successful parsing reaches private process completion; failed parsing leaves the decision uncompleted, and the first completed decision is retained. cli-common owns dispatch and error presentation. Each caller reviews any additional successful parser under (`rule:environment:selection`).

The test-support feature supplies an isolated allowed-selection witness under (`rule:environment:selection`). It does not complete or reset the process decision. No normal or build edge and no production feature enables it; package-scoped production selections omit it. The library owns no logger, secret carrier, command result or domain value.

**Rule (Environment selection)** · `rule:environment:selection` Only a successful whole-command parse completes the private process decision, and the first completed decision is retained. Denied formatting and serialization never invoke the operand, and operational borrowing grants no observation. The development-only allowed-selection witness neither completes nor resets process state; no public bypass is offered (`guide:environment:context`).
