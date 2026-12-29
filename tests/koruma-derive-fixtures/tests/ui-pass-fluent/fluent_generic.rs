use es_fluent::{FluentMessage, FluentMessageLookup};
use koruma_derive::{Koruma, KorumaAllFluent, validator};
use renamed_koruma::Validate;

// The consumer's String alias must not change FluentMessage's return type.
pub use std::ffi::OsString as String;

#[validator]
#[derive(Debug)]
pub struct PositiveValidation<T> {
    actual: T,
}

impl Validate<i32> for PositiveValidation<i32> {
    fn validate(&self, value: &i32) -> bool {
        *value > 0
    }
}

impl FluentMessage for PositiveValidation<i32> {
    fn to_fluent_string_with(
        &self,
        _localize: &mut FluentMessageLookup<'_>,
    ) -> std::string::String {
        "must be positive".to_string()
    }
}

#[derive(Koruma, KorumaAllFluent)]
struct Item {
    #[koruma(PositiveValidation::<_>)]
    value: i32,
    #[koruma(each(PositiveValidation::<_>))]
    values: Vec<i32>,
}

fn main() {
    let errors = Item {
        value: 0,
        values: vec![1, -1],
    }
    .validate()
    .unwrap_err();
    assert_eq!(
        errors.to_fluent_string_with(&mut |_, _| std::string::String::new()),
        "must be positive"
    );
}
