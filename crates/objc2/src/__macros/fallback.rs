#[doc(hidden)]
#[macro_export]
macro_rules! __fallback_if_not_set {
    (
        ()
        ($($fallback:tt)*)
    ) => {
        $($fallback)*
    };
    (
        ($($actual:tt)+)
        ($($_fallback:tt)*)
    ) => {
        $($actual)+
    };
}

/// Maps the value of `#[init = ...]` to a [`ClassType::Init`] type.
///
/// [`ClassType::Init`]: crate::ClassType::Init
#[doc(hidden)]
#[macro_export]
macro_rules! __init_kind {
    (available) => {
        $crate::InitAvailable
    };
    (unavailable) => {
        $crate::InitUnavailable
    };
    ($($invalid:tt)*) => {
        $crate::__macros::compile_error!($crate::__macros::concat!(
            "#[init = ",
            $crate::__macros::stringify!($($invalid)*),
            "] is not supported, use #[init = available] or #[init = unavailable]",
        ))
    };
}

/// The default [`ClassType::Init`] of a class defined with `define_class!`.
///
/// A class without instance variables can inherit the superclass' value,
/// since the superclass' `init` fully initializes it. A class with instance
/// variables can't: a subclass calling `init` on it would reach the
/// superclass' `init`, which leaves its instance variables uninitialized
/// (unless the class overrides `init`, which `#[init = available]` is for).
///
/// [`ClassType::Init`]: crate::ClassType::Init
#[doc(hidden)]
#[macro_export]
macro_rules! __define_class_default_init {
    (() ($($superclass_init:tt)*)) => {
        $($superclass_init)*
    };
    (($($ivars:tt)+) ($($superclass_init:tt)*)) => {
        $crate::InitUnavailable
    };
}
