macro_rules! derived_metrics {
    (
        [$metrics_name:ty] {
            stable {
                $(
                    $(#[$($attributes:tt)*])*
                    $vis:vis fn $name:ident($($args:tt)*) -> $ty:ty
                        => $kind:ident { $($annotation:tt)* }
                        $body:block
                )*
            }
            unstable {
                $(
                    $(#[$($unstable_attributes:tt)*])*
                    $unstable_vis:vis fn $unstable_name:ident($($unstable_args:tt)*) -> $unstable_ty:ty
                        => $unstable_kind:ident { $($unstable_annotation:tt)* }
                        $unstable_body:block
                )*
            }
        }
    ) => {
        impl $metrics_name {
            $(
                $(#[$($attributes)*])*
                $vis fn $name($($args)*) -> $ty $body
            )*
            $(
                $(#[$($unstable_attributes)*])*
                #[cfg(tokio_unstable)]
                $unstable_vis fn $unstable_name($($unstable_args)*) -> $unstable_ty $unstable_body
            )*
        }

        $crate::describe::describe_metrics!(
            @derived [$metrics_name] [DERIVED_METRICS DERIVED_METRICS_RS visit_derived] {
                stable {
                    $($name: $ty => $kind { $($annotation)* }),*
                }
                unstable {
                    $($unstable_name: $unstable_ty => $unstable_kind { $($unstable_annotation)* }),*
                }
            }
        );
        $crate::describe::metrics_api!($metrics_name);
    };
}

pub(crate) use derived_metrics;
