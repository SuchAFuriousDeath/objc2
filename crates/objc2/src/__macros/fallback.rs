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
            "] is not supported, use #[init = available], #[init = unavailable], ",
            "or one of them with a cfg predicate, e.g. #[init = unavailable(target_os = \"macos\")]",
        ))
    };
}

/// Emits [`ClassType::Init`] from the value of `#[init = ...]`, or from
/// `$fallback` if it isn't set.
///
/// `unavailable(predicate)` makes `init` unavailable where the `cfg`
/// predicate holds and available elsewhere, and `available(predicate)` the
/// other way around.
///
/// [`ClassType::Init`]: crate::ClassType::Init
#[doc(hidden)]
#[macro_export]
macro_rules! __class_type_init {
    (() ($($fallback:tt)*)) => {
        type Init = $($fallback)*;
    };
    ((unavailable($($predicate:tt)+)) $fallback:tt) => {
        #[cfg($($predicate)+)]
        type Init = $crate::InitUnavailable;
        #[cfg(not($($predicate)+))]
        type Init = $crate::InitAvailable;
    };
    ((available($($predicate:tt)+)) $fallback:tt) => {
        #[cfg($($predicate)+)]
        type Init = $crate::InitAvailable;
        #[cfg(not($($predicate)+))]
        type Init = $crate::InitUnavailable;
    };
    (($($init:tt)+) $fallback:tt) => {
        type Init = $crate::__init_kind!($($init)+);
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
