# Localize errors with es-fluent

Derive `KorumaAllFluent` to make generated validation failures implement `FluentMessage`, then
render them with the es-fluent localizer owned by your application. Koruma does not select or store
the active locale.

This guide assumes the application already has an
[es-fluent](https://github.com/stayhydated/es-fluent) localizer such as `EmbeddedI18n`.

## Enable Fluent support

```toml
[dependencies]
koruma = { version = "0.16", features = ["derive", "fluent"] }
es-fluent = "0.24"
```

Koruma 0.16 uses es-fluent 0.24. Keep the application localizer and its es-fluent
manager dependencies on that same version line so their `FluentMessage` traits
match.

For localized built-in validators, also add `koruma-collection` with `fluent`, or use
`full-fluent` when the optional validators are needed.

## Define a localized validator

`EsFluent` derives a snake-case message ID from the validator type. This validator uses the
message ID `even_validation`:

```fluent
even_validation = The value { $actual } must be even.
```

Add the message to each locale in the application's es-fluent asset layout, then derive
`EsFluent` on the validator and `KorumaAllFluent` on the validated type:

```rust,ignore
use es_fluent::EsFluent;
use koruma::{Koruma, KorumaAllFluent, Validate, validator};

#[validator]
#[derive(Clone, Debug, EsFluent)]
pub struct EvenValidation {
    #[fluent(value = |value: &i32| value.to_string())]
    actual: i32,
}

impl Validate<i32> for EvenValidation {
    fn validate(&self, value: &i32) -> bool {
        *value % 2 == 0
    }
}

#[derive(Koruma, KorumaAllFluent)]
pub struct User {
    #[koruma(EvenValidation)]
    pub id: i32,

    #[koruma(each(EvenValidation))]
    pub team_ids: Vec<i32>,
}
```

Use the application's selected localizer to render either a typed validator failure or the
aggregate generated error:

```rust,ignore
let user = User {
    id: 3,
    team_ids: vec![2, 3, 4],
};

if let Err(errors) = user.validate() {
    println!("{}", i18n::localize(&errors));

    if let Some(error) = errors.id().even_validation() {
        println!("{}", i18n::localize(error));
    }

    for error in errors.id().all() {
        println!("{}", i18n::localize(&error));
    }
}
```

Here, `i18n::localize(...)` is an application helper around the selected `EmbeddedI18n`.
Passing the localizer through application state works the same way.

## Render nested failures

Derive `KorumaAllFluent` on both parent and child, as in the executable
`Account` and `AccountSettings` example. Each nested error supplies its own
`FluentMessage` implementation. An absent `Option<Child>` and a valid child
both contribute no text to the parent message.

## Render element failures

The aggregate joins nonempty direct, nested, and newtype messages with newlines.
It omits `each(...)` failures, even when they are the only failures. In that case
`validate()` still returns `Err` and the aggregate message is empty.

Use `element_errors()` to keep each failing index alongside its localized messages.
For the `User` above, this loop reports `team_ids[1]` for the odd value `3`.
No direct validator on `team_ids` is required.

```rust,ignore
if let Err(errors) = user.validate() {
    for (index, element) in errors.team_ids().element_errors() {
        for error in element.all() {
            println!("team_ids[{index}]: {}", i18n::localize(&error));
        }
    }
}
```
