# PostgreSQL transport design · `guide:common:postgresql-design`

**Proposal (Disposition)** · `proposal:common:postgresql-disposition` Review `pn-postgresql` as an additive support package under (`goal:common:support`); this document proposes contracts and implementation evidence, and adopts none of them. The existing packages, interfaces, refusal precedence and published contracts remain the release baseline. A design commit supplies no executable transport and establishes no build or service result. The package boundary records link this proposal without claiming a fourth implemented package (`goal:practice:reasoned-changes`).

## Boundary · `sec:common:postgresql-boundary`

**Proposal (Transport ownership)** · `proposal:common:postgresql-ownership` Own real PostgreSQL startup, SCRAM-SHA-256 sequencing, protected connection acquisition, the public placeholder startup seen by an unmodified driver, cancellation-capability substitution, bounded frame relay, first server-error capture and closed error questions in `pn-postgresql`. A connection's secrets need not enter an ordinary driver configuration to use the driver's statement machinery. This is reusable mechanical support under (`goal:common:support`), with consumer choices supplied through checked interfaces as required by (`inv:common:no-consumer-knowledge`). Common decides neither which account to use nor what any stored value means.

**Proposal (Consumer ownership)** · `proposal:common:postgresql-consumer-boundary` Leave input selection and opening, environment names, command cases, admission policy, credential provenance, public observation identities, secret-role catalogues and arithmetic-provider selection with each consumer. Keep the consumer's statement wrapper, request serialization, SQL, data interpretation, transaction-outcome policy, retry decisions and persistence admission on that side. The consumer wraps the driver and common's transport guard in its own session; common's session is solely transport lifecycle. This separation follows (`inv:common:no-consumer-knowledge`) from the support goal: a shared proxy cannot decide a caller's storage semantics.

**Proposal (Initial protocol profile)** · `proposal:common:postgresql-initial-profile` Limit the initial profile to protocol 3.0, Unix sockets or numeric TCP endpoints, an already secured connection path selected by the consumer, SCRAM-SHA-256 without channel binding, and printable ASCII passwords. Startup admits exactly one declared server edition, initially `19rc1`, recorded in the proposed common-owned `packages/postgresql/postgresql-target.txt`; any other `server_version` value is refused with `UnclassifiedParameter`. Changing that declaration requires the native service evidence in (`proposal:common:postgresql-native-evidence`) and renewed parameter-vocabulary review. No DNS, ambient connection defaults, prompting, cleartext-password authentication, MD5, TLS negotiation or automatic fallback is supplied. Held TLS and secret-bearing application traffic are outside this proposal. Ordinary frame relay is not a private application-data channel. These limits make the support claim testable under (`goal:practice:reasoned-changes`); transport selection does not prove that the selected path is secured.

**Proposal (Wire and work bounds)** · `proposal:common:postgresql-bounds` Preserve the 1,048,576-byte protected acquisition allocation, refusing an input that fills it before EOF, the 1,048,576-byte frame-payload ceiling, placeholder startup lengths 4 through 1,024, a 65,536-byte duplex buffer and SCRAM iterations 4,096 through 600,000. Keep two derivation permits process-wide, with the blocking job owning its password and permit until actual completion even when its waiter is cancelled. Actual startup supplies user and database plus UTF8, UTC, ISO MDY, postgres interval style, empty application name and the fixed search path; observe the real exchange before filtering. Keep the finite public parameter-value vocabulary, with unrecognized values guarded, and remove `session_authorization` from the driver-facing stream after observing it under the environment selection. Retain the eight-byte backend key in protected storage, give the driver the public PID/key pair 1/2 and substitute the real capability only in the 16-byte cancellation packet. These bounded mechanisms support (`goal:common:support`); widening any bound or vocabulary needs evidence and notice under (`rule:practice:consumer-notice`).

## Acquisition and interface · `sec:common:postgresql-interface`

**Proposal (One acquisition owner)** · `proposal:common:postgresql-acquisition` Move the bounded reader, protected buffer and connection-only JSON decoder together into `pn-postgresql`; maintain no consumer copy of that helper. The consumer checks its own absent, unknown or held selection before opening or reading its chosen input, then lends a `Read` implementation to common. Common names no file, descriptor, environment variable or input-selection policy. The neutral schema has exactly six string fields: `transport`, `endpoint`, `port`, `user`, `password`, `database`. The parser rejects duplicates, unknown or absent fields, trailing input, malformed escapes and isolated surrogates. PostgreSQL connection vocabulary is protocol data, not a consumer domain catalogue. Keeping its protected acquisition with the transport gives the support boundary a complete owner under (`goal:common:support`) and (`inv:common:no-consumer-knowledge`).

**Proposal (Ownership seam)** · `proposal:common:postgresql-password-seam` Allocate input directly as a private bounded `SecretBox<[u8]>`; lend its remaining capacity only to the current `Read::read` call. The private decoder borrows that allocation for parsing, decodes the password into protected temporary storage, validates it and separates a final protected password from guarded connection settings. The existing internal protected-to-protected parser copies remain within this one helper; none is added at the crate seam. After parsing, drop the input, decoded temporary and aggregate. Return an opaque acquired connection owning the final allocation and its used length. Moving that value, or moving its parts into `connect`, transfers the allocation itself without exposing or recopying password bytes. Common validates the password once during acquisition; a consumer cannot manufacture an unchecked password or mutate it. Move the original owned password directly into the blocking derivation job without a working-copy recopy; the job drops it when derivation ends and owns it through actual completion even if its waiter is cancelled. Connection settings remain separate, and only endpoint fields are retained for cancellation. Rejection, unwinding and abandoned ownership drop each protected allocation. This proposes common's first production loan custody, derived from (`goal:common:support`), not authorized by the current fixture-only decisions. Adoption must amend (`dec:common:local-exposure-rows`) and (`dec:common:fixture-exits`) for the relocated loans and review `ProtectedPassword` as a carrier under (`dec:common:role-adjudication`). The relocation adds no system secret exit; removing the obsolete password-copy loan is reconciled explicitly.

**Proposal (Credential API)** · `proposal:common:postgresql-credential-api` Use the following signature sketch; private fields and omitted bodies indicate proposed API, not compilable implementation. `EnvironmentValue` and `EnvironmentSelection` are pn-environment-context types re-exported by cli-common. An acquired password has no `Clone`, `Display`, serialization, raw-byte constructor, byte accessor, dereference or general expose callback. `into_parts` moves ownership without borrowing secret bytes; `connect` accepts these consumer-supplied settings and protected password by value. Common checks settings under operational environment borrowing, which grants no observation. A local wrapper can preserve its existing configuration Debug representation using guarded settings and a fixed redaction marker. This follows the guarded-value responsibilities of (`dec:common:interfaces`) and the independent-input boundary of (`inv:common:no-consumer-knowledge`).

```rust
// listing:common:postgresql-credential-api
use std::{io::Read, sync::Arc};
use cli_common::observation::{EnvironmentSelection, EnvironmentValue};
use secrecy::SecretBox;

pub struct ProtectedPassword { /* private protected storage and used length */ }
pub struct AcquiredConnection { /* private settings and password */ }
pub struct ConnectionSettings {
    pub transport: EnvironmentValue<Vec<u8>>,
    pub endpoint: EnvironmentValue<Vec<u8>>,
    pub port: EnvironmentValue<Vec<u8>>,
    pub user: EnvironmentValue<Vec<u8>>,
    pub database: EnvironmentValue<Vec<u8>>,
}
pub fn acquire(
    reader: &mut impl Read,
    selection: EnvironmentSelection,
    bindings: &CheckedPgBindings,
) -> Result<AcquiredConnection, SupplyRefusal>;
impl AcquiredConnection {
    pub fn into_parts(self) -> (ConnectionSettings, ProtectedPassword);
}
pub async fn connect(
    settings: ConnectionSettings,
    password: ProtectedPassword,
    arithmetic: Arc<dyn ScramArithmetic>,
    bindings: CheckedPgBindings,
) -> Result<Session, ConnectFailure>;
```

**Proposal (Arithmetic boundary)** · `proposal:common:postgresql-arithmetic` Require the consumer to implement the small arithmetic trait below. Common owns nonce generation, attribute grammar, transcript order, proof assembly, server-signature verification and work admission; the provider owns PBKDF2, key MAC and stored-key arithmetic. Protected references cross the boundary directly; the provider's reviewed primitive adapter owns the necessary primitive loans, without an intervening ordinary-byte bridge. Password storage and used length are borrowed only during `derive`; `mac` borrows a protected 32-byte key and public message; `stored_key` borrows a protected client key. Outputs are preallocated protected 32-byte buffers. The provider returns only a fieldless refusal, keeps no borrowed data and no output copy, and erases its temporary secret state. These obligations derive from reusable support and (`inv:common:dependency-direction`): common can test against its own provider without a reverse repository edge. Rust signatures alone cannot prove erasure, constant-time behavior, absence of hidden copies or panic secrecy; provider review and vector/temporary-state evidence remain required.

```rust
// listing:common:postgresql-arithmetic-api
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PrimitiveRefusal { Rejected }
pub trait ScramArithmetic: Send + Sync + 'static {
    fn derive(
        &self,
        password: &SecretBox<[u8]>,
        used: usize,
        salt: &[u8],
        iterations: u32,
        output: &mut SecretBox<[u8; 32]>,
    ) -> Result<(), PrimitiveRefusal>;
    fn mac(
        &self,
        key: &SecretBox<[u8; 32]>,
        message: &[u8],
        output: &mut SecretBox<[u8; 32]>,
    ) -> Result<(), PrimitiveRefusal>;
    fn stored_key(
        &self,
        client_key: &SecretBox<[u8; 32]>,
        output: &mut SecretBox<[u8; 32]>,
    ) -> Result<(), PrimitiveRefusal>;
}
```

**Proposal (Session split)** · `proposal:common:postgresql-session` Let `Session::into_parts` move out the unmodified driver client and a transport guard exactly once. The guard owns relay tasks, cancellation capability, the first closed server-error slot, retained guarded diagnostics and completion signals. The consumer's statement wrapper owns the client, and its request serialization distinguishes idle, in-flight and retired application work. The consumer clears/takes the error slot before a request and takes it after failure under that serialization, and does not attribute a stale response to another request. Common does not infer a storage outcome when no server error arrived. Dropping the guard aborts its relay tasks; no new orderly-finish API or additional teardown observation is proposed. This is a lifecycle interface derived from (`goal:common:support`), not an application transaction protocol.

```rust
// listing:common:postgresql-session-api
pub struct Session { /* private client and transport guard */ }
pub struct TransportGuard { /* private task and capability ownership */ }
pub struct PrivateDiagnostic { /* private retained diagnostic bytes */ }
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConnectFailure {
    Supply(SupplyRefusal), Transport(TransportFailure), Server(ServerError),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TransportFailure {
    RepresentationLimit, NumericEndpointRequired, Transport, Protocol,
    Cleartext, Md5, Gss, Sspi, Kerberos, PrematureAuthenticationOk,
    UnsupportedAuthentication, ScramFormat, ScramIterations, ServerNonce,
    ServerSignature, Entropy, DriverHandoff, PrivateDiagnostic,
    UnclassifiedParameter, Cancellation,
}
pub struct SessionEnd { /* cloned watch receiver, no probe or keepalive */ }
impl Session {
    pub fn into_parts(self) -> (tokio_postgres::Client, TransportGuard);
}
impl TransportGuard {
    pub fn take_server_error(&self) -> Option<ServerError>;
    pub fn private_diagnostics(&self) -> Result<Vec<PrivateDiagnostic>, TransportFailure>;
    pub fn last_refusal(&self) -> Option<ConnectFailure>;
    pub fn end_observer(&self) -> SessionEnd;
    pub async fn cancel(&self) -> Result<(), TransportFailure>;
}
impl SessionEnd {
    pub async fn wait(&mut self) -> Option<ConnectFailure>;
}
```

**Proposal (Lifecycle and refusal correspondence)** · `proposal:common:postgresql-lifecycle-correspondence` Preserve each distinct transport refusal in the signature above; a new Rust wrapper is not permission to change the recorded return representation. Record the existing leaf refusal and result shape at registered sites, with fixed common mechanical spellings, and let the consumer translate typed refusals into its local public error type without losing distinctions. Provider rejection maps to the existing bounded SCRAM-format refusal. The take-all diagnostic operation moves out the retained vector under its lock, refusing poisoned ownership; it does not clone diagnostic bytes or borrow through an unlocked mutex. `PrivateDiagnostic` retains its existing byte-oriented Debug and lacks Display/serialization: it is not a secret container, and its observation uses the selected environment guard. Session-end observers retain the first result across late registration, cancelled waits and repeated waits; waiting neither queries nor cancels the session. A pre-proof server error remains the configured peer's claim, not authenticated evidence. These limits and correspondence obligations derive from (`goal:practice:reasoned-changes`) and (`rule:practice:consumer-notice`).

**Proposal (Supply refusals)** · `proposal:common:postgresql-refusals` Check observation and public placeholder bindings before reader activity, endpoint opening or background work, even with observation off. Acquisition refuses I/O, allocation/representation overflow, invalid JSON, duplicate/unknown/missing fields, invalid Unicode, NUL, empty endpoint/user/database, unsupported transport, nondecimal or zero/out-of-range port and nonprintable-ASCII password. Connection checking returns `ConnectFailure::Transport(TransportFailure::NumericEndpointRequired)` for a nonnumeric TCP endpoint and `ConnectFailure::Supply(SupplyRefusal::ConfigurationSyntax)` for a non-UTF-8 endpoint or invalid port spelling, including non-UTF-8, nondecimal, zero or out-of-range ports. Other malformed public settings that acquisition cannot produce, including unsupported transport, NUL or empty required fields, also return `ConfigurationSyntax`; there is no separate `Endpoint` refusal. Incompatible profile identity returns `SupplyRefusal::Profile`. Perform these checks before opening the socket, preserving the existing leaf refusal representations; operating-system failures opening a valid endpoint remain `Transport`. No ambient fallback is tried. The opaque password cannot have a caller-forged length, and private buffer operations still reject out-of-range lengths and checked-add overflow. Malformed or out-of-order wire messages, unsupported authentication, nonce mismatch, bad salt/base64, excessive iterations, wrong server signature and incomplete authentication are protocol/authentication refusals, not supply retries. Fieldless refusals carry no input, parser text or raw error source; raw errors follow the guarded observation route. Preserve consumer-side selection refusal precedence before these checks. This derives from bounded support under (`goal:common:support`) and the notice requirement (`rule:practice:consumer-notice`).

```rust
// listing:common:postgresql-refusal-api
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SupplyRefusal {
    Profile, MissingSite, DuplicateSite, ForeignKey, ForeignRole,
    Schema, PublicIdentity, Placeholder, ConfigurationIo,
    RepresentationLimit, ConfigurationSyntax,
}
```

## Checked observation · `sec:common:postgresql-observation`

**Proposal (Additive binding extension)** · `proposal:common:postgresql-bindings` Extend the existing cli-common profile/callsite owner with a checked extension-registration path and use it from `pn-postgresql`; do not add mandatory members to the public `SupportSite` enum, change `SupportSite::ALL`, add fields to existing public profile structs or relax baseline validation. `check_bindings` accepts an existing `CheckedProfile`, its operation definition keys, the existing role catalogue and public declarations, resolving them once to profile-bound operation keys and catalogue-bound `RoleId` values. It returns an opaque immutable binding set. Common-owned site identifiers name mechanical activities, not output identities. Supplied metadata carries attribution, operation/source-item strings, span and event-origin names, fixed completion messages, public argument descriptions and optional public case values. The same owner registers bounded static callsites with the exact field schema, level, parentage and interest handling of each site; no second subscriber, profile validator or exporter is introduced. This derives from (`goal:common:support`) through the checked-profile mechanism proposed and subsequently admitted in (`proposal:common:observation-profile`) and (`proposal:common:support-site-bindings`), while preserving (`inv:common:no-consumer-knowledge`).

```rust
// listing:common:postgresql-observation-api
use cli_common::observation::{Attribution, CheckedProfile, OperationKey};
use cli_common::secrets::{RoleCatalogue, RoleId};
pub enum PgSite {
    Acquire, Connect, Startup, Authentication, Derivation,
    Relay, Frame, Parameter, Cancel, RawFailure, Completion, TaskEnd,
}
pub struct PgSiteBinding {
    pub site: PgSite,
    pub operation: OperationKey,
    pub attribution: Attribution,
    pub source_item: &'static str,
    pub event_origin: &'static str,
    pub argument_description: &'static str,
    pub completion_warning: Option<&'static str>,
    pub public_case: Option<&'static str>,
}
pub struct PublicStartup {
    pub user: &'static str,
    pub database: &'static str,
}
pub struct PgBindingSupply {
    pub sites: &'static [PgSiteBinding],
    pub roles: &'static RoleCatalogue,
    pub transport_role: RoleId,
    pub placeholder: PublicStartup,
}
pub struct CheckedPgBindings { /* private checked keys and registered sites */ }
pub fn check_bindings(
    profile: CheckedProfile,
    supply: &'static PgBindingSupply,
) -> Result<CheckedPgBindings, SupplyRefusal>;
```

**Proposal (Binding validation and granularity)** · `proposal:common:postgresql-binding-checks` Treat the sketch's sites as families: implementation enumerates every distinct inherited callsite and requires one declaration per concrete site, including separate operation boundaries and completion/error events within a family. Missing or duplicate sites, keys from another profile, roles from another catalogue, empty identities, excessive or NUL-containing placeholder names, wrong field schemas and incompatible operation dimensions are refused. Reuse existing checks for duplicate operations, unknown references, inconsistent core sites, instrument kind/unit/bounds, ambiguous selectors and expanded-name collisions. The extension cannot mutate a checked profile or give callers an unchecked emitter; it resolves through the existing owner. Fixed server-error sentences are not supplied bindings. Keep the driver's public placeholder independent of real credentials, with complete startup length checked before use. Validate once and bound the registered sites; repeated calls do not leak unbounded static callsites. This supports independently reviewed consumer input under (`inv:common:no-consumer-knowledge`); validation proves structural consistency, not truthfulness of a supplied public identity.

**Proposal (Observation correspondence)** · `proposal:common:postgresql-observation-output` Preserve real-frame observation before filtering and never emit a second event for the placeholder exchange. Preserve direction, operation, frame kind, compact payload, startup protocol/fixed pairs and guarded user/database, parameter name and guarded value, cancellation code and role/marker without capability bytes or length, and SCRAM nonce, salt, iteration count, transcript, proof and server signature. Preserve raw-failure form/kind/place/error/outcome, completion return/outcome/warning, selected case fields, event origins, selected spans, levels, parentage and metric charges. An operational environment borrow is not a formatting permission; denied formatting never invokes the operand. Keep secret Debug as role plus redaction, with no length or bytes. The local wrapper retains observed error-question boundaries and the domain effect event, avoiding duplicate spans from pure common getters. The only proposed semantic output difference is the closed error sentences below; source coordinates truthfully change with source location, and uncontrolled timings remain nondeterministic. This makes the notice of (`rule:practice:consumer-notice`) concrete without turning a consumer's vocabulary into common policy.

## Closed server errors · `sec:common:postgresql-errors`

**Proposal (Value model and questions)** · `proposal:common:postgresql-error-model` Preserve two forms and fourteen causes. `Failed` means the failing operation's transactional changes did not commit; it is not a promise about earlier commands in a multi-statement string, previously committed transactions, sequences or external side effects. `Uncertain` means that, if an operation was sent, its outcome must be established before replay; it also represents connection-phase failures before any operation was sent. `took_no_effect` retains that scoped transactional meaning. `retry` states the earliest condition suggested by the cause, not permission to replay an uncertain or non-idempotent operation. `concern` identifies where to investigate, not blame or a storage interpretation. Both forms return the same cause-specific retry and concern. A consumer receives only these closed values from the error slot; the type exposes no SQLSTATE, severity, server text, relation name or raw diagnostic. This derives from (`goal:common:support`): useful protocol answers can be reusable without a domain outcome policy.

```rust
// listing:common:postgresql-error-api
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ServerError { Failed(Cause), Uncertain(Cause) }
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Cause {
    ConstraintViolation, Conflict, Cancelled, Terminated, Unavailable,
    Resources, ReadOnly, LoginRejected, PermissionDenied, Misconfigured,
    StatementRejected, ServerFault, StorageDamaged, Unrecognized,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Retry { Immediately, AfterWait, AfterChange }
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Concern { StoredData, OtherSessions, Operator, Server,
    ServerResources, Deployment, Host, Unknown }
impl ServerError {
    pub fn cause(self) -> Cause;
    pub fn took_no_effect(self) -> bool;
    pub fn retry(self) -> Retry;
    pub fn concern(self) -> Concern;
    pub fn sentence(self) -> &'static str;
}
// Display writes exactly sentence(); these pure getters emit no observation.
```

**Proposal (Generic value meanings)** · `proposal:common:postgresql-value-meanings` Give the unchanged closed values the generic meanings below, derived from (`goal:common:support`): the caller needs bounded protocol guidance without inherited application premises. Causes classify reported conditions, not proven root causes; retry conditions never authorize replay of an uncertain or unsafe operation. Concern identifies the area to investigate rather than blame. These meanings do not change class/member mappings or the form, retry or concern assigned to any cause.

|Value|Generic meaning|
|-----|---------------|
|Cause::ConstraintViolation|A declared data constraint refused a change.|
|Cause::Conflict|The server reported a transaction rollback, typically after a serialization failure or deadlock with concurrent work.|
|Cause::Cancelled|A cancellation, configured time limit or unavailable lock stopped the request or session.|
|Cause::Terminated|An administrator or operator condition interrupted the request or session; the value alone does not assert that a connection closed.|
|Cause::Unavailable|Server startup, shutdown or recovery, or a connection/session failure, prevents continued use of the current connection.|
|Cause::Resources|Server capacity or a configured resource limit prevented the requested work.|
|Cause::ReadOnly|The request requires writes in a read-only transaction or deployment.|
|Cause::LoginRejected|Authentication or login access rules rejected the attempted connection.|
|Cause::PermissionDenied|The account lacks authorization needed by the request.|
|Cause::Misconfigured|A selected database, schema, role or configuration is invalid or missing, or the server/object state does not permit the request.|
|Cause::StatementRejected|The server rejected a statement, its values, referenced objects, supported features, limits or transaction handling.|
|Cause::ServerFault|The server reported an internal or system failure.|
|Cause::StorageDamaged|The server reported physical damage to stored data or an index.|
|Cause::Unrecognized|The closed classifier cannot assign a recognized cause, including malformed diagnostics and non-error classes presented as errors.|
|Retry::Immediately|Repeating the whole transaction may succeed without waiting for another condition to change.|
|Retry::AfterWait|Waiting may allow the reported condition to pass.|
|Retry::AfterChange|Configuration, input, implementation or data needs a change before retrying can help.|
|Concern::StoredData|Investigate retained data and the validation that admitted it.|
|Concern::Host|Investigate the client application's statements, values or transaction handling.|
|Concern::OtherSessions|Investigate concurrent sessions and their interaction.|
|Concern::Operator|Investigate server operator or administrative actions and settings.|
|Concern::Deployment|Investigate deployment configuration, account selection and permissions.|
|Concern::ServerResources|Investigate resources and capacity limits available to the server.|
|Concern::Server|Investigate the server or its connection availability and failures.|
|Concern::Unknown|No recognized area of concern is identified; investigation must establish one.|

**Proposal (Classification and diagnostic limit)** · `proposal:common:postgresql-classification` Classify the existing finite SQLSTATE class/member table before forwarding a diagnostic; retain all fourteen cause mappings, exact special-member precedence and conservative malformed/unknown handling. Nonlocalized severity `ERROR` admits `Failed` except statement-completion-unknown and connection exceptions other than protocol violation; missing, malformed or other severity gives `Uncertain`. Preserve the 43 class and 21 member controls, with their reviewed protocol-source edition, rather than inventing additional confidence from a message. The closed model's lack of raw diagnostics does not imply that every driver error is text-free: the retained continuation path forwards only its three exact public grammars for division by zero, statement cancellation and serialization conflict, and separate private diagnostics remain guarded. Because the continuation path forwards those three public grammars, a claim that driver errors carry no server text would exceed this contract. This limited contract follows (`goal:practice:reasoned-changes`), which requires stating the property actually evidenced.

**Proposal (Fixed sentence contract)** · `proposal:common:postgresql-sentences` Common owns all twenty-eight exact strings in the next table, selected only by form and cause; neither a profile nor server text supplies them. Every string answers transactional effect, retry condition and the concern to investigate without assuming fixed SQL or a particular diagnostic sink. Sentence changes require notice and renewed correspondence under (`rule:practice:consumer-notice`), because independently reviewed consumers may display these answers. The contract is proposed from (`goal:common:support`): actionable bounded explanations are part of the shared error interface, while recovery decisions remain with consumers.

|Cause; retry; concern|Failed sentence|Uncertain sentence|
|---------------------|---------------|------------------|
|ConstraintViolation; AfterChange; StoredData|The failing operation's transactional changes did not commit. Check the data against its constraints and change the conflicting input or state before retrying.|If an operation was sent, it may have taken effect; establish its outcome before repeating it. Check the data against its constraints and change the conflicting input or state before retrying.|
|Conflict; Immediately; OtherSessions|The failing operation's transactional changes did not commit. The server reported a transaction rollback, typically after a serialization failure or deadlock with concurrent work; the transaction can be retried immediately if replay is safe.|If an operation was sent, it may have taken effect; establish its outcome before repeating it. The server reported a transaction rollback, typically after a serialization failure or deadlock with concurrent work; the transaction can be retried immediately if replay is safe.|
|Cancelled; AfterWait; Operator|The failing operation's transactional changes did not commit. A cancellation request, a configured time limit or an unavailable lock stopped the request or session; check which applied and wait for it to clear before retrying.|If an operation was sent, it may have taken effect; establish its outcome before repeating it. A cancellation request, a configured time limit or an unavailable lock stopped the request or session; check which applied and wait for it to clear before retrying.|
|Terminated; AfterWait; Operator|The failing operation's transactional changes did not commit. An administrator or operator action stopped the request or session; check that action and wait for access to resume before retrying.|If an operation was sent, it may have taken effect; establish its outcome before repeating it. An administrator or operator action stopped the request or session; check that action and wait for access to resume before retrying.|
|Unavailable; AfterWait; Server|The failing operation's transactional changes did not commit. The server is starting, stopping or recovering, or the connection or session ended; wait for service or the connection to recover before retrying.|If an operation was sent, it may have taken effect; establish its outcome before repeating it. The server is starting, stopping or recovering, or the connection or session ended; wait for service or the connection to recover before retrying.|
|Resources; AfterWait; ServerResources|The failing operation's transactional changes did not commit. Server capacity or a configured resource limit was exhausted; wait for capacity to recover, or change the limit, before retrying.|If an operation was sent, it may have taken effect; establish its outcome before repeating it. Server capacity or a configured resource limit was exhausted; wait for capacity to recover, or change the limit, before retrying.|
|ReadOnly; AfterChange; Deployment|The failing operation's transactional changes did not commit. The transaction or server accepts only reads; use a read-write transaction or a writable connection before retrying.|If an operation was sent, it may have taken effect; establish its outcome before repeating it. The transaction or server accepts only reads; use a read-write transaction or a writable connection before retrying.|
|LoginRejected; AfterChange; Deployment|The failing operation's transactional changes did not commit. Login was rejected; correct the deployment's account or authentication configuration before retrying.|If an operation was sent, it may have taken effect; establish its outcome before repeating it. Login was rejected; correct the deployment's account or authentication configuration before retrying.|
|PermissionDenied; AfterChange; Deployment|The failing operation's transactional changes did not commit. Access was denied; correct the deployment's authorization before retrying.|If an operation was sent, it may have taken effect; establish its outcome before repeating it. Access was denied; correct the deployment's authorization before retrying.|
|Misconfigured; AfterChange; Deployment|The failing operation's transactional changes did not commit. A required database, schema, role or setting is missing or invalid, or an object's state does not permit the request; correct the configuration or the object state before retrying.|If an operation was sent, it may have taken effect; establish its outcome before repeating it. A required database, schema, role or setting is missing or invalid, or an object's state does not permit the request; correct the configuration or the object state before retrying.|
|StatementRejected; AfterChange; Host|The failing operation's transactional changes did not commit. The server rejected the statement, a value it carried or its transaction state; change the statement, its values or its transaction handling before retrying.|If an operation was sent, it may have taken effect; establish its outcome before repeating it. The server rejected the statement, a value it carried or its transaction state; change the statement, its values or its transaction handling before retrying.|
|ServerFault; AfterWait; Server|The failing operation's transactional changes did not commit. Investigate the server fault and wait for recovery before retrying.|If an operation was sent, it may have taken effect; establish its outcome before repeating it. Investigate the server fault and wait for recovery before retrying.|
|StorageDamaged; AfterChange; StoredData|The failing operation's transactional changes did not commit. The server reported damaged data; investigate and repair or restore the affected storage before retrying.|If an operation was sent, it may have taken effect; establish its outcome before repeating it. The server reported damaged data; investigate and repair or restore the affected storage before retrying.|
|Unrecognized; AfterChange; Unknown|The failing operation's transactional changes did not commit. The cause is unrecognized; investigate and resolve it before retrying.|If an operation was sent, it may have taken effect; establish its outcome before repeating it. The cause is unrecognized; investigate and resolve it before retrying.|

## Dependencies and local proposals · `sec:common:postgresql-dependencies`

**Proposal (Memory dependency)** · `proposal:common:postgresql-memory` Retain `secrecy` and zeroizing owned buffers, with labelled necessary loans proposed for common's exposure owner only after amending its fixture-only custody decisions. Derive this production custody from (`goal:common:support`), amend (`dec:common:local-exposure-rows`) and (`dec:common:fixture-exits`) at adoption, and review `ProtectedPassword` under (`dec:common:role-adjudication`). Do not substitute ordinary strings/vectors for secrets or claim locked, unswappable or dump-excluded memory. A new memory package would add an owner and release edge without solving an unmet transport requirement; a consumer-owned allocator would violate (`inv:common:dependency-direction`). This recommendation derives from (`goal:common:support`) and keeps the existing protection model; temporary stack/register residue and third-party primitive behavior remain reviewed limits. Role tokens identify supplied roles but grant no right to expose them (`dec:common:role-adjudication`).

**Proposal (Direct dependency selections)** · `proposal:common:postgresql-dependency-set` Use the direct dependencies below, with defaults disabled unless a listed function requires otherwise. The registry links record latest stable releases inspected on 2026-12-12; implementation renews checksum, licence, feature, Rust-floor and all-kind transitive admission in the existing dependency record before changing the lock. The table is a proposed selection, not an amendment to (`dec:common:held-selections`): in particular sha2 0.11.3 requires the held digest-vector and erasure evidence first. Local packages follow the same common revision and their existing 0.1.0 API edition. No dependency, fixture, generator, build script or runtime test input comes from a consumer repository. This derives from (`goal:common:support`) through (`inv:common:dependency-direction`) and (`dec:common:revision-admission`).

|Dependency|Proposed version and use|Reason and feature boundary|
|----------|------------------------|---------------------------|
|cli-common|same revision, 0.1.0; normal|Checked observation, guarded environment values and role catalogue; dev adds existing observation-test-hook only.|
|pn-testkit|same revision, 0.1.0; dev|Native case registration, controlled inputs, replay and runtime paths.|
|[tokio-postgres](https://docs.rs/crate/tokio-postgres/0.7.19)|0.7.19; normal|Unmodified driver over the supplied duplex stream; no default runtime or TLS feature.|
|[tokio](https://docs.rs/crate/tokio/1.54.2)|1.54.2; normal and dev|rt, net, io-util, sync, time; dev additionally rt-multi-thread for service/progress controls.|
|[secrecy](https://docs.rs/crate/secrecy/0.10.3)|0.10.3; normal|Protected heap storage and explicit loans; no serialization feature.|
|[zeroize](https://docs.rs/crate/zeroize/1.9.2)|1.9.2; resolved through secrecy and arithmetic|Erasure dependency recorded in the lock; no separate direct edge unless code directly uses its traits.|
|[hmac](https://docs.rs/crate/hmac/0.13.0)|0.13.0; normal and dev|Server-proof verification; zeroize feature; also synthetic provider MAC.|
|[sha2](https://docs.rs/crate/sha2/0.11.3)|0.11.3 proposed after held-selection evidence; normal and dev|SHA-256 verification and synthetic stored-key arithmetic, zeroize feature.|
|[getrandom](https://docs.rs/crate/getrandom/0.4.4)|0.4.4; normal|Operating-system nonce entropy; no deterministic production override.|
|[base64](https://docs.rs/crate/base64/0.23.1)|0.23.1; normal|Bounded SCRAM encodings using caller-owned destinations.|
|[tracing](https://docs.rs/crate/tracing/0.1.44)|0.1.44; normal|Existing observation context and registered callsites; no subscriber installation.|
|[pbkdf2](https://docs.rs/crate/pbkdf2/0.13.0)|0.13.0; dev only, hmac feature|Synthetic provider and derivation-cost controls, no production provider default.|
|[serde_json](https://docs.rs/crate/serde_json/1.0.157)|1.0.157; dev only|Synthetic public fixture and captured observation comparisons; never production password parsing.|
|[tempfile](https://docs.rs/crate/tempfile/3.27.0)|3.27.0; dev only|Owned disposable service and fixture paths.|

**Proposal (Independent verification)** · `proposal:common:postgresql-independent-build` Make the new crate buildable and verifiable from common's checkout, admitted registry cache, selected toolchain and common-owned PostgreSQL fixture programs alone. There is no consumer or external arithmetic-repository checkout in that input set; production compilation uses only the trait, while tests instantiate a locally maintained synthetic provider. Extend the existing positive package/input allowlist and full lock admission, including all target and dependency kinds, instead of copying a consumer checker. No production feature selects domain support or a default credential source. This specifies the independence to demonstrate under (`inv:common:dependency-direction`); this design has not built an implementation, and a dependency table cannot establish compiler or service compatibility.

**Proposal (Local contract adoption)** · `proposal:common:postgresql-adoption` At implementation review, propose a package goal of bounded secret-terminating PostgreSQL support from (`goal:common:support`); decisions for proxy ownership, arithmetic supply and protected acquisition from that goal and (`inv:common:dependency-direction`); a protection invariant from that goal and the existing protected-carrier responsibility; rules for necessary-loan registration, fixed sentences and refusal precedence from that invariant and (`rule:practice:consumer-notice`); definitions for session, closed errors, checked bindings and supported profile from the corresponding decisions; and explicit limits for TLS, application secrets, provider evidence and native-service coverage from (`goal:practice:reasoned-changes`). Adoption also amends (`dec:common:local-exposure-rows`) and (`dec:common:fixture-exits`) to admit the specifically relocated production loans, and reviews `ProtectedPassword` as a carrier under (`dec:common:role-adjudication`). The preceding proposals supply their intended wording and mechanisms. Adoption then assigns normative labels, routes adopted invariants, registers exits and updates the package guide together. No normative label or consumer authority is introduced by this design.

**Proposal (Driver-fork fallback)** · `proposal:common:postgresql-fallback` Restate the fallback as a future common-local transport rule: retain the unmodified driver while the proxy can terminate the selected secrets and preserve the admitted protocol behavior; if evidence shows it cannot, hold the unsupported profile and separately review a narrow driver adaptation with the same protection and observation obligations. Do not silently pass secrets to the driver or widen this crate's profile. The generic rule follows (`goal:common:support`) because a support mechanism must not claim behavior its selected dependency cannot provide. Consumer admission and persistence holds stay consumer-owned; a consumer's fallback record becomes consumption guidance rather than authority over common.

## Evidence and entry · `sec:common:postgresql-evidence`

**Proposal (Transferred controls)** · `proposal:common:postgresql-controls` Transfer the protocol-only controls with the implementation and rewrite their fixtures as synthetic local inputs: bounded direct acquisition and Unicode grammar, denied reader precedence in the consumer wrapper, owned-password drop at derivation completion, protected buffer limits, startup placeholder isolation, frame fragmentation/oversize/EOF, authentication order and downgrade refusal, nonce/iteration/proof failures, key substitution and cancellation, all server-error classes/members/severities, exact public diagnostic grammars, relay error-slot precedence, task shutdown, derivation permit retention and progress under cancelled waiters. Keep provider arithmetic vectors, verifier vectors and temporary-state/zeroization review separate from sequencing evidence. Move applicable compile-fail checks for missing Display/serialization and synthetic canary checks for every retained formatting path. Keep application SQL, persistence, transaction interpretation and admission controls with consumers. This follows (`goal:practice:reasoned-changes`): evidence moves with the behavior it claims, not with a convenient test file.

**Proposal (Exposure registration)** · `proposal:common:postgresql-exposure-evidence` Register each relocated necessary loan in common's existing exposure input and source annotation mechanism, recording the protected owner, recipient operation, endpoint, reason and fixture status. Include direct reader acquisition, parser/UTF-8/Unicode operations, protected append/final separation, primitive adapters, proof verification and cancellation write. Consumer adapters retain their primitive loans in their own register; common's synthetic provider has local fixture-only rows. Reconcile every retained loan one-to-one and retire the obsolete authentication password-copy row when ownership moves directly into the derivation job, with a control showing the original allocation survives cancelled waiting and drops at job completion; a new loan or role is a separate adoption question, not an extraction convenience. Extend the existing discipline owner's presently fixture-only exposure checks for reviewed production rows, without turning a role token into exposure permission or retaining a consumer role catalogue. This first production custody derives from (`goal:common:support`); the current (`dec:common:local-exposure-rows`) and (`dec:common:fixture-exits`) authorize fixture-only joins and must be amended for the enumerated relocated loans before implementation adoption. Review the carrier under (`dec:common:role-adjudication`); those existing decisions do not already authorize this production custody.

**Proposal (Native service evidence)** · `proposal:common:postgresql-native-evidence` Register an explicit common-owned native PostgreSQL suite in pn-testkit's case/implementation product and run it from `ci/check.sh`, after unit controls, on every implementation admission. Propose a new non-Cargo service-input mechanism owned by PNCOMMON's verification entry, not an already existing provisioner. Obtain the declared PostgreSQL source release from the upstream PostgreSQL release archive and maintain its URL, version, SHA-256, build recipe and resulting program-bundle SHA-256 in a proposed common-owned `ci/postgresql-inputs.toml` record. Provision and verify that bundle before the isolated run, retain it in a declared offline cache, and mount only the verified bundle read-only at `/tooling/postgresql` in `ci/check.sh`; refuse missing or mismatched inputs and fetch nothing during the isolated run. The same record declares runtime-library inputs and their digests, with a reviewed read-only mount list. Extend the existing discipline and entry owners to validate the record and mount selection; this proposes a mechanism for later review and implements none here. Record actual server and client program versions. Allocate a private data directory, Unix socket directory and numeric loopback listener; own startup, readiness, stop and cleanup in the entry, and fail on missing programs, missing cases, timeout or wrong version rather than skip. Exercise successful Unix/TCP SCRAM, rejected password/account/database, absent/refused endpoint, real cancellation with capability substitution, public diagnostics, uncertain connection loss, shutdown and maximum-iteration progress. Test protocol-table edition compatibility separately from service-version evidence: a pinned prerelease table is not proof of all stable servers. Begin with the declared `19rc1` service edition and admit a different edition, including a stable release, only after this suite and parameter-vocabulary review pass and the common-owned declaration is changed; do not claim a version range from one run. This follows (`goal:practice:reasoned-changes`) and (`dec:common:revision-admission`).

**Proposal (Entry registration and gate limit)** · `proposal:common:postgresql-gate-registration` Extend the current owners, not parallel harnesses: workspace membership and dependency admission for the new package, `ci/discipline.py` for package/input/exposure joins, the document list in `ci/check.sh`, testkit registration for every unit and native case, and the same isolated entry for build, Clippy, doctests, tests, feature checks and a separately named native service round. The current entry has no native PostgreSQL round, and its explicit Markdown list omits design records beyond the extraction design; inherited service controls and a label pass therefore cannot establish this crate's native behavior. Add the new design to that list when implementing the entry change; design review runs its format check explicitly. Preserve network isolation: use Unix sockets inside the existing namespace and explicitly enable only loopback for the numeric TCP cases, with the existing external-network negative control still required to pass. Fixture programs are admitted common inputs, never programs from another checkout. Register pass/fail case counts and service lifecycle output through the existing entry report, so an excluded or unrun test cannot be reported as coverage. This is the evidence discipline required by (`goal:practice:reasoned-changes`) and the limited role of (`gate:practice:label-check`).

**Proposal (Synthetic substitution controls)** · `proposal:common:postgresql-synthetic-profiles` Supply two unrelated local synthetic profiles with different operation names, attribution, selectors, role spellings, public placeholders and exporter identities. With controlled clocks and identifiers, compare the mechanical wire outcome and bounded fields; each run may contain only its selected public vocabulary. Include missing/duplicate/foreign bindings, schema mismatch and invalid placeholder refusals even when observation is off; prove zero reader calls, socket opens and jobs for invalid bindings. Exercise default/trace, release off/error, denied/allowed environment observation, formatter non-invocation, loss and exporter failure, and exact twenty-eight-sentence output. Re-run existing baseline profile refusal controls unchanged. These controls witness input independence under (`inv:common:no-consumer-knowledge`); review still examines concealed domain policy and unregistered exits.

## Uptake and review order · `sec:common:postgresql-uptake`

**Proposal (Consumer comparison)** · `proposal:common:postgresql-comparison` Before uptake, each consumer records its old-pin observations and refusal/outcome expectations locally. Compare old and candidate transport runs with identical synthetic credentials, public profile, clocks, identifiers and sink outcomes, including authentication failure, cancellation, server errors, diagnostics, task failures, denied environment observation and all supported observation modes. Permit only the reviewed generic sentence replacement as a semantic output difference; account separately for truthful source coordinates and uncontrolled timing. Compare exact field sets, values, names, selectors, levels, parentage, role markers, metric charges and placeholder identity. The continuation path forwards three public diagnostic grammars, so driver errors cannot be claimed to contain no server text. Retain consumer persistence holds, role list and storage-outcome mappings, and re-point local consumption records and source citations. Common does not carry those expectations or source labels. This supplies the notice and independent adaptation evidence required by (`rule:practice:consumer-notice`) and (`dec:common:revision-admission`).

**Proposal (Reviewed landing order)** · `proposal:common:postgresql-release-order` First review this design and its local proposals without changing implemented contracts. Next admit the additive observation extension with unchanged old-profile controls; then implement the new crate, protected acquisition, synthetic provider and native entry registration with their local contracts and exposure evidence, keeping every common landing green. Review and publish an additive common revision only after the independent full entry passes; old consumers remain on their pins. Each consumer then supplies its own arithmetic and observation adapters, replaces its acquisition implementation with the common helper, splits its session, runs its comparison, updates its consumption records and selects the public full common commit. Delete superseded local mechanisms only with their replacement controls. Common never pins a consumer, so this order needs no circular pin. Publication and the final commit message remain subject to (`rule:practice:commit-writer`) and (`gate:practice:commit-publication`).

## Open review points · `sec:common:postgresql-open`

**Proposal (Remaining decisions)** · `proposal:common:postgresql-open-points` Keep the crate name `pn-postgresql` and package documentation beside its future source; keep this architectural design and generic fallback reasoning in common, and keep consumer admission/meaning records with consumers. Recommend the single common acquisition owner and opaque password above, rather than a new secret-memory package or exported byte bridge. Recommend holding TLS and private application traffic until separately designed and evidenced. Review the concrete callsite enumeration against all original observation rows before implementing the extension; any unmatched field or added event blocks correspondence. Review primitive adapters and the exit correspondence before moving production loans; inability to preserve an existing loan without a new exit blocks that seam. Admit latest direct dependency patches only after the existing held-selection evidence and full lock review; the initial native service declaration is exactly `19rc1`, and any later edition requires the stated admission evidence rather than an implied support range. These are bounded follow-up decisions under (`goal:practice:reasoned-changes`), not permission to weaken (`inv:common:no-consumer-knowledge`) or (`inv:common:dependency-direction`).
