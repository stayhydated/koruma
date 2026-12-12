# koruma

[![crates.io: koruma][crate-badge]][crate]

`koruma` is the application-facing facade for strongly typed field validation in the
[Koruma project][project]. It re-exports the core validation traits and, by default, the derives
and `#[validator]` attribute.

Requires Rust 1.100 or newer.

Add [`koruma-collection`][koruma-collection] when its built-in validators fit your rules.
The [API reference][api] documents the re-exported runtime contracts and macros.

## Features

The default feature set is `derive`. Runtime traits remain available without it.

| Feature | Default | Purpose |
| --- | --- | --- |
| `derive` | Yes | Re-exports `Koruma`, `KorumaAllDisplay`, and `#[validator]` from `koruma-derive`. |
| `fluent` | No | Enables `koruma-core/fluent` and forwards `fluent` to an enabled derive dependency; `KorumaAllFluent` also requires `derive`. |
| `internal-showcase` | No | Internal site support: enables `inventory`, `koruma-core/internal-showcase`, and showcase support in an enabled derive dependency. |

## Runtime validation

With or without the default features, you can implement `Validate` directly.

```rust
use koruma::Validate;

struct MinimumAge(u8);

impl Validate<u8> for MinimumAge {
    fn validate(&self, value: &u8) -> bool {
        *value >= self.0
    }
}

let minimum = MinimumAge(13);
assert!(!minimum.validate(&12));
assert!(minimum.validate(&13));
```

## Derived validation

With the default `derive` feature, declare a public custom validator and attach it to a
field. This complete example accepts ages of at least 13 and inspects an invalid
age through the generated accessor.

```rust
use koruma::*;
# #[cfg(feature = "derive")]
# mod example {
# use super::*;

#[validator]
#[derive(Debug)]
pub struct MinimumAge {
    min: u8,
    actual: u8,
}

impl Validate<u8> for MinimumAge {
    fn validate(&self, value: &u8) -> bool {
        *value >= self.min
    }
}

#[derive(Koruma)]
struct Signup {
    #[koruma(MinimumAge.min(13))]
    age: u8,
}

pub fn main() {
    let errors = (Signup { age: 8 })
        .validate()
        .expect_err("age 8 is below the minimum of 13");
    let failure = errors
        .age()
        .minimum_age()
        .expect("the minimum-age rule must fail");
    assert_eq!(*failure.actual(), 8);
}
# }
# fn main() {
#     #[cfg(feature = "derive")]
#     example::main();
# }
```

[crate-badge]: https://img.shields.io/crates/v/koruma.svg?label=koruma
[crate]: https://crates.io/crates/koruma
[project]: https://github.com/stayhydated/koruma
[koruma-collection]: https://crates.io/crates/koruma-collection
[api]: https://docs.rs/koruma/latest/koruma/
