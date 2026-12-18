use std::time::Duration;

use crate::describe::{
    MetricDescription, MetricValue, MetricVisitor, MetricsRs, MetricsRsKind, MetricsRsUnit,
};

pub(crate) const DEFAULT_METRIC_SAMPLING_INTERVAL: Duration = Duration::from_secs(30);

enum Handle {
    Counter(metrics::Counter),
    Gauge(metrics::Gauge),
    #[cfg_attr(not(feature = "rt"), allow(dead_code))]
    Histogram(metrics::Histogram),
}

/// One [metrics-rs](metrics) handle per entry of a metrics type's `METRICS`.
pub(crate) struct MetricHandles(Vec<Handle>);

impl MetricHandles {
    pub(crate) fn capture(
        metrics: impl Iterator<Item = &'static MetricsRs>,
        transform_fn: &mut dyn FnMut(&'static str) -> metrics::Key,
    ) -> Self {
        Self(
            metrics
                .map(|metric| {
                    let (name, labels) = transform_fn(metric.prefixed_name).into_parts();
                    match metric.kind {
                        MetricsRsKind::Counter => Handle::Counter(metrics::counter!(name, labels)),
                        MetricsRsKind::Gauge => Handle::Gauge(metrics::gauge!(name, labels)),
                        MetricsRsKind::Histogram => {
                            Handle::Histogram(metrics::histogram!(name, labels))
                        }
                    }
                })
                .collect(),
        )
    }

    pub(crate) fn describe(
        metrics: impl Iterator<Item = (&'static MetricDescription, &'static MetricsRs)>,
        transform_fn: &mut dyn FnMut(&'static str) -> metrics::Key,
    ) {
        for (description, metric) in metrics {
            let name = transform_fn(metric.prefixed_name).name().to_owned();
            let unit = match metric.unit {
                MetricsRsUnit::Count => metrics::Unit::Count,
                MetricsRsUnit::Microseconds => metrics::Unit::Microseconds,
                MetricsRsUnit::Percent => metrics::Unit::Percent,
            };
            let help = description.description();
            match metric.kind {
                MetricsRsKind::Counter => metrics::describe_counter!(name, unit, help),
                MetricsRsKind::Gauge => metrics::describe_gauge!(name, unit, help),
                MetricsRsKind::Histogram => metrics::describe_histogram!(name, unit, help),
            }
        }
    }

    /// A visitor that records each value into the handle at its position.
    pub(crate) fn emitter(&self) -> impl MetricVisitor + '_ {
        Emitter(self.0.iter())
    }
}

struct Emitter<'a>(std::slice::Iter<'a, Handle>);

impl MetricVisitor for Emitter<'_> {
    fn visit(&mut self, _: &'static MetricDescription, value: MetricValue<'_>) {
        let handle = self.0.next().expect("one handle per metric");
        match (handle, value) {
            (Handle::Counter(counter), MetricValue::Duration(duration)) => {
                counter.increment(duration.as_micros().try_into().unwrap_or(u64::MAX));
            }
            (Handle::Counter(counter), MetricValue::U64(count)) => counter.increment(count),
            // scale to microseconds in floating point to keep the remainder
            (Handle::Gauge(gauge), MetricValue::Duration(duration)) => {
                gauge.set(duration.as_secs_f64() * 1e6);
            }
            (Handle::Gauge(gauge), MetricValue::U64(count)) => gauge.set(count as f64),
            (Handle::Gauge(gauge), MetricValue::F64(value)) => gauge.set(value),
            #[cfg(feature = "rt")]
            (Handle::Histogram(histogram), MetricValue::Histogram(durations)) => {
                for bucket in durations.buckets() {
                    if bucket.count() > 0 {
                        // Use range.start as the representative value; the metrics-rs
                        // histogram handles its own bucketing from these raw values.
                        histogram.record_many(
                            // scale to microseconds in floating point to keep the remainder
                            bucket.range_start().as_secs_f64() * 1e6,
                            bucket.count() as usize,
                        );
                    }
                }
            }
            _ => unreachable!("a metric's value matches its kind"),
        }
    }
}
