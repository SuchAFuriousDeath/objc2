//! `#[init = ...]` with a `cfg` predicate.
use std::any::TypeId;

use objc2::runtime::NSObject;
use objc2::{define_class, ClassType, InitAvailable, InitUnavailable};

define_class!(
    #[unsafe(super(NSObject))]
    #[init = unavailable(target_os = "macos")]
    struct UnavailableOnMacOS;
);

define_class!(
    #[unsafe(super(NSObject))]
    #[init = available(target_os = "macos")]
    struct AvailableOnMacOS;
);

fn init_of<T: ClassType>() -> TypeId
where
    T::Init: 'static,
{
    TypeId::of::<T::Init>()
}

#[test]
fn unavailable_with_predicate() {
    let expected = if cfg!(target_os = "macos") {
        TypeId::of::<InitUnavailable>()
    } else {
        TypeId::of::<InitAvailable>()
    };

    assert_eq!(init_of::<UnavailableOnMacOS>(), expected);
}

#[test]
fn available_with_predicate() {
    let expected = if cfg!(target_os = "macos") {
        TypeId::of::<InitAvailable>()
    } else {
        TypeId::of::<InitUnavailable>()
    };

    assert_eq!(init_of::<AvailableOnMacOS>(), expected);
}
