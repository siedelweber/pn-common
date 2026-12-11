//! Bounded recorder for (´def:cli:instrument-definition´).
//! Only the declared instruments and finite outcomes can allocate a series.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use metrics::{Counter, CounterFn, Gauge, GaugeFn, Histogram, HistogramFn, Key, KeyName, Metadata, Recorder, SharedString, Unit};
use serde_json::{Value, json};

use crate::observation::{CheckedProfile, InstrumentKind, OperationDimensions};

#[cfg(debug_assertions)]
pub(crate) fn note_constructed_name(names: &mut std::collections::BTreeSet<String>, name: String) {
    // (´inv:cli:catalogue-keys´)
    debug_assert!(names.insert(name), "constructed instrument names must be distinct");
}

pub(super) const OUTCOMES: [&str; 6] = ["success", "refusal", "error", "cancelled", "unwinding", "incomplete"];

// Justified: The metrics API uses floating-point samples; snapshots mark them estimated while completion records retain integer byte totals.
#[allow(clippy::cast_precision_loss)]
pub(super) fn estimate(value: u64) -> f64 {
    value as f64
}
#[derive(Clone, Default)]
struct Totals {
    observed: bool,
    counter: u64,
    gauge: f64,
    count: u64,
    sum: f64,
    // Reviewed elapsed boundaries in seconds; workload uses byte boundaries.
    buckets: [u64; 5],
}

struct Instrument {
    kind: &'static str,
    unit: &'static str,
    bounds: [f64; 4],
    totals: Mutex<Totals>,
    counter: Arc<AtomicU64>,
    counter_observed: Arc<AtomicBool>,
    counter_lost: Arc<AtomicU64>,
    lost: Arc<AtomicU64>,
    sdk: Option<SdkInstrument>,
}

enum SdkInstrument {
    Gauge(opentelemetry::metrics::Gauge<f64>),
    Histogram(opentelemetry::metrics::Histogram<f64>),
}

impl Instrument {
    fn update(&self, action: impl FnOnce(&mut Totals)) {
        if let Ok(mut totals) = self.totals.try_lock() {
            totals.observed = true;
            action(&mut totals);
        } else {
            self.lost.fetch_add(1, Ordering::Relaxed);
        }
    }
}

impl CounterFn for Instrument {
    /// Justified: This observation or protected-carrier primitive executes inside the explicit operation and delivery machinery; instrumenting it recursively would make observation observe itself.
    /// Coverage exception for (´rule:cli:span-coverage´); the enclosing caller's declared span and the focused test exercising that operation cover this item.
    fn increment(&self, value: u64) {
        let previous = self
            .counter
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |old| Some(old.saturating_add(value)))
            .unwrap_or_else(|old| old);
        self.counter_observed.store(true, Ordering::Release);
        if previous.checked_add(value).is_none() {
            self.counter_lost.fetch_add(1, Ordering::Relaxed);
            self.lost.fetch_add(1, Ordering::Relaxed);
        }
    }
    /// Justified: This observation or protected-carrier primitive executes inside the explicit operation and delivery machinery; instrumenting it recursively would make observation observe itself.
    /// Coverage exception for (´rule:cli:span-coverage´); the enclosing caller's declared span and the focused test exercising that operation cover this item.
    fn absolute(&self, value: u64) {
        self.counter.fetch_max(value, Ordering::Relaxed);
        self.counter_observed.store(true, Ordering::Release);
    }
}

impl GaugeFn for Instrument {
    /// Justified: This observation or protected-carrier primitive executes inside the explicit operation and delivery machinery; instrumenting it recursively would make observation observe itself.
    /// Coverage exception for (´rule:cli:span-coverage´); the enclosing caller's declared span and the focused test exercising that operation cover this item.
    fn increment(&self, value: f64) {
        if value.is_finite() {
            self.update(|t| {
                t.gauge += value;
                if let Some(SdkInstrument::Gauge(gauge)) = &self.sdk {
                    gauge.record(t.gauge, &[]);
                }
            });
        } else {
            self.lost.fetch_add(1, Ordering::Relaxed);
        }
    }
    /// Justified: This observation or protected-carrier primitive executes inside the explicit operation and delivery machinery; instrumenting it recursively would make observation observe itself.
    /// Coverage exception for (´rule:cli:span-coverage´); the enclosing caller's declared span and the focused test exercising that operation cover this item.
    fn decrement(&self, value: f64) {
        GaugeFn::increment(self, -value);
    }
    /// Justified: This observation or protected-carrier primitive executes inside the explicit operation and delivery machinery; instrumenting it recursively would make observation observe itself.
    /// Coverage exception for (´rule:cli:span-coverage´); the enclosing caller's declared span and the focused test exercising that operation cover this item.
    fn set(&self, value: f64) {
        if value.is_finite() {
            self.update(|t| {
                t.gauge = value;
                if let Some(SdkInstrument::Gauge(gauge)) = &self.sdk {
                    gauge.record(t.gauge, &[]);
                }
            });
        } else {
            self.lost.fetch_add(1, Ordering::Relaxed);
        }
    }
}

impl HistogramFn for Instrument {
    /// Justified: This observation or protected-carrier primitive executes inside the explicit operation and delivery machinery; instrumenting it recursively would make observation observe itself.
    /// Coverage exception for (´rule:cli:span-coverage´); the enclosing caller's declared span and the focused test exercising that operation cover this item.
    fn record(&self, value: f64) {
        if !value.is_finite() || value < 0.0 {
            self.lost.fetch_add(1, Ordering::Relaxed);
            return;
        }
        self.update(|t| {
            t.count = t.count.saturating_add(1);
            t.sum += value;
            let bucket = self.bounds.iter().position(|b| value <= *b).unwrap_or(4);
            t.buckets[bucket] = t.buckets[bucket].saturating_add(1);
            if let Some(SdkInstrument::Histogram(histogram)) = &self.sdk {
                histogram.record(value, &[]);
            }
        });
    }
}

/// One local recorder shared by metrics API handles and JSON snapshots.
#[derive(Clone)]
pub(super) struct JsonRecorder {
    instruments: Arc<BTreeMap<(String, String, String), Arc<Instrument>>>,
    pub(super) lost: Arc<AtomicU64>,
    counter_lost: Arc<AtomicU64>,
}

struct InstrumentSpec {
    stem: &'static str,
    measure: &'static str,
    kind: &'static str,
    unit: &'static str,
    operations: &'static [&'static str],
    outcomes: bool,
    bounds: [f64; 4],
}

impl JsonRecorder {
    pub(super) fn with_profile(meter: Option<&opentelemetry::metrics::Meter>, profile: CheckedProfile) -> Self {
        let source = profile.source();
        let specs = source
            .instruments
            .iter()
            .map(|instrument| {
                let operations = match instrument.operations {
                    OperationDimensions::None => &[""][..],
                    OperationDimensions::Names(key) => {
                        source
                            .operations
                            .iter()
                            .find(|operation| operation.key == key)
                            .expect("validated operation reference")
                            .operation_names
                    }
                };
                InstrumentSpec {
                    stem: instrument.stem,
                    measure: instrument.suffix,
                    kind: match instrument.kind {
                        InstrumentKind::Counter => "counter",
                        InstrumentKind::Gauge => "gauge",
                        InstrumentKind::Histogram => "histogram",
                    },
                    unit: instrument.unit.name(),
                    operations,
                    outcomes: instrument.outcomes,
                    bounds: instrument.bounds.unwrap_or([0.0; 4]),
                }
            })
            .collect();
        Self::from_specs(meter, specs)
    }

    fn from_specs(meter: Option<&opentelemetry::metrics::Meter>, specs: Vec<InstrumentSpec>) -> Self {
        let lost = Arc::new(AtomicU64::new(0));
        let counter_lost = Arc::new(AtomicU64::new(0));
        let mut instruments = BTreeMap::new();
        #[cfg(debug_assertions)]
        let mut constructed_names = std::collections::BTreeSet::new();
        for InstrumentSpec {
            stem,
            measure,
            kind,
            unit,
            operations,
            outcomes,
            bounds,
        } in specs
        {
            let outcomes: &[&str] = if outcomes { &OUTCOMES } else { &[""] };
            for operation in operations {
                for outcome in outcomes {
                    // The finite outcome is part of the SDK instrument name; no
                    // unbounded label can create a provider series.
                    let sdk_name = format!(
                        "{stem}__{measure}{}{}{}{}",
                        if operation.is_empty() { "" } else { "__" },
                        operation,
                        if outcome.is_empty() { "" } else { "__" },
                        outcome
                    );
                    #[cfg(debug_assertions)]
                    note_constructed_name(&mut constructed_names, sdk_name.clone());
                    let counter = Arc::new(AtomicU64::new(0));
                    let counter_observed = Arc::new(AtomicBool::new(false));
                    if kind == "counter"
                        && let Some(meter) = meter
                    {
                        let total = counter.clone();
                        let observed = counter_observed.clone();
                        meter
                            .u64_observable_counter(sdk_name.clone())
                            .with_unit(unit)
                            .with_callback(move |observer| {
                                if observed.load(Ordering::Acquire) {
                                    observer.observe(total.load(Ordering::Relaxed), &[]);
                                }
                            })
                            .build();
                    }
                    let sdk = meter.filter(|_| kind != "counter").map(|meter| match kind {
                        "gauge" => SdkInstrument::Gauge(meter.f64_gauge(sdk_name).with_unit(unit).build()),
                        _ => SdkInstrument::Histogram(
                            meter
                                .f64_histogram(sdk_name)
                                .with_unit(unit)
                                .with_boundaries(bounds.to_vec())
                                .build(),
                        ),
                    });
                    let replaced = instruments.insert(
                        (format!("{stem}__{measure}"), (*outcome).into(), (*operation).into()),
                        Arc::new(Instrument {
                            kind,
                            unit,
                            bounds,
                            totals: Mutex::new(Totals::default()),
                            counter,
                            counter_observed,
                            counter_lost: counter_lost.clone(),
                            lost: lost.clone(),
                            sdk,
                        }),
                    );
                    // (´inv:cli:catalogue-keys´)
                    debug_assert!(replaced.is_none(), "constructed instrument keys must be distinct");
                }
            }
        }
        Self {
            instruments: Arc::new(instruments),
            lost,
            counter_lost,
        }
    }

    fn instrument(&self, key: &Key, kind: &str) -> Option<Arc<Instrument>> {
        let mut outcome = "";
        let mut operation = "";
        let mut seen = std::collections::BTreeSet::new();
        for label in key.labels() {
            if label.value().is_empty() || !seen.insert(label.key()) {
                self.lost.fetch_add(1, Ordering::Relaxed);
                return None;
            }
            match label.key() {
                "outcome" => outcome = label.value(),
                "operation" => operation = label.value(),
                _ => {
                    self.lost.fetch_add(1, Ordering::Relaxed);
                    return None;
                }
            }
        }
        let instrument = self
            .instruments
            .iter()
            .find(|((name, attribute, op), instrument)| {
                name == key.name() && attribute == outcome && op == operation && instrument.kind == kind
            })
            .map(|(_, instrument)| instrument.clone());
        if instrument.is_none() {
            self.lost.fetch_add(1, Ordering::Relaxed);
        }
        instrument
    }

    fn describe(&self, key: &KeyName, unit: Option<Unit>, kind: &str) {
        let valid = self.instruments.iter().any(|((name, _, _), i)| {
            name == key.as_str()
                && i.kind == kind
                && unit.is_some_and(|u| u.as_str() == i.unit || (i.unit == "operations" && u == Unit::Count))
        });
        if !valid {
            self.lost.fetch_add(1, Ordering::Relaxed);
        }
    }

    #[cfg(test)]
    pub(super) fn with_locked_totals(&self, action: impl FnOnce()) {
        let _guards: Vec<_> = self
            .instruments
            .values()
            .map(|instrument| instrument.totals.lock().unwrap())
            .collect();
        action();
    }

    pub(super) fn snapshot(&self, full_trace: bool) -> Value {
        let mut rows = Vec::new();
        let mut unobserved = 0;
        for ((name, outcome, operation), instrument) in self.instruments.iter() {
            let totals = if instrument.kind == "counter" {
                Some(Totals {
                    observed: instrument.counter_observed.load(Ordering::Acquire),
                    counter: instrument.counter.load(Ordering::Relaxed),
                    ..Totals::default()
                })
            } else {
                instrument.totals.try_lock().ok().map(|t| t.clone())
            };
            if let Some(t) = totals {
                if !t.observed {
                    unobserved += 1;
                    if !full_trace {
                        continue;
                    }
                }
                // Operation-attributed records series are counters. Do not repeat
                // inapplicable histogram, gauge or resource fields per operation.
                if !operation.is_empty() {
                    rows.push(json!({"name":name,"kind":instrument.kind,"unit":instrument.unit,
                        "outcome":outcome,"operation":operation,"counter":t.counter}));
                    continue;
                }
                rows.push(
                    json!({"name":name,"kind":instrument.kind,"unit":instrument.unit,"outcome":outcome,"operation":operation,
                    "counter":if name.ends_with("work_bytes") && !t.observed {None}else{Some(t.counter)},"gauge":if name.ends_with("resource_current_bytes") && !t.observed {None}else{Some(t.gauge)},"count":t.count,"sum":t.sum,"buckets":t.buckets,
                    "resource_scope":"reported operation-owned bytes only; unavailable contexts excluded",
                    "boundaries":instrument.bounds,"bucket_aggregation":"disjoint; final bucket is above last boundary"}),
                );
            } else {
                self.lost.fetch_add(1, Ordering::Relaxed);
            }
        }
        json!({"instruments":rows,"declared_series":self.instruments.len(),"declared_but_unobserved":unobserved,"roster":if full_trace {"full"} else {"observed"},"lost_updates":self.lost.load(Ordering::Relaxed),"lost_counter_updates":self.counter_lost.load(Ordering::Relaxed),"counter_accuracy":if self.counter_lost.load(Ordering::Relaxed)==0 {"exact"}else{"inexact_overflow"},"floating_point_accuracy":"estimated"})
    }
}

impl Recorder for JsonRecorder {
    /// Justified: This observation or protected-carrier primitive executes inside the explicit operation and delivery machinery; instrumenting it recursively would make observation observe itself.
    /// Coverage exception for (´rule:cli:span-coverage´); the enclosing caller's declared span and the focused test exercising that operation cover this item.
    fn describe_counter(&self, key: KeyName, unit: Option<Unit>, _description: SharedString) {
        self.describe(&key, unit, "counter");
    }
    /// Justified: This observation or protected-carrier primitive executes inside the explicit operation and delivery machinery; instrumenting it recursively would make observation observe itself.
    /// Coverage exception for (´rule:cli:span-coverage´); the enclosing caller's declared span and the focused test exercising that operation cover this item.
    fn describe_gauge(&self, key: KeyName, unit: Option<Unit>, _description: SharedString) {
        self.describe(&key, unit, "gauge");
    }
    /// Justified: This observation or protected-carrier primitive executes inside the explicit operation and delivery machinery; instrumenting it recursively would make observation observe itself.
    /// Coverage exception for (´rule:cli:span-coverage´); the enclosing caller's declared span and the focused test exercising that operation cover this item.
    fn describe_histogram(&self, key: KeyName, unit: Option<Unit>, _description: SharedString) {
        self.describe(&key, unit, "histogram");
    }
    /// Justified: This observation or protected-carrier primitive executes inside the explicit operation and delivery machinery; instrumenting it recursively would make observation observe itself.
    /// Coverage exception for (´rule:cli:span-coverage´); the enclosing caller's declared span and the focused test exercising that operation cover this item.
    fn register_counter(&self, key: &Key, _metadata: &Metadata<'_>) -> Counter {
        self.instrument(key, "counter").map_or_else(Counter::noop, Counter::from_arc)
    }
    /// Justified: This observation or protected-carrier primitive executes inside the explicit operation and delivery machinery; instrumenting it recursively would make observation observe itself.
    /// Coverage exception for (´rule:cli:span-coverage´); the enclosing caller's declared span and the focused test exercising that operation cover this item.
    fn register_gauge(&self, key: &Key, _metadata: &Metadata<'_>) -> Gauge {
        self.instrument(key, "gauge").map_or_else(Gauge::noop, Gauge::from_arc)
    }
    /// Justified: This observation or protected-carrier primitive executes inside the explicit operation and delivery machinery; instrumenting it recursively would make observation observe itself.
    /// Coverage exception for (´rule:cli:span-coverage´); the enclosing caller's declared span and the focused test exercising that operation cover this item.
    fn register_histogram(&self, key: &Key, _metadata: &Metadata<'_>) -> Histogram {
        self.instrument(key, "histogram")
            .map_or_else(Histogram::noop, Histogram::from_arc)
    }
}
