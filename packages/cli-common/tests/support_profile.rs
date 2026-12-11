//! Explicit synthetic observer selection for package integration evidence.

use cli_common::observation::{
    Attribution, CoreRoleBindings, DefinitionKey, ExportIdentity, ObservationProfile, OperationDefinition, SupportSite,
    SupportSiteBinding,
};

const ATTRIBUTION: Attribution = Attribution {
    execution_owner: "SAMPLE",
    claim_owner: "SAMPLE",
    claim_label: "claim:sample:observation",
    span_name: "sample_support",
};

const OPERATIONS: [OperationDefinition; 3] = [
    OperationDefinition {
        key: DefinitionKey::new(0),
        output_name: "Command",
        attribution: ATTRIBUTION,
        metric_stem: "sample_command",
        operation_names: &[],
    },
    OperationDefinition {
        key: DefinitionKey::new(1),
        output_name: "Bootstrap",
        attribution: ATTRIBUTION,
        metric_stem: "sample_bootstrap",
        operation_names: &[],
    },
    OperationDefinition {
        key: DefinitionKey::new(2),
        output_name: "Child",
        attribution: ATTRIBUTION,
        metric_stem: "sample_child",
        operation_names: &[],
    },
];

const SITES: [SupportSiteBinding; 7] = [
    SupportSiteBinding {
        site: SupportSite::CommandScope,
        attribution: ATTRIBUTION,
    },
    SupportSiteBinding {
        site: SupportSite::Runner,
        attribution: ATTRIBUTION,
    },
    SupportSiteBinding {
        site: SupportSite::Publication,
        attribution: ATTRIBUTION,
    },
    SupportSiteBinding {
        site: SupportSite::Status,
        attribution: ATTRIBUTION,
    },
    SupportSiteBinding {
        site: SupportSite::TraceEnvelope,
        attribution: ATTRIBUTION,
    },
    SupportSiteBinding {
        site: SupportSite::MetricSummary,
        attribution: ATTRIBUTION,
    },
    SupportSiteBinding {
        site: SupportSite::ExportDelivery,
        attribution: ATTRIBUTION,
    },
];

pub static PROFILE: ObservationProfile = ObservationProfile {
    operations: &OPERATIONS,
    instruments: &[],
    selectors: &[],
    core: CoreRoleBindings {
        command: DefinitionKey::new(0),
        bootstrap: DefinitionKey::new(1),
        child: DefinitionKey::new(2),
    },
    sites: &SITES,
    export: ExportIdentity {
        service: "sample-service",
        meter_scope: "sample-meter",
        tracer_scope: "sample-tracer",
        delivery: ATTRIBUTION,
    },
};
