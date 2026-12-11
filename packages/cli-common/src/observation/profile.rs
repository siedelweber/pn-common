//! Checked immutable inputs for one observation installation.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::observation_metrics::OUTCOMES;

static NEXT_PROFILE: AtomicU64 = AtomicU64::new(1);

/// A declaration key whose value is checked against one supplied profile.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct DefinitionKey(u16);

impl DefinitionKey {
    /// Name a declaration within a static profile.
    /// Justified: This constant key is constructed before installation and cannot emit a runtime span; `invalid_profile_refusal` exercises its validation.
    /// Coverage exception for (´rule:cli:span-coverage´); the profile-validation boundary and that refusal control cover its use.
    #[must_use]
    pub const fn new(value: u16) -> Self {
        Self(value)
    }
}

/// A checked operation key, bound to exactly one validation of one profile.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OperationKey {
    profile: u64,
    index: usize,
}

/// Public semantic identity chosen by the installing executable.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Attribution {
    /// Execution owner recorded on events.
    pub execution_owner: &'static str,
    /// Claim owner recorded on events.
    pub claim_owner: &'static str,
    /// Public claim label recorded on events.
    pub claim_label: &'static str,
    /// Span name recorded for the selected site.
    pub span_name: &'static str,
}

/// One operation's public name and bounded metric vocabulary.
#[derive(Clone, Copy, Debug)]
pub struct OperationDefinition {
    /// Declaration key referred to by roles, selectors and instruments.
    pub key: DefinitionKey,
    /// Name placed in the public `operation` field.
    pub output_name: &'static str,
    /// Public attribution for metering events.
    pub attribution: Attribution,
    /// Prefix of this operation's metric instruments.
    pub metric_stem: &'static str,
    /// Finite operation-name dimension, which may be empty.
    pub operation_names: &'static [&'static str],
}

/// Instrument data type.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InstrumentKind {
    /// Monotonic count.
    Counter,
    /// Current value.
    Gauge,
    /// Distribution of samples.
    Histogram,
}

/// Unit emitted with one instrument.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InstrumentUnit {
    /// Byte count.
    Bytes,
    /// Operation count.
    Operations,
    /// Time in seconds.
    Seconds,
    /// Other finite count.
    Count,
}

impl InstrumentUnit {
    /// String recorded for this unit.
    /// Justified: This constant unit lookup runs inside recorder construction and cannot emit its own runtime span; `profile_recorder_series` exercises its value.
    /// Coverage exception for (´rule:cli:span-coverage´); the enclosing recorder operation and that series control cover it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Bytes => "bytes",
            Self::Operations => "operations",
            Self::Seconds => "seconds",
            Self::Count => "count",
        }
    }
}

/// Finite optional operation-name dimension.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OperationDimensions {
    /// One series without an operation-name suffix.
    None,
    /// One series for every name in the referenced operation definition.
    Names(DefinitionKey),
}

/// One finite instrument declaration, independent of whether a span selects it.
#[derive(Clone, Copy, Debug)]
pub struct InstrumentDefinition {
    /// Public metric stem.
    pub stem: &'static str,
    /// Suffix after the stem.
    pub suffix: &'static str,
    /// Recorder and SDK instrument kind.
    pub kind: InstrumentKind,
    /// Public unit.
    pub unit: InstrumentUnit,
    /// Operation-name dimension, if any.
    pub operations: OperationDimensions,
    /// Whether six finite completion outcomes expand this declaration.
    pub outcomes: bool,
    /// Four increasing histogram boundaries, only for histograms.
    pub bounds: Option<[f64; 4]>,
}

/// An exact field/value predicate; Debug formatting does not satisfy it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FieldPredicate {
    /// Static field name.
    pub field: &'static str,
    /// Static string-recorded field value.
    pub value: &'static str,
}

/// One ordered conjunction of exact predicates selecting an operation.
#[derive(Clone, Copy, Debug)]
pub struct SpanSelection {
    /// The operation to start for a matching span.
    pub operation: DefinitionKey,
    /// Every predicate must match a string-recorded field.
    pub predicates: &'static [FieldPredicate],
    /// Lower values take precedence when more than one selector matches.
    pub precedence: u16,
}

/// Common-owned operation roles, with consumer-supplied definitions.
#[derive(Clone, Copy, Debug)]
pub struct CoreRoleBindings {
    /// Command-root operation.
    pub command: DefinitionKey,
    /// Observation bootstrap operation.
    pub bootstrap: DefinitionKey,
    /// Child-process operation.
    pub child: DefinitionKey,
}

/// Finite common support sites. Every site except `PublicationFailure` requires
/// an installed binding; that event-only site may use the `Publication` binding.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
#[non_exhaustive]
pub enum SupportSite {
    /// Privately adopted command scope.
    CommandScope,
    /// Command runner.
    Runner,
    /// Whole-result publication.
    Publication,
    /// Attribution of a declared result or control publication failure.
    PublicationFailure,
    /// Final observation status.
    Status,
    /// Trace envelope.
    TraceEnvelope,
    /// Metric summary.
    MetricSummary,
    /// Export delivery.
    ExportDelivery,
}

impl SupportSite {
    /// All seven required sites; the optional publication-failure site is excluded.
    pub const ALL: [Self; 7] = [
        Self::CommandScope,
        Self::Runner,
        Self::Publication,
        Self::Status,
        Self::TraceEnvelope,
        Self::MetricSummary,
        Self::ExportDelivery,
    ];

    pub(crate) const fn has_span(self) -> bool {
        !matches!(self, Self::PublicationFailure)
    }
}

/// Consumer attribution for one common support site.
#[derive(Clone, Copy, Debug)]
pub struct SupportSiteBinding {
    /// Common-owned site key.
    pub site: SupportSite,
    /// Supplied span and claim attribution.
    pub attribution: Attribution,
}

/// Public service and scope identity selected with the profile.
#[derive(Clone, Copy, Debug)]
pub struct ExportIdentity {
    /// Service name.
    pub service: &'static str,
    /// Meter scope.
    pub meter_scope: &'static str,
    /// Tracer scope.
    pub tracer_scope: &'static str,
    /// Delivery span attribution.
    pub delivery: Attribution,
}

/// Entire static input selected by an executable, with no implicit default.
#[derive(Clone, Copy, Debug)]
pub struct ObservationProfile {
    /// Operation definitions.
    pub operations: &'static [OperationDefinition],
    /// Instrument definitions, including any series without an operation selector.
    pub instruments: &'static [InstrumentDefinition],
    /// Dependency-span selectors.
    pub selectors: &'static [SpanSelection],
    /// Common operation roles.
    pub core: CoreRoleBindings,
    /// Attribution for common support sites.
    pub sites: &'static [SupportSiteBinding],
    /// Public export identity.
    pub export: ExportIdentity,
}

/// Refusal before an observation installation changes global state.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum ProfileError {
    /// A required public identity was empty.
    #[error("empty observation identity")]
    EmptyIdentity,
    /// An operation declaration key occurred twice.
    #[error("duplicate operation key")]
    DuplicateOperationKey,
    /// An operation-name dimension repeated a name.
    #[error("duplicate operation name")]
    DuplicateOperationName,
    /// A role, selector or dimension referred to no operation.
    #[error("unknown operation key")]
    UnknownOperation,
    /// A support site was absent or repeated.
    #[error("inconsistent support-site bindings")]
    InconsistentSite,
    /// A selector had a duplicate or empty predicate.
    #[error("invalid span predicate")]
    InvalidPredicate,
    /// Two overlapping selectors had the same precedence.
    #[error("ambiguous span selector precedence")]
    AmbiguousSelector,
    /// An instrument kind and unit or bound could not be used together.
    #[error("incompatible instrument kind, unit or bounds")]
    InvalidInstrument,
    /// Two declarations constructed the same complete instrument name.
    #[error("duplicate constructed instrument name")]
    DuplicateInstrumentName,
    /// No new checked-profile identity can be issued.
    #[error("profile identities exhausted")]
    IdentityExhausted,
    /// An operation key came from another installed profile.
    #[error("operation key belongs to another profile")]
    WrongProfile,
}

/// An immutable profile whose references and expanded names were checked.
#[derive(Clone, Copy, Debug)]
pub struct CheckedProfile {
    profile: &'static ObservationProfile,
    identity: u64,
}

impl CheckedProfile {
    /// Obtain a key only for a definition in this checked profile.
    /// Justified: This checked lookup runs inside the caller operation and does not start another one; `separate_checked_profiles` exercises its identity boundary.
    /// Coverage exception for (´rule:cli:span-coverage´); the caller span and that profile control cover it.
    #[must_use]
    pub fn operation_key(self, key: DefinitionKey) -> Option<OperationKey> {
        self.profile
            .operations
            .iter()
            .position(|definition| definition.key == key)
            .map(|index| OperationKey {
                profile: self.identity,
                index,
            })
    }

    /// Resolve a checked key against the profile that issued it.
    /// Justified: This checked lookup runs inside the caller operation and does not start another one; `separate_checked_profiles` exercises its identity boundary.
    /// Coverage exception for (´rule:cli:span-coverage´); the caller span and that profile control cover it.
    #[must_use]
    pub fn definition(self, key: OperationKey) -> Option<&'static OperationDefinition> {
        (key.profile == self.identity)
            .then(|| self.profile.operations.get(key.index))
            .flatten()
    }

    /// Access the immutable validated input.
    /// Justified: This constant accessor only lends the checked profile to its caller; `profile_support_callsite` exercises it under the installed support span.
    /// Coverage exception for (´rule:cli:span-coverage´); the caller span and that support-site control cover it.
    #[must_use]
    pub const fn source(self) -> &'static ObservationProfile {
        self.profile
    }
}

fn valid_attribution(value: Attribution) -> bool {
    !value.execution_owner.is_empty()
        && !value.claim_owner.is_empty()
        && !value.claim_label.is_empty()
        && !value.span_name.is_empty()
}

fn overlap(left: &SpanSelection, right: &SpanSelection) -> bool {
    left.predicates.iter().all(|predicate| {
        right
            .predicates
            .iter()
            .find(|other| other.field == predicate.field)
            .is_none_or(|other| other.value == predicate.value)
    })
}

fn operation_keys(profile: &ObservationProfile) -> Result<BTreeMap<DefinitionKey, usize>, ProfileError> {
    if profile.operations.is_empty()
        || profile.export.service.is_empty()
        || profile.export.meter_scope.is_empty()
        || profile.export.tracer_scope.is_empty()
        || !valid_attribution(profile.export.delivery)
    {
        return Err(ProfileError::EmptyIdentity);
    }
    let mut keys = BTreeMap::new();
    for (index, definition) in profile.operations.iter().enumerate() {
        if definition.output_name.is_empty() || definition.metric_stem.is_empty() || !valid_attribution(definition.attribution) {
            return Err(ProfileError::EmptyIdentity);
        }
        if keys.insert(definition.key, index).is_some() {
            return Err(ProfileError::DuplicateOperationKey);
        }
        let mut names = BTreeSet::new();
        for name in definition.operation_names {
            if name.is_empty() {
                return Err(ProfileError::EmptyIdentity);
            }
            if !names.insert(name) {
                return Err(ProfileError::DuplicateOperationName);
            }
        }
    }
    for key in [profile.core.command, profile.core.bootstrap, profile.core.child] {
        if !keys.contains_key(&key) {
            return Err(ProfileError::UnknownOperation);
        }
    }
    Ok(keys)
}

fn check_sites_and_selectors(profile: &ObservationProfile, keys: &BTreeMap<DefinitionKey, usize>) -> Result<(), ProfileError> {
    let mut sites = BTreeSet::new();
    for site in profile.sites {
        if !valid_attribution(site.attribution) || !sites.insert(site.site) {
            return Err(ProfileError::InconsistentSite);
        }
    }
    let required: BTreeSet<_> = SupportSite::ALL.into_iter().collect();
    let mut allowed = required.clone();
    allowed.insert(SupportSite::PublicationFailure);
    if !required.is_subset(&sites) || !sites.is_subset(&allowed) {
        return Err(ProfileError::InconsistentSite);
    }
    if profile
        .sites
        .iter()
        .find(|site| site.site == SupportSite::ExportDelivery)
        .is_none_or(|site| site.attribution != profile.export.delivery)
    {
        return Err(ProfileError::InconsistentSite);
    }
    for (index, selector) in profile.selectors.iter().enumerate() {
        if !keys.contains_key(&selector.operation) {
            return Err(ProfileError::UnknownOperation);
        }
        if selector.predicates.is_empty() {
            return Err(ProfileError::InvalidPredicate);
        }
        let mut fields = BTreeSet::new();
        for predicate in selector.predicates {
            if predicate.field.is_empty() || predicate.value.is_empty() || !fields.insert(predicate.field) {
                return Err(ProfileError::InvalidPredicate);
            }
        }
        for earlier in &profile.selectors[..index] {
            if earlier.precedence == selector.precedence && overlap(earlier, selector) {
                return Err(ProfileError::AmbiguousSelector);
            }
        }
    }
    Ok(())
}

fn check_instruments(profile: &ObservationProfile, keys: &BTreeMap<DefinitionKey, usize>) -> Result<(), ProfileError> {
    let mut names = BTreeSet::new();
    for instrument in profile.instruments {
        if instrument.stem.is_empty() || instrument.suffix.is_empty() {
            return Err(ProfileError::EmptyIdentity);
        }
        if instrument.unit == InstrumentUnit::Seconds && instrument.kind != InstrumentKind::Histogram {
            return Err(ProfileError::InvalidInstrument);
        }
        match (instrument.kind, instrument.bounds) {
            (InstrumentKind::Histogram, Some(bounds))
                if bounds.iter().all(|bound| bound.is_finite() && *bound > 0.0)
                    && bounds.windows(2).all(|pair| pair[0] < pair[1]) => {}
            (InstrumentKind::Counter | InstrumentKind::Gauge, None) => {}
            _ => return Err(ProfileError::InvalidInstrument),
        }
        let operation_names: &[&str] = match instrument.operations {
            OperationDimensions::None => &[""],
            OperationDimensions::Names(key) => {
                let index = keys.get(&key).ok_or(ProfileError::UnknownOperation)?;
                profile.operations[*index].operation_names
            }
        };
        let outcomes: &[&str] = if instrument.outcomes { &OUTCOMES } else { &[""] };
        for operation in operation_names {
            for outcome in outcomes {
                let name = format!(
                    "{}__{}{}{}{}{}",
                    instrument.stem,
                    instrument.suffix,
                    if operation.is_empty() { "" } else { "__" },
                    operation,
                    if outcome.is_empty() { "" } else { "__" },
                    outcome
                );
                if !names.insert(name) {
                    return Err(ProfileError::DuplicateInstrumentName);
                }
            }
        }
    }
    Ok(())
}

/// Check every supplied reference and complete series name before installation.
///
/// # Errors
///
/// Returns a typed refusal for an empty or duplicate identity, a missing or ambiguous binding, an incompatible instrument, a constructed-name collision, or exhausted profile identities.
/// Justified: Validation precedes observer installation and cannot publish an operation span; `invalid_profile_refusal` exercises its refusal before command observation begins.
/// Coverage exception for (´rule:cli:span-coverage´); the caller's installation boundary and that validation control cover it.
pub fn validate_profile(profile: &'static ObservationProfile) -> Result<CheckedProfile, ProfileError> {
    let keys = operation_keys(profile)?;
    check_sites_and_selectors(profile, &keys)?;
    check_instruments(profile, &keys)?;
    let identity = NEXT_PROFILE
        .try_update(Ordering::Relaxed, Ordering::Relaxed, |value| value.checked_add(1))
        .map_err(|_| ProfileError::IdentityExhausted)?;
    Ok(CheckedProfile { profile, identity })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    const ATTR_A: Attribution = Attribution {
        execution_owner: "SAMPLEA",
        claim_owner: "SAMPLEA",
        claim_label: "claim:sample:work",
        span_name: "sample_a_work",
    };
    const ATTR_B: Attribution = Attribution {
        execution_owner: "SAMPLEB",
        claim_owner: "SAMPLEB",
        claim_label: "claim:other:work",
        span_name: "sample_b_work",
    };
    const OPERATIONS_A: &[OperationDefinition] = &[
        OperationDefinition {
            key: DefinitionKey::new(0),
            output_name: "Command",
            attribution: ATTR_A,
            metric_stem: "sample_a_command",
            operation_names: &[],
        },
        OperationDefinition {
            key: DefinitionKey::new(1),
            output_name: "Bootstrap",
            attribution: ATTR_A,
            metric_stem: "sample_a_bootstrap",
            operation_names: &[],
        },
        OperationDefinition {
            key: DefinitionKey::new(2),
            output_name: "Child",
            attribution: ATTR_A,
            metric_stem: "sample_a_child",
            operation_names: &["read", "write"],
        },
        OperationDefinition {
            key: DefinitionKey::new(3),
            output_name: "PublicCli",
            attribution: ATTR_A,
            metric_stem: "sample_a_public",
            operation_names: &[],
        },
    ];
    const OPERATIONS_B: &[OperationDefinition] = &[
        OperationDefinition {
            key: DefinitionKey::new(0),
            output_name: "Command",
            attribution: ATTR_B,
            metric_stem: "sample_b_command",
            operation_names: &[],
        },
        OperationDefinition {
            key: DefinitionKey::new(1),
            output_name: "Bootstrap",
            attribution: ATTR_B,
            metric_stem: "sample_b_bootstrap",
            operation_names: &[],
        },
        OperationDefinition {
            key: DefinitionKey::new(2),
            output_name: "Child",
            attribution: ATTR_B,
            metric_stem: "sample_b_child",
            operation_names: &["inspect"],
        },
    ];
    const INSTRUMENTS_A: &[InstrumentDefinition] = &[
        InstrumentDefinition {
            stem: "sample_a_command",
            suffix: "started_operations",
            kind: InstrumentKind::Counter,
            unit: InstrumentUnit::Operations,
            operations: OperationDimensions::None,
            outcomes: false,
            bounds: None,
        },
        InstrumentDefinition {
            stem: "sample_a_command",
            suffix: "completed_operations",
            kind: InstrumentKind::Counter,
            unit: InstrumentUnit::Operations,
            operations: OperationDimensions::None,
            outcomes: true,
            bounds: None,
        },
        InstrumentDefinition {
            stem: "sample_a_command",
            suffix: "work_bytes",
            kind: InstrumentKind::Counter,
            unit: InstrumentUnit::Bytes,
            operations: OperationDimensions::None,
            outcomes: false,
            bounds: None,
        },
        InstrumentDefinition {
            stem: "sample_a_command",
            suffix: "active_operations",
            kind: InstrumentKind::Gauge,
            unit: InstrumentUnit::Operations,
            operations: OperationDimensions::None,
            outcomes: false,
            bounds: None,
        },
        InstrumentDefinition {
            stem: "sample_a_child",
            suffix: "started_operations",
            kind: InstrumentKind::Counter,
            unit: InstrumentUnit::Operations,
            operations: OperationDimensions::Names(DefinitionKey::new(2)),
            outcomes: false,
            bounds: None,
        },
        InstrumentDefinition {
            stem: "sample_a_child",
            suffix: "completed_operations",
            kind: InstrumentKind::Counter,
            unit: InstrumentUnit::Operations,
            operations: OperationDimensions::Names(DefinitionKey::new(2)),
            outcomes: true,
            bounds: None,
        },
        InstrumentDefinition {
            stem: "sample_a_child",
            suffix: "elapsed_seconds",
            kind: InstrumentKind::Histogram,
            unit: InstrumentUnit::Seconds,
            operations: OperationDimensions::None,
            outcomes: false,
            bounds: Some([0.001, 0.01, 0.1, 1.0]),
        },
        InstrumentDefinition {
            stem: "sample_a_public",
            suffix: "started_operations",
            kind: InstrumentKind::Counter,
            unit: InstrumentUnit::Operations,
            operations: OperationDimensions::None,
            outcomes: false,
            bounds: None,
        },
        InstrumentDefinition {
            stem: "sample_a_public",
            suffix: "completed_operations",
            kind: InstrumentKind::Counter,
            unit: InstrumentUnit::Operations,
            operations: OperationDimensions::None,
            outcomes: true,
            bounds: None,
        },
        InstrumentDefinition {
            stem: "sample_a_public",
            suffix: "elapsed_seconds",
            kind: InstrumentKind::Histogram,
            unit: InstrumentUnit::Seconds,
            operations: OperationDimensions::None,
            outcomes: false,
            bounds: Some([0.001, 0.01, 0.1, 1.0]),
        },
    ];
    const INSTRUMENTS_B: &[InstrumentDefinition] = &[
        InstrumentDefinition {
            stem: "sample_b_child",
            suffix: "work_bytes",
            kind: InstrumentKind::Counter,
            unit: InstrumentUnit::Bytes,
            operations: OperationDimensions::None,
            outcomes: false,
            bounds: None,
        },
        InstrumentDefinition {
            stem: "sample_b_child",
            suffix: "started_operations",
            kind: InstrumentKind::Counter,
            unit: InstrumentUnit::Operations,
            operations: OperationDimensions::None,
            outcomes: false,
            bounds: None,
        },
    ];
    const SELECTORS_A: &[SpanSelection] = &[
        SpanSelection {
            operation: DefinitionKey::new(2),
            predicates: &[
                FieldPredicate {
                    field: "execution_owner",
                    value: "SAMPLEA",
                },
                FieldPredicate {
                    field: "operation",
                    value: "read",
                },
            ],
            precedence: 1,
        },
        SpanSelection {
            operation: DefinitionKey::new(0),
            predicates: &[FieldPredicate {
                field: "source_item",
                value: "run_stdout_json_command",
            }],
            precedence: 0,
        },
        SpanSelection {
            operation: DefinitionKey::new(3),
            predicates: &[FieldPredicate {
                field: "execution_owner",
                value: "CLICOMMON",
            }],
            precedence: 10,
        },
        SpanSelection {
            operation: DefinitionKey::new(2),
            predicates: &[FieldPredicate {
                field: "execution_owner",
                value: "SAMPLEEXEC",
            }],
            precedence: 11,
        },
    ];
    const SELECTORS_B: &[SpanSelection] = &[SpanSelection {
        operation: DefinitionKey::new(2),
        predicates: &[FieldPredicate {
            field: "execution_owner",
            value: "SAMPLEB",
        }],
        precedence: 1,
    }];
    const SITES_A: &[SupportSiteBinding] = &[
        SupportSiteBinding {
            site: SupportSite::CommandScope,
            attribution: ATTR_A,
        },
        SupportSiteBinding {
            site: SupportSite::Runner,
            attribution: ATTR_A,
        },
        SupportSiteBinding {
            site: SupportSite::Publication,
            attribution: ATTR_A,
        },
        SupportSiteBinding {
            site: SupportSite::Status,
            attribution: ATTR_A,
        },
        SupportSiteBinding {
            site: SupportSite::TraceEnvelope,
            attribution: ATTR_A,
        },
        SupportSiteBinding {
            site: SupportSite::MetricSummary,
            attribution: ATTR_A,
        },
        SupportSiteBinding {
            site: SupportSite::ExportDelivery,
            attribution: ATTR_A,
        },
    ];
    const SITES_B: &[SupportSiteBinding] = &[
        SupportSiteBinding {
            site: SupportSite::CommandScope,
            attribution: ATTR_B,
        },
        SupportSiteBinding {
            site: SupportSite::Runner,
            attribution: ATTR_B,
        },
        SupportSiteBinding {
            site: SupportSite::Publication,
            attribution: ATTR_B,
        },
        SupportSiteBinding {
            site: SupportSite::Status,
            attribution: ATTR_B,
        },
        SupportSiteBinding {
            site: SupportSite::TraceEnvelope,
            attribution: ATTR_B,
        },
        SupportSiteBinding {
            site: SupportSite::MetricSummary,
            attribution: ATTR_B,
        },
        SupportSiteBinding {
            site: SupportSite::ExportDelivery,
            attribution: ATTR_B,
        },
    ];
    const CORE: CoreRoleBindings = CoreRoleBindings {
        command: DefinitionKey::new(0),
        bootstrap: DefinitionKey::new(1),
        child: DefinitionKey::new(2),
    };
    pub(crate) static PROFILE_A: ObservationProfile = ObservationProfile {
        operations: OPERATIONS_A,
        instruments: INSTRUMENTS_A,
        selectors: SELECTORS_A,
        core: CORE,
        sites: SITES_A,
        export: ExportIdentity {
            service: "sample-a",
            meter_scope: "sample-a-meter",
            tracer_scope: "sample-a-tracer",
            delivery: ATTR_A,
        },
    };
    pub(crate) static PROFILE_B: ObservationProfile = ObservationProfile {
        operations: OPERATIONS_B,
        instruments: INSTRUMENTS_B,
        selectors: SELECTORS_B,
        core: CORE,
        sites: SITES_B,
        export: ExportIdentity {
            service: "sample-b",
            meter_scope: "sample-b-meter",
            tracer_scope: "sample-b-tracer",
            delivery: ATTR_B,
        },
    };

    /// Claim: Each checked profile supplies exactly its declared bounded instrument series to the shared recorder.
    /// ´claim:cli:profile-recorder-series´
    /// ´test:unit:profile-recorder-series´
    #[test]
    fn profile_recorder_series() {
        let first = validate_profile(&PROFILE_A).expect("first synthetic profile");
        let second = validate_profile(&PROFILE_B).expect("second synthetic profile");
        let first_rows = crate::observation_metrics::JsonRecorder::with_profile(None, first).snapshot(true);
        let second_rows = crate::observation_metrics::JsonRecorder::with_profile(None, second).snapshot(true);
        assert_eq!(first_rows["declared_series"], 32);
        assert_eq!(second_rows["declared_series"], 2);
        let first_names = first_rows["instruments"].as_array().expect("first rows");
        assert!(
            first_names
                .iter()
                .all(|row| row["name"].as_str().is_some_and(|name| name.starts_with("sample_a_")))
        );
        assert!(
            second_rows["instruments"]
                .as_array()
                .expect("second rows")
                .iter()
                .any(|row| row["name"] == "sample_b_child__work_bytes")
        );
    }

    /// Claim: An observer starts only operations from its installed profile and refuses a foreign key before assigning an id.
    /// ´claim:cli:checked-operation-identity´
    /// ´test:unit:checked-operation-identity´
    #[test]
    fn checked_operation_identity() {
        let first = validate_profile(&PROFILE_A).expect("first synthetic profile");
        let second = validate_profile(&PROFILE_B).expect("second synthetic profile");
        let observation = super::super::Observation::with_delivery_inner(
            std::io::sink(),
            std::sync::Arc::new(super::super::SystemClock(std::time::Instant::now())),
            None,
            super::super::QUEUE_RECORDS,
            false,
            first,
        )
        .expect("synthetic observer");
        let foreign = second.operation_key(DefinitionKey::new(2)).expect("second child");
        let before = observation.next_id.load(Ordering::Relaxed);
        assert!(matches!(
            observation.checked_operation(foreign, serde_json::Value::Null),
            Err(ProfileError::WrongProfile)
        ));
        assert_eq!(observation.next_id.load(Ordering::Relaxed), before);
        let own = first.operation_key(DefinitionKey::new(2)).expect("first child");
        let operation = observation
            .checked_operation(own, serde_json::Value::Null)
            .expect("own operation");
        assert_eq!(operation.kind.output_name(), "Child");
        assert_eq!(operation.kind.owner(), "SAMPLEA");
        operation.finish(super::super::Outcome::Success, serde_json::Value::Null);
        observation.flush();
    }

    /// Claim: An installed observer lends a key for a declared definition and refuses an undeclared definition without starting work.
    /// ´claim:cli:installed-operation-key´
    /// ´test:unit:installed-operation-key´
    #[test]
    fn installed_operation_key() {
        let checked = validate_profile(&PROFILE_A).expect("synthetic profile");
        let observation = super::super::Observation::with_delivery_inner(
            std::io::sink(),
            std::sync::Arc::new(super::super::SystemClock(std::time::Instant::now())),
            None,
            super::super::QUEUE_RECORDS,
            false,
            checked,
        )
        .expect("synthetic observer");
        let before = observation.next_id.load(Ordering::Relaxed);
        assert!(matches!(
            observation.operation_key(DefinitionKey::new(9)),
            Err(ProfileError::UnknownOperation)
        ));
        assert_eq!(observation.next_id.load(Ordering::Relaxed), before);
        let key = observation.operation_key(DefinitionKey::new(2)).expect("declared child");
        let operation = observation
            .checked_operation(key, serde_json::Value::Null)
            .expect("installed child operation");
        assert_eq!(operation.kind.output_name(), "Child");
        operation.finish(super::super::Outcome::Success, serde_json::Value::Null);
        observation.flush();
    }

    /// Claim: A captured invalid profile refuses before observer installation or command-root creation.
    /// ´claim:cli:profile-origin-refusal´
    /// ´test:unit:profile-origin-refusal´
    #[test]
    fn profile_origin_refusal() {
        let mut invalid = PROFILE_A;
        invalid.sites = &[];
        let origin = super::super::EntryOrigin::capture(Box::leak(Box::new(invalid)));
        let result = super::super::install_from_origin(origin, false, tracing::Level::INFO, serde_json::Value::Null);
        assert!(matches!(
            result,
            Err(super::super::BootstrapError::Profile(ProfileError::InconsistentSite))
        ));
    }

    /// Claim: Each installed support-site table retains its own stable tracing name across two unrelated profiles.
    /// ´claim:cli:profile-support-callsite´
    /// ´test:unit:profile-support-callsite´
    #[test]
    fn profile_support_callsite() {
        use tracing_subscriber::prelude::*;

        let first = validate_profile(&PROFILE_A).expect("first synthetic profile");
        let second = validate_profile(&PROFILE_B).expect("second synthetic profile");
        let first_sites = super::super::support_callsite::InstalledSites::new(first);
        let second_sites = super::super::support_callsite::InstalledSites::new(second);
        let first_observer = super::super::Observation::with_delivery_inner(
            std::io::sink(),
            std::sync::Arc::new(super::super::SystemClock(std::time::Instant::now())),
            None,
            super::super::QUEUE_RECORDS,
            false,
            first,
        )
        .expect("first observer");
        assert_eq!(first_observer.site_attribution(SupportSite::Status).claim_owner, "SAMPLEA");
        assert_eq!(
            first_observer.site_attribution(SupportSite::MetricSummary).claim_label,
            "claim:sample:work"
        );
        tracing::subscriber::with_default(tracing_subscriber::registry(), || {
            let first_span = first_sites.span(first, SupportSite::CommandScope, "sample_a_entry", Some("run"));
            let second_span = second_sites.span(second, SupportSite::CommandScope, "sample_b_entry", Some("run"));
            assert_eq!(first_span.metadata().expect("first span").name(), "sample_a_work");
            assert_eq!(second_span.metadata().expect("second span").name(), "sample_b_work");
        });
        tracing::subscriber::with_default(
            tracing_subscriber::registry().with(tracing_subscriber::filter::LevelFilter::OFF),
            || {
                let filtered = first_sites.span(first, SupportSite::CommandScope, "sample_a_entry", Some("run"));
                assert!(filtered.is_disabled());
            },
        );
    }

    fn checked_change(change: impl FnOnce(&mut ObservationProfile)) -> Result<CheckedProfile, ProfileError> {
        let mut profile = PROFILE_A;
        change(&mut profile);
        validate_profile(Box::leak(Box::new(profile)))
    }

    fn refused(change: impl FnOnce(&mut ObservationProfile)) -> ProfileError {
        checked_change(change).expect_err("invalid synthetic profile")
    }

    /// Claim: Two unrelated profiles validate with separate keys, and a checked key cannot cross their identities.
    /// ´claim:cli:separate-checked-profiles´
    /// ´test:unit:separate-checked-profiles´
    #[test]
    fn separate_checked_profiles() {
        let first = validate_profile(&PROFILE_A).expect("first synthetic profile");
        let second = validate_profile(&PROFILE_B).expect("second synthetic profile");
        let key = first.operation_key(DefinitionKey::new(2)).expect("declared operation");
        assert_eq!(first.definition(key).expect("own key").output_name, "Child");
        assert!(second.definition(key).is_none());
        assert!(second.operation_key(DefinitionKey::new(9)).is_none());
        assert_ne!(first.source().export.service, second.source().export.service);
    }

    /// Claim: Invalid identity, reference, selector, site and instrument supplies refuse before any checked profile is issued.
    /// ´claim:cli:invalid-profile-refusal´
    /// ´test:unit:invalid-profile-refusal´
    #[test]
    fn invalid_profile_refusal() {
        assert_eq!(refused(|profile| profile.export.service = ""), ProfileError::EmptyIdentity);
        assert_eq!(
            refused(|profile| profile.operations = Box::leak(vec![OPERATIONS_A[0], OPERATIONS_A[0]].into_boxed_slice())),
            ProfileError::DuplicateOperationKey
        );
        assert_eq!(
            refused(|profile| profile.core.child = DefinitionKey::new(9)),
            ProfileError::UnknownOperation
        );
        assert_eq!(
            refused(|profile| profile.sites = &SITES_A[..6]),
            ProfileError::InconsistentSite
        );
        assert_eq!(
            refused(|profile| profile.selectors = Box::leak(vec![SELECTORS_A[0], SELECTORS_A[0]].into_boxed_slice())),
            ProfileError::AmbiguousSelector
        );
        assert_eq!(
            refused(|profile| profile.instruments = Box::leak(vec![INSTRUMENTS_A[2], INSTRUMENTS_A[2]].into_boxed_slice())),
            ProfileError::DuplicateInstrumentName
        );
        let bad_bounds = InstrumentDefinition {
            bounds: Some([0.01, 0.01, 0.1, 1.0]),
            ..INSTRUMENTS_A[2]
        };
        assert_eq!(
            refused(|profile| profile.instruments = Box::leak(vec![bad_bounds].into_boxed_slice())),
            ProfileError::InvalidInstrument
        );
        let bad_unit = InstrumentDefinition {
            kind: InstrumentKind::Counter,
            unit: InstrumentUnit::Seconds,
            bounds: None,
            ..INSTRUMENTS_A[2]
        };
        assert_eq!(
            refused(|profile| profile.instruments = Box::leak(vec![bad_unit].into_boxed_slice())),
            ProfileError::InvalidInstrument
        );
        let first = InstrumentDefinition {
            stem: "a",
            suffix: "b__c",
            ..INSTRUMENTS_A[0]
        };
        let second = InstrumentDefinition {
            stem: "a__b",
            suffix: "c",
            ..INSTRUMENTS_A[0]
        };
        assert_eq!(
            refused(|profile| profile.instruments = Box::leak(vec![first, second].into_boxed_slice())),
            ProfileError::DuplicateInstrumentName
        );
        assert!(
            validate_profile(&PROFILE_A).is_ok(),
            "a refused profile leaves a valid one admissible"
        );
    }
}
