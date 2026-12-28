#![cfg(feature = "fluent")]

use es_fluent::FluentMessage;
use koruma::{Koruma, KorumaAllFluent};
use koruma_collection::{collection, numeric, string};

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

fn render_ids(message: &impl FluentMessage) -> String {
    message.to_fluent_string_with(&mut |key, _| key.id().as_str().to_owned())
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
    assert_eq!(
        render_ids(&errors),
        "positive_validation\npositive_validation"
    );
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
    assert_eq!(render_ids(&errors), "non_empty_validation");
}

#[test]
fn element_only_errors_keep_indices_and_render_separately() {
    #[derive(Koruma, KorumaAllFluent)]
    struct Post<'a> {
        #[koruma(each(string::AsciiValidation::<_>))]
        tags: Vec<&'a str>,
    }

    let errors = Post {
        tags: vec!["ok", "café"],
    }
    .validate()
    .unwrap_err();
    assert_eq!(render_ids(&errors), "");
    let [(index, element)] = errors.tags().element_errors() else {
        panic!("expected one failing tag");
    };
    assert_eq!(*index, 1);
    let failure = element.all().next().expect("expected an ASCII failure");
    assert_eq!(render_ids(&failure), "ascii_validation");
}

#[test]
fn mixed_field_keeps_the_lifetime_used_only_by_element_errors() {
    // The collection rule stores no references to the tags.
    #[derive(Debug)]
    struct AtMostOne;

    impl AtMostOne {
        fn __koruma_builder() -> Self {
            Self
        }
    }

    impl koruma::__private::CaptureValueRef<Vec<&str>> for AtMostOne {
        type Output = Self;

        fn capture_value_ref(self, _: &Vec<&str>) -> Self {
            self
        }
    }

    impl koruma::__private::BuildValidator for AtMostOne {
        type Validator = Self;

        fn build_validator(self) -> Self {
            self
        }
    }

    impl koruma::Validate<Vec<&str>> for AtMostOne {
        fn validate(&self, tags: &Vec<&str>) -> bool {
            tags.len() <= 1
        }
    }

    impl FluentMessage for AtMostOne {
        fn to_fluent_string_with(&self, _: &mut es_fluent::FluentMessageLookup<'_>) -> String {
            "too_many_tags".into()
        }
    }

    #[derive(Koruma, KorumaAllFluent)]
    struct Post<'a> {
        #[koruma(AtMostOne, each(string::AsciiValidation::<_>))]
        tags: Vec<&'a str>,
    }

    let tag = String::from("café");
    let errors = Post {
        tags: vec!["ok", &tag],
    }
    .validate()
    .unwrap_err();
    assert_eq!(render_ids(&errors), "too_many_tags");
    let [(index, element)] = errors.tags().element_errors() else {
        panic!("expected one failing tag");
    };
    assert_eq!(*index, 1);
    assert_eq!(
        render_ids(&element.all().next().unwrap()),
        "ascii_validation"
    );
}

#[test]
fn empty_translations_do_not_add_blank_lines() {
    #[derive(Koruma, KorumaAllFluent)]
    struct Handle {
        #[koruma(string::AsciiValidation::<_>, string::PrefixValidation::<_>.prefix("@"))]
        name: String,
    }

    let errors = Handle { name: "é".into() }.validate().unwrap_err();
    assert_eq!(render_ids(&errors), "ascii_validation\nprefix_validation");
    let rendered = errors.to_fluent_string_with(&mut |key, _| match key.id().as_str() {
        "ascii_validation" => String::new(),
        id => id.to_owned(),
    });
    assert_eq!(rendered, "prefix_validation");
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
    assert_eq!(render_ids(&errors), "positive_validation");
}
