#![cfg(feature = "fluent")]

use es_fluent::FluentMessage as _;
use koruma::{Koruma, KorumaAllFluent};
use koruma_collection::{collection, numeric};

#[derive(Koruma, KorumaAllFluent)]
pub struct Child {
    #[koruma(numeric::PositiveValidation::<_>)]
    count: i32,
}

#[derive(Koruma, KorumaAllFluent)]
struct Form {
    #[koruma(nested)]
    child: Child,
    #[koruma(collection::NonEmptyValidation::<_>, each(numeric::PositiveValidation::<_>))]
    items: Vec<i32>,
    #[koruma(nested)]
    other: Option<Child>,
}

#[test]
fn aggregate_includes_nested_messages_without_blank_lines_for_element_errors() {
    let errors = Form {
        child: Child { count: 0 },
        items: vec![-1],
        other: Some(Child { count: -2 }),
    }
    .validate()
    .unwrap_err();
    assert_eq!(errors.items().element_errors()[0].0, 0);
    let rendered = errors.to_fluent_string_with(&mut |key, _| key.id().as_str().to_owned());
    assert_eq!(rendered, "positive_validation\npositive_validation");
}

#[test]
fn aggregate_skips_valid_and_missing_children() {
    let errors = Form {
        child: Child { count: 1 },
        items: Vec::new(),
        other: None,
    }
    .validate()
    .unwrap_err();
    let rendered = errors.to_fluent_string_with(&mut |key, _| key.id().as_str().to_owned());
    assert_eq!(rendered, "non_empty_validation");
}

#[test]
fn nested_newtype_renders_only_failing_wrappers() {
    #[derive(Koruma, KorumaAllFluent)]
    #[koruma(newtype)]
    pub struct Wrapped(#[koruma(nested)] Child);

    #[derive(Koruma, KorumaAllFluent)]
    struct Parent {
        #[koruma(newtype)]
        required: Wrapped,
        #[koruma(newtype)]
        optional: Option<Wrapped>,
    }

    let errors = Parent {
        required: Wrapped(Child { count: 1 }),
        optional: Some(Wrapped(Child { count: 0 })),
    }
    .validate()
    .unwrap_err();
    let rendered = errors.to_fluent_string_with(&mut |key, _| key.id().as_str().to_owned());
    assert_eq!(rendered, "positive_validation");
}
