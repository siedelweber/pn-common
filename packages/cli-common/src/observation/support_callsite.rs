//! Stable tracing callsites for the finite support sites of one installed profile.

use std::collections::BTreeMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU8, Ordering};

use tracing::callsite::{self, Callsite, Identifier};
use tracing::field::{Field, Value};
use tracing::metadata::{Kind, Metadata};
use tracing::subscriber::Interest;
use tracing::{Level, Span};

use super::{CheckedProfile, SupportSite};

const FIELDS: &[&str] = &[
    "execution_owner",
    "claim_owner",
    "claim_label",
    "source_item",
    "command_name",
    "arguments",
];

struct SiteCallsite {
    metadata: OnceLock<&'static Metadata<'static>>,
    interest: AtomicU8,
}

impl SiteCallsite {
    fn new(name: &'static str) -> &'static Self {
        let callsite = Box::leak(Box::new(Self {
            metadata: OnceLock::new(),
            interest: AtomicU8::new(1),
        }));
        let metadata = Box::leak(Box::new(Metadata::new(
            name,
            module_path!(),
            Level::INFO,
            Some(file!()),
            Some(line!()),
            Some(module_path!()),
            tracing::field::FieldSet::new(FIELDS, Identifier(callsite)),
            Kind::SPAN,
        )));
        let _installed = callsite.metadata.set(metadata);
        callsite::register(callsite);
        callsite
    }

    fn enabled(&self) -> bool {
        match self.interest.load(Ordering::Acquire) {
            0 => false,
            2 => true,
            _ => tracing::dispatcher::get_default(|dispatcher| dispatcher.enabled(self.metadata())),
        }
    }

    fn span(
        &'static self,
        owner: &'static str,
        claim_owner: &'static str,
        label: &'static str,
        item: &'static str,
        command_name: Option<&str>,
        arguments: Option<&dyn std::fmt::Debug>,
    ) -> Span {
        if !self.enabled() {
            return Span::none();
        }
        let metadata = self.metadata();
        let fields = metadata.fields();
        let execution_owner = required(fields, "execution_owner");
        let claim_owner_field = required(fields, "claim_owner");
        let claim_label = required(fields, "claim_label");
        let source_item = required(fields, "source_item");
        let command_field = required(fields, "command_name");
        let arguments_field = required(fields, "arguments");
        let arguments_value = arguments.map(tracing::field::debug);
        let values = [
            (&execution_owner, Some(&owner as &dyn Value)),
            (&claim_owner_field, Some(&claim_owner as &dyn Value)),
            (&claim_label, Some(&label as &dyn Value)),
            (&source_item, Some(&item as &dyn Value)),
            (&command_field, command_name.as_ref().map(|name| name as &dyn Value)),
            (&arguments_field, arguments_value.as_ref().map(|value| value as &dyn Value)),
        ];
        Span::new(metadata, &fields.value_set(&values))
    }
}

impl Callsite for SiteCallsite {
    fn set_interest(&self, interest: Interest) {
        let value = if interest.is_never() {
            0
        } else if interest.is_always() {
            2
        } else {
            1
        };
        self.interest.store(value, Ordering::Release);
    }

    fn metadata(&self) -> &Metadata<'_> {
        self.metadata
            .get()
            .copied()
            .expect("metadata is installed before callsite registration")
    }
}

fn required(fields: &tracing::field::FieldSet, name: &'static str) -> Field {
    fields.field(name).expect("fixed support callsite field")
}

pub(super) struct InstalledSites(BTreeMap<SupportSite, &'static SiteCallsite>);

impl InstalledSites {
    pub(super) fn new(profile: CheckedProfile) -> Self {
        Self(
            profile
                .source()
                .sites
                .iter()
                .filter(|binding| binding.site.has_span())
                .map(|binding| (binding.site, SiteCallsite::new(binding.attribution.span_name)))
                .collect(),
        )
    }

    pub(super) fn span(
        &self,
        profile: CheckedProfile,
        site: SupportSite,
        item: &'static str,
        command_name: Option<&str>,
    ) -> Span {
        self.span_with_args(profile, site, item, command_name, None)
    }

    pub(super) fn span_with_args(
        &self,
        profile: CheckedProfile,
        site: SupportSite,
        item: &'static str,
        command_name: Option<&str>,
        arguments: Option<&dyn std::fmt::Debug>,
    ) -> Span {
        let binding = profile
            .source()
            .sites
            .iter()
            .find(|binding| binding.site == site)
            .expect("validated support site");
        self.0.get(&site).expect("installed support site").span(
            binding.attribution.execution_owner,
            binding.attribution.claim_owner,
            binding.attribution.claim_label,
            item,
            command_name,
            arguments,
        )
    }

    pub(super) fn is_site(&self, site: SupportSite, identifier: &Identifier) -> bool {
        self.0.get(&site).is_some_and(|callsite| *identifier == Identifier(*callsite))
    }
}
