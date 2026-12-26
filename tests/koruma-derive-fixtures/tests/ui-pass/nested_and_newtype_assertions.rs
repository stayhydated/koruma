use std::io::Result;

use koruma_derive::{validator, Koruma};
use renamed_koruma::Validate;

#[validator]
#[derive(Debug)]
pub struct PositiveValidation {
    actual: i32,
}

impl Validate<i32> for PositiveValidation {
    fn validate(&self, value: &i32) -> bool {
        *value > 0
    }
}

#[derive(Koruma)]
struct Child {
    #[koruma(PositiveValidation)]
    value: i32,
}

// Neither ValidateExt nor ValidationError is imported by this consumer.
pub struct ManualChild(Child);

impl renamed_koruma::ValidateExt for ManualChild {
    type Error = ChildKorumaValidationError;

    fn validate(&self) -> ::core::result::Result<(), Self::Error> {
        self.0.validate()
    }
}

impl renamed_koruma::NewtypeValidation for ManualChild {}

#[derive(Koruma)]
#[koruma(newtype, try_new, try_from)]
pub struct ChildId {
    #[koruma(PositiveValidation)]
    value: i32,
}

#[derive(Koruma)]
struct Parent {
    #[koruma(nested)]
    required_child: Child,
    #[koruma(nested)]
    optional_child: Option<Child>,
    #[koruma(newtype)]
    required_id: ChildId,
    #[koruma(newtype)]
    optional_id: Option<ChildId>,
    #[koruma(nested)]
    manual_child: ManualChild,
    #[koruma(newtype)]
    manual_id: Option<ManualChild>,
}

fn main() -> Result<()> {
    let parent = Parent {
        required_child: Child { value: 1 },
        optional_child: None,
        required_id: ChildId::try_new(1).unwrap(),
        optional_id: Some(ChildId::try_from(2).unwrap()),
        manual_child: ManualChild(Child { value: 1 }),
        manual_id: Some(ManualChild(Child { value: 2 })),
    };
    assert!(parent.validate().is_ok());
    Ok(())
}
