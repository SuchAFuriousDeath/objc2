//! Calling `PartialInit::init` on a subclass of a class defined in Rust.
use objc2::rc::{Allocated, Retained};
use objc2::runtime::NSObject;
use objc2::{define_class, AnyThread, Ivars};

define_class!(
    // No ivars, so `init` is inherited as available from `NSObject`.
    #[unsafe(super(NSObject))]
    struct NoIvars;
);

define_class!(
    #[unsafe(super(NoIvars))]
    struct UnderNoIvars {
        extra: u32,
    }
);

define_class!(
    // Has ivars, but overrides `init` to initialize them.
    #[unsafe(super(NSObject))]
    #[init = available]
    struct OverridesInit {
        name: String,
    }

    impl OverridesInit {
        #[unsafe(method(init))]
        fn init(this: Allocated<Self>) -> Retained<Self> {
            this.set_ivars(Ivars::<Self> {
                name: "parent".into(),
            })
            .init()
        }
    }
);

define_class!(
    #[unsafe(super(OverridesInit))]
    struct UnderOverridesInit {
        extra: u32,
    }
);

#[test]
fn parent_without_ivars() {
    let obj = UnderNoIvars::alloc()
        .set_ivars(Ivars::<UnderNoIvars> { extra: 1 })
        .init();
    assert_eq!(*obj.extra(), 1);
}

#[test]
fn parent_overrides_init() {
    let obj = UnderOverridesInit::alloc()
        .set_ivars(Ivars::<UnderOverridesInit> { extra: 2 })
        .init();
    assert_eq!(*obj.extra(), 2);
    let parent: &OverridesInit = &obj;
    assert_eq!(parent.name(), "parent");
}
