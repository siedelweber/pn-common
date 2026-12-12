# `cli-common` · `guide:clicommon:cli-common`

`cli-common` supplies command output and observation scaffolding to independently reviewed callers. Its local output and lifecycle contract states stdout, stderr, exit classes and data that must remain withheld (`rule:cli:output-lifecycle`).

The supplied minimal compiled version statement and three-form formatter, debug-only `PN_DEBUG_VERSION_DISABLE` setting and debug load warning are implemented. Each caller supplies and verifies its release tag or source revision at the build invocation (`rule:cli:output-lifecycle`).

Release may disable observation, debug requires it, and error mode delivers terminal errors only. Help and version are stdout results independent of observation, including on terminals; every completed stdout result is delivered whole with exit zero. Check modes without `--output=report` return three on differences with empty stdout and a fixed report-option hint; completed writes and report requests return zero. `--report-file` and `--stamp-file` remain reciprocal. An invalid profile refuses as usage with `observation_configuration` and exit 2 even when observation is disabled; in release, a valid disable setting beside a level refuses silently, while malformed disable settings attempt a public usage diagnostic (`rule:cli:profile-installation`), (`rule:cli:output-lifecycle`).

It is infrastructure, not policy about any particular subject. A helper binary receives its subjects as explicit arguments; shared scaffolding parses argv, emits machine-readable records, publishes outputs and records the declared observation labels.

## The output contract · `sec:clicommon:the-output-contract`

The current result route follows these rules; older examples elsewhere in this README describe a historical baseline only.

1. **Stdout carries result data only.** At most one JSON object plus a trailing newline. A side-effect command writes nothing to stdout.
2. **Diagnostics are JSON on stderr.** Usage errors, runtime failures and panic reports do not become successful results; help and version are requested JSON results on stdout.
3. **Exit classes follow the selected command.** `0` means completed success, `1` runtime failure, `2` usage refusal, and `3` a completed check with findings when no stdout report was requested.

The former terminal-stdout refusal below is historical; the current result route admits a terminal and still writes one complete JSON object on success:

```text
$ my-tool
{"schema":1,"command":"my-tool","kind":"tty_refusal","message":"stdout is a terminal; pipe to a file or another process","fields":{"type":"tty_refusal","exit_code":2,"stream":"stdout"}}
$ echo $?
2
```

The former help/version stderr example below is historical; the current help/version result is JSON on stdout with exit zero and no stderr diagnostic:

```text
$ my-tool --help 2>help.json >result.json
$ echo $?
0
$ cat result.json    # empty
$ head -c 60 help.json
{"schema":1,"command":"my-tool","kind":"help","message":"h
```

A usage-error constructor reports the clap error class. Parser-produced errors keep the clap error class and carry a closed message that names a declared option only where clap's own context names it; they carry no argv bytes:

```text
{"schema":1,"command":"my-tool","kind":"usage_error","message":"invalid command-line arguments","fields":{"type":"usage_error","exit_code":2,"clap_error_kind":"missing_required_argument"}}
```

## Quickstart · `sec:clicommon:quickstart`

A complete helper binary. `BaseArgs` contributes the shared `--debug` flag; `run_stdout_json_command` installs the JSON panic hook, initialises level-controlled JSON stderr observation, writes the returned value as the single JSON result object, and maps a returned error onto exit class 1 with its full public display text. The caller supplies a checked observation profile with three core roles and seven support sites.

```rust,no_run
// Compiled but not executed: `main` parses process argv and installs a
// process-wide panic hook, neither of which belongs in a test harness.
use std::process::ExitCode;

use clap::Parser;
use cli_common::{BaseArgs, parse_args_or_exit, run_stdout_json_command};
use cli_common::observation::{
    Attribution, CoreRoleBindings, DefinitionKey, ExportIdentity, ObservationProfile,
    OperationDefinition, SupportSite, SupportSiteBinding,
};
use serde::Serialize;

const COMMAND_NAME: &str = "word-count";
const ATTRIBUTION: Attribution = Attribution {
    execution_owner: "EXAMPLE",
    claim_owner: "EXAMPLE",
    claim_label: "claim:example:word-count",
    span_name: "example_support",
};
const OPERATIONS: [OperationDefinition; 3] = [
    OperationDefinition { key: DefinitionKey::new(0), output_name: "Command", attribution: ATTRIBUTION, metric_stem: "example_command", operation_names: &[] },
    OperationDefinition { key: DefinitionKey::new(1), output_name: "Bootstrap", attribution: ATTRIBUTION, metric_stem: "example_bootstrap", operation_names: &[] },
    OperationDefinition { key: DefinitionKey::new(2), output_name: "Child", attribution: ATTRIBUTION, metric_stem: "example_child", operation_names: &[] },
];
const SITES: [SupportSiteBinding; 7] = [
    SupportSiteBinding { site: SupportSite::CommandScope, attribution: ATTRIBUTION },
    SupportSiteBinding { site: SupportSite::Runner, attribution: ATTRIBUTION },
    SupportSiteBinding { site: SupportSite::Publication, attribution: ATTRIBUTION },
    SupportSiteBinding { site: SupportSite::Status, attribution: ATTRIBUTION },
    SupportSiteBinding { site: SupportSite::TraceEnvelope, attribution: ATTRIBUTION },
    SupportSiteBinding { site: SupportSite::MetricSummary, attribution: ATTRIBUTION },
    SupportSiteBinding { site: SupportSite::ExportDelivery, attribution: ATTRIBUTION },
];
static PROFILE: ObservationProfile = ObservationProfile {
    operations: &OPERATIONS,
    instruments: &[],
    selectors: &[],
    core: CoreRoleBindings { command: DefinitionKey::new(0), bootstrap: DefinitionKey::new(1), child: DefinitionKey::new(2) },
    sites: &SITES,
    export: ExportIdentity { service: "word-count", meter_scope: "word-count", tracer_scope: "word-count", delivery: ATTRIBUTION },
};

#[derive(Parser)]
#[command(name = "word-count", version, about = "Count words in a phrase")]
struct Args {
    #[command(flatten)]
    base: BaseArgs,

    /// The phrase to measure.
    #[arg(long, value_name = "TEXT")]
    phrase: String,
}

#[derive(Serialize)]
struct Report {
    schema: u32,
    words: usize,
}

fn main() -> ExitCode {
    // Installed before parsing: a panic anywhere in the process must
    // still fail closed with one JSON record, never Rust's text hook.
    cli_common::install_json_panic_hook(COMMAND_NAME);
    let args = parse_args_or_exit::<Args>();

    run_stdout_json_command(
        COMMAND_NAME,
        args.base.debug,
        tracing::Level::INFO,
        &PROFILE,
        || -> Result<Report, std::io::Error> {
            Ok(Report {
                schema: 1,
                words: args.phrase.split_whitespace().count(),
            })
        },
    )
}
```

Records are ordinary values, so their shape can be asserted directly:

```rust
use cli_common::{CommandExit, ControlPlaneRecord, ControlPlaneRecordKind};

let record = ControlPlaneRecord::usage_error("my-tool", "missing_required_argument");

assert_eq!(record.kind, ControlPlaneRecordKind::UsageError);
assert_eq!(record.message, "invalid command-line arguments");
assert_eq!(CommandExit::Usage.code(), 2);
```

## Public API tour · `sec:clicommon:public-api-tour`

The crate is a single flat module; `publication` is private and its published items are re-exported here.

### Exit classes · `sec:clicommon:exit-classes`

- `enum CommandExit { Success, Failure, Usage }` — `code(self) -> u8` (0/1/2), `exit_code(self) -> ExitCode`, `from_code(u8) -> Option<Self>`.
- `exit_with(exit: CommandExit) -> !` — terminate with that class.

### Control-plane records · `sec:clicommon:control-plane-records`

- `struct ControlPlaneRecord { schema, command, kind, message, fields }` — `schema` is always `CONTROL_PLANE_SCHEMA` (currently `1`).
- Constructors: `new`, `help`, `version`, `usage_error`, `tty_refusal`, `panic`, `status`, `diagnostic`. `usage_error` fixes its own message; the caller supplies only the clap error class.
- `enum ControlPlaneRecordKind { Help, Version, UsageError, TtyRefusal, Panic, Status, Diagnostic }` and the matching `enum ControlPlaneFields` payloads; `enum StandardStream { Stdout, Stderr }`.
- `emit_control_plane_record(&ControlPlaneRecord) -> io::Result<()>` — one JSON line on stderr under a process-wide write lock. Does not depend on `tracing`, so it is usable before a subscriber exists.
- `struct CliExit { record, exit }` — a record paired with the class to exit under; `new`, `exit_code`.

### Argument parsing · `sec:clicommon:argument-parsing`

- `version_exit_from(args, command, package, version, commit) -> Option<CliExit>` — reads arguments excluding argv0 and returns a successful version record only for a sole `--version`. Empty argv, `-V`, prefixes, assignments, separators and additional arguments do not match; non-UTF-8 arguments are compared without conversion. The caller supplies its own `CARGO_PKG_NAME` and `CARGO_PKG_VERSION`, with an optional compiled commit. The record's `command` identifies the entrypoint and `fields.version` is `PACKAGE VERSION`, followed by ` (commit HASH)` only when a commit is supplied.
- `version_or_exit(command, package, version, commit)` — the same reading over process argv, emitting one JSON line on stderr and exiting 0, or 1 if emission fails. Nonmatching argv returns normally. Hand parsers call before other argv reading or startup work. The host selects observation policy, then its debug-only version-query setting, attempts its load warning after acceptance, and returns the version through the origin runner.
- `parse_args_from<T: Parser, I, A>(args: I) -> Result<T, CliExit>` — clap help, version, and usage failures become a `CliExit` rather than clap's own text output. The caller writes the record and returns the exit code.
- `parse_args_or_exit<T: Parser>() -> T` — the same over process argv, emitting the record and exiting directly.
- `struct BaseArgs { pub debug: bool }` — flatten into a binary's `Args` with `#[command(flatten)]` to gain `--debug`.
- `struct CheckOutputArgs { pub report: Option<PathBuf>, pub stamp: Option<PathBuf> }` — the reciprocal `--report-file` / `--stamp-file` pair for checker binaries.

### Full content and secret carriers · `sec:clicommon:redaction`

The stable section label names the historical redaction contract; public-content observation supersedes it. In trace mode public values, including URL-shaped text, are recorded in full (`rule:cli:span-coverage`). `PrivateString` and `PrivateBytes` adopt already protected storage through checked `RoleId`, reveal only role and marker through Debug, and offer neither Display nor serialization. Their carrier borrow grants no exposure authority (`inv:cli:protected-carriers`).

**Invariant (Protected carriers)** · `inv:cli:protected-carriers` Wrapping already protected string or byte storage retains its protected carrier; Debug presents only a public role name and a marker, and neither Display nor serialization is supplied. Borrowing the carrier is not authority to disclose it. Classification, custody and every production exit belong to the consumer.

**Rule (Role catalogue)** · `rule:cli:role-catalogue` A caller supplies finite static public role names, checked before a `RoleId` can be made. Empty and duplicate names and a token from another checked catalogue are refused. A token classifies an already protected carrier and grants no disclosure authority; payload-derived names and caller Debug callbacks do not supply roles (`inv:cli:protected-carriers`).

**Caveat (Fixture parse read)** · `cav:cli:fixture-secret-parse-connection-1` The fixture parser borrows protected fixture bytes only until text and a temporary numeric port are parsed; its parser needs an ordinary byte slice, and no deployment input reaches this site (`inv:cli:protected-carriers`).

**Caveat (Fixture parse write)** · `cav:cli:fixture-secret-parse-connection-2` The fixture parser writes the temporary port into its protected aggregate through a mutable borrow ending at assignment; no carrier field setter exists (`inv:cli:protected-carriers`).

**Caveat (Fixture acquisition read)** · `cav:cli:fixture-secret-private-configuration-1` The fixture reader writes directly into the protected aggregate until read returns; its acquisition API needs mutable bytes (`inv:cli:protected-carriers`).

**Caveat (Fixture acquisition write)** · `cav:cli:fixture-secret-private-configuration-2` The fixture assigns a protected numeric port through a mutable borrow ending at assignment to establish a populated secret before failed parsing (`inv:cli:protected-carriers`).

**Caveat (Fixture preservation check)** · `cav:cli:fixture-secret-private-configuration-3` The failed fixture's protected port is borrowed only until comparison returns, so the control checks preservation without moving the aggregate (`inv:cli:protected-carriers`).

**Caveat (Fixture export check)** · `cav:cli:fixture-secret-send-1` The fixture export credential is borrowed only for comparison with the expected fixture token; the comparison API needs a string reference, and no deployment secret reaches this site (`inv:cli:protected-carriers`).

`observation::bootstrap(enabled, debug, default_level, profile)` belongs to the executable and returns a guard for a bounded final snapshot/drain. `Observation::current()` retrieves its optional context without initializing anything. `Observation::operation_key` obtains the installed profile's key for a declared definition, then `Observation::checked_operation` starts that context; `work_bytes`, `resources`, `progress` and `finish` account public work and terminal outcomes independently of trace filtering. Resources retain exact, estimated or unavailable accuracy, and duration is inclusive monotonic seconds. The local recorder admits finite metric names and outcomes; queue and sink loss never becomes a command failure. With `PN_OBSERVE_LEVEL` unset or `default`, only WARN/ERROR, command completion costs, metric summaries and observation status are emitted. `PN_OBSERVE_LEVEL=trace` enables full content and content-addressed artifacts; unknown values are refused by the bootstrap. Legacy verbosity arguments do not opt into payload persistence. The final status counts delivered records preceding that status and records lost, per process; stdout and exit are independent of delivery. The local export bridge and coverage are implemented; real services remain held.

A caller-selected environment-observation option is off by default, and executables without it deny environment observation. A successful whole-command parse fixes the decision once for the process. Denied Debug, JSON and span representations use `[environment withheld]`, as does each record's `process_id`; operational borrowing does not copy a value into ordinary observation. Selection does not change public domain fields, stdout or exit status. The panic hook emits a best-effort JSON record and exits class one with the available string message and location (`rule:environment:selection`).

**Definition (Observation profile)** · `def:cli:observation-profile` A caller supplies immutable operation definitions, instrument definitions, ordered span selectors, support-site bindings, core-role bindings and export identity as one `ObservationProfile`; common reads the checked value without a consumer catalogue or generator (`[PNCOMMON-inv:common:no-consumer-knowledge]`).

**Definition (Operation definition)** · `def:cli:operation-definition` Each checked operation key selects an explicit public name, execution and claim attribution, metric stem and finite operation-name vocabulary. An installed observer returns a key only for a definition declared in its checked profile and refuses an undeclared definition; the returned key belongs to that installed identity. The command, bootstrap and child roles refer to checked keys; output names are not derived from Rust type names (`def:cli:observation-profile`).

**Definition (Instrument definition)** · `def:cli:instrument-definition` An instrument supplies its stem, suffix, counter, gauge or histogram kind, unit, finite dimensions, outcome expansion and ordered finite bounds where applicable. A declared series need not have an operation selector; undeclared runtime series are refused and accounted as loss (`def:cli:observation-profile`).

**Definition (Span selection)** · `def:cli:span-selection` A selector joins exact string-recorded field predicates to one checked operation key under explicit precedence. Debug and Display renderings do not become string predicates, an unknown span selects nothing, and private command-root adoption precedes selector evaluation (`def:cli:operation-definition`).

**Rule (Profile validation)** · `rule:cli:profile-validation` Validate a profile before recorder, subscriber or exporter installation. Refuse empty identities, duplicate keys, unknown references, incompatible kinds or units, invalid bounds, inconsistent core or site bindings, ambiguous selectors and collisions of fully expanded metric names; a refused profile changes no installed observer (`def:cli:observation-profile`).

**Rule (Profile installation)** · `rule:cli:profile-installation` Capture the inert entry origin before parsing or installing hooks, then validate the supplied profile before creating any observer or command root. Consume the origin on one installation attempt and return a typed configuration refusal before any observation result when validation fails (`rule:cli:profile-validation`).

**Definition (Support-site binding)** · `def:cli:support-site-binding` Finite common site keys select supplied execution owners, claim owners and claim labels for declared support spans and events, and span names for the span sites. The seven baseline bindings are required; an optional `PublicationFailure` binding attributes the declared result-write ERROR and control-write WARN events separately from their `Publication` scopes, and omission uses the `Publication` attribution for those events. The event-only binding's span name is validated but unused. The failure events report `Publication` writes after those scopes close, inside the enclosing `Runner` or `CommandScope` scope. Span sites use stable registered callsites and the two failure events retain their static callsites; a binding declares no additional event or consumer operation and grants no disclosure capability (`def:cli:observation-profile`).

**Definition (Export identity)** · `def:cli:export-identity` An installed profile supplies service, meter-scope and tracer-scope names and export-delivery attribution; the bridge has no consumer default, while bounded delivery and loss accounting remain common mechanics (`def:cli:observation-profile`).

**Invariant (Observation independence)** · `inv:cli:observation-independence` Observation callbacks, clocks, filters, losses and exporter responses do not choose a caller's binding result or provide its computation inputs. Missing delivery proves no absence of work, and accounting cannot turn an incomplete computation into a verdict (`def:cli:observation-profile`).

**Rule (Bounded observation)** · `rule:cli:bounded-observation` The recorder admits only declared finite series and labels, bounds retained records and queues, reports loss or unavailability explicitly, and does not infer exact totals from sampled traces. Observation does not recursively record its own delivery (`inv:cli:observation-independence`).

**Rule (Span coverage)** · `rule:cli:span-coverage` Every public cli-common operation executes inside its declared span. An item without a directly instrumented span documents why its enclosing boundary and executed witness cover it; observation and protected-carrier primitives do not recursively observe themselves. Public content that the observer admits, including error text, is recorded whole without rewriting, subject to the separate protected-carrier and environment boundaries (`inv:cli:observation-independence`), (`rule:cli:output-lifecycle`).

**Rule (Output lifecycle)** · `rule:cli:output-lifecycle` Public result and diagnostic streams, exit classes, selected emission modes, whole-result publication, first-origin capture, private root adoption and terminal errors remain common scaffolding; the caller supplies its evaluator, report and domain outcome (`inv:cli:observation-independence`).

**Definition (Output adapters)** · `def:cli:output-adapters` A typed environment-guarded route selects protected result publication, while a typed check/write route selects report, finding and stamp behavior. Reciprocal paths and incomplete routes refuse before evaluation; a stamp follows admitted success and published report bytes (`rule:cli:output-lifecycle`).

**Fact (Syntax census)** · `fact:cli:syntax-census` The observation census example checks the syntactic shape and finite declaration of instrumentation sites; it does not prove runtime recording, secret flow or a consumer's semantic correspondence (`rule:cli:bounded-observation`).

### Process scaffolding · `sec:clicommon:process-scaffolding`

- `install_json_panic_hook(command_name: &str)` — replaces Rust's text panic hook with one best-effort JSON record, then exits class 1.
- `tracing_filter(debug: bool, default_level: tracing::Level) -> TracingFilter` — resolves the directive with `RUST_LOG` first, then `--debug`, then the supplied default; the chosen `TracingFilterSource` is reported.
- `init_json_tracing`, `try_init_json_tracing`, `init_json_tracing_with_debug`, `try_init_json_tracing_with_debug` — JSON subscriber on stderr. The `try_` forms return `false` when a subscriber is already installed.
- `stdout_tty_refusal_record(&str) -> Option<ControlPlaneRecord>` and `refuse_if_stdout_is_tty(&str)` — the terminal check as a value, and as an emit-and-exit.
- `emit<T: Serialize>(&T) -> io::Result<()>` — one JSON object plus a trailing newline on stdout.

### Runners · `sec:clicommon:runners`

Each installs the panic hook and the shared observation bootstrap before running the closure; debug affects trace delivery, never public payload inclusion.

- `run_stdout_json_command(name, debug, default_level, profile, run) -> ExitCode` — emits the closure's `Ok` value.
- `run_no_stdout_command(name, debug, default_level, profile, run) -> ExitCode` — side-effect command; deliberately performs **no** TTY refusal because it produces no stdout result data.
- `run_no_stdout_command_async(...) -> ExitCode` — the same, awaiting a returned future.
- `run_check_command(name, debug, default_level, profile, &CheckOutputArgs, run) -> ExitCode` — the checker modes in (`sec:clicommon:output-roles-and-stamps`); the closure returns `CheckOutcome { report, clean }` so a completed check with findings exits 3, publishes its report and leaves the stamp untouched.

Capture `EntryOrigin::capture(profile)` as the first executable-controlled action, before parsing or hook installation; it reads only the monotonic clock and remains inert until one installation attempt. Preparation parses the whole command, terminal preparation skips work, and accepted installation validates the profile before recorder or subscriber creation. The private command-root lease transfers the prefix start and id once, so an adopted command span adds no second operation; invalid configuration refuses as usage while observer unavailability leaves the selected public result intact. Focused controls witness exact instant transfer, private adoption, callback ordering and terminal refusal; caller lifecycle and process barriers remain with each caller (`rule:cli:profile-installation`).

`OriginCallbackOutcome<Output, Error>` is the opt-in callback result with `Success(Output)`, `TerminalRefusal(ControlPlaneRecord)` and `RuntimeFailure(Error)` alternatives. `run_stdout_json_command_from_origin_with_load_outcome(origin, name, debug, default_level, prepare, load, run) -> ExitCode` shares the existing origin root and order; `run_guarded_stdout_json_command_from_origin_with_load_outcome(origin, name, settings, prepare, load, run) -> ExitCode` gives the same callback outcomes to the guarded environment and publication route. An explicit refusal emits the supplied public control record under the selected observation policy, produces no stdout result, completes the root as Refusal and returns status two. Help, version, status and panic records cannot serve as callback refusals: supplying one fails the callback route with status one and no stdout result. Existing `Result` callback runners keep their mapping.

### Output roles and stamps · `sec:clicommon:output-roles-and-stamps`

- `destination_identity(&Path) -> DestinationIdentity` — lexical normalisation to an absolute path (relative paths resolve against the process working directory). Not canonicalisation: no symlink resolution, no device or inode comparison.
- `ensure_distinct_outputs(&[(&str, &Path)]) -> Result<(), AliasedOutputs>` — refuses two output roles naming one destination, before any semantic work or file mutation.
- `struct AliasedOutputs { first, second }` — the offending role pair.
- `touch_stamp(&Path) -> io::Result<()>` — create an empty stamp, or re-date an existing empty one. An existing **nonempty** stamp is refused rather than truncated.
- `finish_check_command(name, &CheckOutputArgs, &report) -> Result<(), CheckResultError>` — publishes a successful check result under the active mode.
- `enum CheckResultError { TtyRefusal, InvalidMode, Io, AliasedOutputs }`.

A checker runs in one of exactly two modes:

- **direct** (neither `--report-file` nor `--stamp-file`): the JSON report goes to stdout, refused on a terminal, and no stamp is touched;
- **build** (both): the report is published compare-if-changed to its explicit path and only then is the stamp touched, so a failed report write never leaves a fresh success stamp. Stdout stays empty.

A completed dirty check publishes its report and exits three without touching the stamp; a report-request route returns zero with the whole report, and completed writes return zero. The explicit file pair is reciprocal, keeps stdout empty and stamps only a clean verdict after report publication. An incomplete command exits one and publishes no verdict (`def:cli:output-adapters`).

`clap` enforces the reciprocal requirement, so a lone `--report-file` or `--stamp-file` is a usage error before the command runs. The implemented spellings are --report-file and --stamp-file, with no old-name aliases; the pair conflicts with --output=report. The API fields above retain their names while the parser and its consumers use the new flags.

### Publication · `sec:clicommon:publication`

- `enum PublicationMode { Public, Executable }` — `octal(self) -> u32` yields `0o644` / `0o755`.
- `set_publication_mode(&File, PublicationMode) -> io::Result<()>` — applied exactly, not masked by the umask, before a staged file is renamed into place.
- `struct PublicationAsset<'a> { role, path, bytes }` — one output of a multi-output command; `role` is a stable diagnostic name, never file contents.
- `publish_batch(&[PublicationAsset]) -> Result<Vec<PublicationResult>, BatchPublicationError>` — derives, compares, and stages **every** member before the first rename, so a staging failure changes no destination.
- `struct PublicationChange { bytes_changed, mode_changed }` with `unchanged(self) -> bool`, and `struct PublicationResult { role, path, change }` in input order.
- `enum BatchPublicationError { AliasedOutputs, Stage, Publish }`.

Publication freshness has two components: bytes **and** mode. A destination whose bytes are current but whose mode is wrong is repaired in place, leaving the bytes and their modification time untouched, and the repair is reported separately so it is never mistaken for new content.

## Error handling · `sec:clicommon:error-handling`

Fallible entry points return `io::Result` (`emit`, `emit_control_plane_record`, `touch_stamp`, `set_publication_mode`) or a typed error: `CliExit` for parse control flow, `AliasedOutputs` for role collisions, `CheckResultError` for check publication, and `BatchPublicationError` for batch publication. The batch variants say how far the operation got: `AliasedOutputs` before any filesystem effect, `Stage` with every final destination untouched, and `Publish` after staging succeeded, where earlier members of the batch may already carry new bytes.

Tool runners retain full error Display. Guarded result-publication routes bind I/O errors to the caller's selected environment capability before the ERROR record, while caller-owned causes and rendering select public error content. A completed shared writer and control stderr branch retain their fixed outcome fields without error text; a failed guarded control delivery uses the same selection. A Display bound does not classify an error, and no shared scrubber repairs an unprotected operand (`def:cli:output-adapters`).

Atomicity limits are stated, not implied. `publish_batch` performs all staging before the first rename, but multiple renames are not one filesystem transaction: a failure partway leaves a partial publication, the command fails, and the next successful run repairs the set.

## What this crate deliberately does not do · `sec:clicommon:what-this-crate-deliberately-does-not-do`

- **No human-readable output mode.** There is no `--format=text`, no pretty printer, and no partially structured mode. Prose on stdout would break the contract even for a successful run.
- **Closed usage diagnostics.** Usage errors keep their class and exit 2 and name a declared option where clap identifies one; the supplied arguments and their values are never written. Private inputs require typed acquisition boundaries; command-line strings are launch settings, not secret carriers.
- **Panic payloads.** The hook includes available string payloads before parsing and inside a protected loan; arbitrary non-string payloads have no Debug representation (`rule:cli:output-lifecycle`).
- **No filesystem identity claims.** `destination_identity` is lexical. It catches two roles spelled differently for one destination; it makes no claim about symlinks, hard links, mounts, or a host replacing a path between the check and the write.
- **No path discovery.** Nothing here resolves a repository path from a compiled location; subjects arrive as arguments.
- **No transactional multi-file publication.** See the atomicity limit above.

## Claim areas · `sec:clicommon:areas`

**Section (cli)** · `sec:clicommon:area-cli` If shared CLI claims fail, callers can misclassify exits, expose secrets in control records, or publish incorrect report bytes, permissions and success stamps.

## Compiled operation catalogue · `sec:cli:catalogue`

**Invariant (Catalogue keys)** · `inv:cli:catalogue-keys` Within one selected compiled operation catalogue, each name is nonempty and unique, and its constructed instrument keys (the name, outcome and operation key of each declared series) are distinct for the selected outcomes and measures. (`dec:cli:catalogue-keys`)

**Decision (Adopt catalogue keys)** · `dec:cli:catalogue-keys` The project owner adopts (`inv:cli:catalogue-keys`) because bounded preallocation and exact lookup require an unambiguous series set. Profile validation refuses empty or duplicate names and fully expanded instrument-name collisions before installation; a labelled first-use debug assertion checks constructed keys, with deliberate collision and finite-profile controls. An empty profile is refused because the command, bootstrap and child core roles need declared operation keys; no permanent operation count is prescribed.
