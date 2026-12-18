//! Descriptions of the metrics in [`RuntimeMetrics`] and [`TaskMetrics`] that
//! no particular metrics library shapes, so that any backend can report them.
//!
//! [`RuntimeMetrics`]: crate::RuntimeMetrics
//! [`TaskMetrics`]: crate::TaskMetrics

use std::fmt;
use std::time::Duration;

/// What a metric's value for one interval is, and so how values combine
/// across intervals, workers or tasks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MetricKind {
    /// Events or time accumulated during the interval. Totals add up.
    Total,
    /// An instantaneous level at the end of the interval.
    Level,
    /// The highest value among workers or tasks.
    Max,
    /// The lowest value among workers or tasks.
    Min,
    /// An average over the interval. Means don't add up.
    Mean,
    /// A ratio of two values over the interval. Ratios don't add up.
    Ratio,
    /// The distribution of samples taken during the interval.
    /// Distributions merge bucket by bucket.
    Distribution,
}

/// The name, kind and description of one metric.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct MetricDescription {
    name: &'static str,
    kind: MetricKind,
    description: &'static str,
}

impl MetricDescription {
    pub(crate) const fn new(
        name: &'static str,
        kind: MetricKind,
        description: &'static str,
    ) -> Self {
        Self {
            name,
            kind,
            description,
        }
    }

    /// The name of the field or method the value comes from, such as `workers_count`.
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// What the value is.
    pub fn kind(&self) -> MetricKind {
        self.kind
    }

    /// A one-line description of the metric.
    pub fn description(&self) -> &'static str {
        self.description
    }
}

impl fmt::Debug for MetricDescription {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MetricDescription")
            .field("name", &self.name)
            .field("kind", &self.kind)
            .field("description", &self.description)
            .finish()
    }
}

/// One metric's value for an interval.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum MetricValue<'a> {
    /// A count.
    U64(u64),
    /// A ratio or other fractional value.
    F64(f64),
    /// A duration.
    Duration(Duration),
    /// A histogram of durations.
    #[cfg(feature = "rt")]
    #[cfg_attr(docsrs, doc(cfg(feature = "rt")))]
    Histogram(&'a crate::DurationHistogram),
    #[cfg(not(feature = "rt"))]
    #[doc(hidden)]
    #[allow(non_camel_case_types)]
    __lifetime(std::marker::PhantomData<&'a ()>),
}

/// Receives every metric of one interval, with its description.
///
/// Pass one to [`RuntimeMetrics::visit`](crate::RuntimeMetrics::visit) or
/// [`TaskMetrics::visit`](crate::TaskMetrics::visit).
///
/// ```
/// use tokio_metrics::{MetricDescription, MetricValue, MetricVisitor, TaskMetrics};
///
/// struct Print;
///
/// impl MetricVisitor for Print {
///     fn visit(&mut self, metric: &'static MetricDescription, value: MetricValue<'_>) {
///         println!("{} ({:?}): {:?}", metric.name(), metric.kind(), value);
///     }
/// }
///
/// TaskMetrics::default().visit(&mut Print);
/// ```
pub trait MetricVisitor {
    /// Called once per metric, in the order of the type's `metrics()`.
    fn visit(&mut self, description: &'static MetricDescription, value: MetricValue<'_>);
}

pub(crate) trait IntoMetricValue<'a> {
    fn into_metric_value(self) -> MetricValue<'a>;
}

impl<'a> IntoMetricValue<'a> for &'a u64 {
    fn into_metric_value(self) -> MetricValue<'a> {
        MetricValue::U64(*self)
    }
}

impl<'a> IntoMetricValue<'a> for &'a usize {
    fn into_metric_value(self) -> MetricValue<'a> {
        MetricValue::U64(*self as u64)
    }
}

impl<'a> IntoMetricValue<'a> for &'a Duration {
    fn into_metric_value(self) -> MetricValue<'a> {
        MetricValue::Duration(*self)
    }
}

#[cfg(feature = "rt")]
impl<'a> IntoMetricValue<'a> for &'a crate::DurationHistogram {
    fn into_metric_value(self) -> MetricValue<'a> {
        MetricValue::Histogram(self)
    }
}

impl<'a> IntoMetricValue<'a> for f64 {
    fn into_metric_value(self) -> MetricValue<'a> {
        MetricValue::F64(self)
    }
}

impl<'a> IntoMetricValue<'a> for Duration {
    fn into_metric_value(self) -> MetricValue<'a> {
        MetricValue::Duration(self)
    }
}

/// How the metrics-rs integration publishes one metric.
#[cfg(feature = "metrics-rs-integration")]
#[derive(Clone, Copy)]
pub(crate) struct MetricsRs {
    pub(crate) prefixed_name: &'static str,
    pub(crate) kind: MetricsRsKind,
    pub(crate) unit: MetricsRsUnit,
}

#[cfg(feature = "metrics-rs-integration")]
#[derive(Clone, Copy)]
pub(crate) enum MetricsRsKind {
    Counter,
    Gauge,
    #[cfg_attr(not(all(feature = "rt", tokio_unstable)), allow(dead_code))]
    Histogram,
}

#[cfg(feature = "metrics-rs-integration")]
#[derive(Clone, Copy)]
pub(crate) enum MetricsRsUnit {
    Count,
    Microseconds,
    Percent,
}

/// The unit the metrics-rs integration publishes a value type in.
#[cfg(feature = "metrics-rs-integration")]
pub(crate) trait MetricsRsUnitOf {
    const UNIT: MetricsRsUnit;
}

#[cfg(feature = "metrics-rs-integration")]
mod metrics_rs_units {
    use super::{MetricsRsUnit, MetricsRsUnitOf};
    use std::time::Duration;

    impl MetricsRsUnitOf for u64 {
        const UNIT: MetricsRsUnit = MetricsRsUnit::Count;
    }
    impl MetricsRsUnitOf for usize {
        const UNIT: MetricsRsUnit = MetricsRsUnit::Count;
    }
    impl MetricsRsUnitOf for f64 {
        const UNIT: MetricsRsUnit = MetricsRsUnit::Percent;
    }
    impl MetricsRsUnitOf for Duration {
        const UNIT: MetricsRsUnit = MetricsRsUnit::Microseconds;
    }
    #[cfg(feature = "rt")]
    impl MetricsRsUnitOf for crate::DurationHistogram {
        const UNIT: MetricsRsUnit = MetricsRsUnit::Microseconds;
    }
}

/// The metrics-rs instrument the integration publishes a kind as.
#[cfg(feature = "metrics-rs-integration")]
macro_rules! metrics_rs_kind {
    (Total) => {
        $crate::describe::MetricsRsKind::Counter
    };
    (Distribution) => {
        $crate::describe::MetricsRsKind::Histogram
    };
    ($kind:ident) => {
        $crate::describe::MetricsRsKind::Gauge
    };
}

/// Generates the description tables and visitor for an annotated list of
/// fields (`@fields`) or derived-metric methods (`@derived`).
///
/// Each entry reads `name: Type => Kind { help: "…" }`.
macro_rules! describe_metrics {
    (
        @$source:ident [$metrics_name:ty] [$table:ident $rs_table:ident $visit:ident] {
            stable {
                $(
                    $name:ident: $ty:ty => $kind:ident {
                        help: $help:literal $(,)?
                    }
                ),*
                $(,)?
            }
            unstable {
                $(
                    $unstable_name:ident: $unstable_ty:ty => $unstable_kind:ident {
                        help: $unstable_help:literal $(,)?
                    }
                ),*
                $(,)?
            }
        }
    ) => {
        impl $metrics_name {
            const $table: &'static [$crate::describe::MetricDescription] = &[
                $(
                    $crate::describe::MetricDescription::new(
                        stringify!($name),
                        $crate::describe::MetricKind::$kind,
                        $help,
                    ),
                )*
                $(
                    #[cfg(tokio_unstable)]
                    $crate::describe::MetricDescription::new(
                        stringify!($unstable_name),
                        $crate::describe::MetricKind::$unstable_kind,
                        $unstable_help,
                    ),
                )*
            ];

            #[cfg(feature = "metrics-rs-integration")]
            const $rs_table: &'static [$crate::describe::MetricsRs] = &[
                $(
                    $crate::describe::MetricsRs {
                        prefixed_name: concat!("tokio_", stringify!($name)),
                        kind: $crate::describe::metrics_rs_kind!($kind),
                        unit: <$ty as $crate::describe::MetricsRsUnitOf>::UNIT,
                    },
                )*
                $(
                    #[cfg(tokio_unstable)]
                    $crate::describe::MetricsRs {
                        prefixed_name: concat!("tokio_", stringify!($unstable_name)),
                        kind: $crate::describe::metrics_rs_kind!($unstable_kind),
                        unit: <$unstable_ty as $crate::describe::MetricsRsUnitOf>::UNIT,
                    },
                )*
            ];

            fn $visit(&self, visitor: &mut impl $crate::describe::MetricVisitor) {
                #[allow(unused_imports)]
                use $crate::describe::IntoMetricValue;
                #[allow(unused_mut, unused_variables)]
                let mut metrics = Self::$table.iter();
                $(
                    visitor.visit(
                        metrics.next().expect("one description per metric"),
                        $crate::describe::describe_metrics!(@value $source self $name),
                    );
                )*
                $(
                    #[cfg(tokio_unstable)]
                    visitor.visit(
                        metrics.next().expect("one description per metric"),
                        $crate::describe::describe_metrics!(@value $source self $unstable_name),
                    );
                )*
            }
        }
    };
    (@value fields $self:ident $name:ident) => {
        (&$self.$name).into_metric_value()
    };
    (@value derived $self:ident $name:ident) => {
        $self.$name().into_metric_value()
    };
}

/// Adds the public `metrics` and `visit`, and the metrics-rs table, to a
/// metrics type whose fields and derived metrics are described.
macro_rules! metrics_api {
    ($metrics_name:ty) => {
        impl $metrics_name {
            /// Every metric that [`visit`](Self::visit) reports, in the order it reports them.
            pub fn metrics() -> impl Iterator<Item = &'static $crate::describe::MetricDescription> {
                Self::FIELD_METRICS
                    .iter()
                    .chain(Self::DERIVED_METRICS.iter())
            }

            /// Passes every metric in [`metrics`](Self::metrics) to `visitor`, with its value.
            pub fn visit(&self, visitor: &mut impl $crate::describe::MetricVisitor) {
                self.visit_fields(visitor);
                self.visit_derived(visitor);
            }

            #[cfg(feature = "metrics-rs-integration")]
            pub(crate) fn metrics_rs() -> impl Iterator<Item = &'static $crate::describe::MetricsRs>
            {
                Self::FIELD_METRICS_RS
                    .iter()
                    .chain(Self::DERIVED_METRICS_RS.iter())
            }
        }

        #[cfg(test)]
        #[test]
        fn visit_reports_every_metric_in_order() {
            struct Names(Vec<&'static str>);
            impl $crate::describe::MetricVisitor for Names {
                fn visit(
                    &mut self,
                    description: &'static $crate::describe::MetricDescription,
                    _: $crate::describe::MetricValue<'_>,
                ) {
                    self.0.push(description.name());
                }
            }
            let mut names = Names(Vec::new());
            <$metrics_name>::default().visit(&mut names);
            let expected: Vec<_> = <$metrics_name>::metrics().map(|m| m.name()).collect();
            assert_eq!(names.0, expected);
        }
    };
}

pub(crate) use describe_metrics;
pub(crate) use metrics_api;
#[cfg(feature = "metrics-rs-integration")]
pub(crate) use metrics_rs_kind;
