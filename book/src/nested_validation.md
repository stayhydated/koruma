# Validate nested data

Use `#[koruma(nested)]` when a field has its own `ValidateExt` implementation and the parent
should retain that field's typed error tree.

## Validate a nested struct

Types that derive `Koruma` already implement `ValidateExt`:

```rust,ignore
use koruma::Koruma;
use koruma_collection::collection;

#[derive(Koruma)]
pub struct Address {
    #[koruma(collection::NonEmptyValidation::<_>)]
    pub city: String,
}

#[derive(Koruma)]
pub struct Customer {
    #[koruma(collection::NonEmptyValidation::<_>)]
    pub name: String,

    #[koruma(nested)]
    pub address: Address,
}

let customer = Customer {
    name: "Alice".to_string(),
    address: Address {
        city: String::new(),
    },
};

let errors = customer.validate().expect_err("address should fail");
if let Some(address_errors) = errors.address() {
    assert!(address_errors.city().non_empty_validation().is_some());
}
```

In an ordinary parent struct, a nested field accessor returns `Option<&NestedError>`. It is
`Some` only when that nested value produced errors, including when the source field itself is
required. This lets another parent field fail while a valid nested field has no stored error.

## Use optional nested fields

An `Option<Nested>` field skips `None` and validates the inner value for `Some`:

```rust,ignore
#[derive(Koruma)]
pub struct Customer {
    #[koruma(nested)]
    pub shipping_address: Option<Address>,
}
```

The generated `shipping_address()` accessor returns `Some(&AddressKorumaValidationError)` only
when a present address fails. Both a missing address and a valid address produce `None`.

## Implement nested validation by hand

A handwritten nested type implements `ValidateExt`. The parent calls `ValidateExt::validate`
even if the child has an inherent `validate` method. You can use fully qualified trait names
without importing the traits in the parent module.

The associated error must implement `ValidationError` and `Default`. Derive `Debug` as well
so the generated parent error can include the child in its debug output.

```rust,ignore
struct CustomAddress {
    city: String,
}

#[derive(Debug, Default)]
struct CustomAddressError {
    missing_city: bool,
}

impl koruma::ValidationError for CustomAddressError {
    fn is_empty(&self) -> bool {
        !self.missing_city
    }
}

impl koruma::ValidateExt for CustomAddress {
    type Error = CustomAddressError;

    fn validate(&self) -> Result<(), Self::Error> {
        if self.city.trim().is_empty() {
            Err(CustomAddressError { missing_city: true })
        } else {
            Ok(())
        }
    }
}
```

For transparent validation through a single-field wrapper, use
[validated newtypes](newtype_pattern.md) instead.
