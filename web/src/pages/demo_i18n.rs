use crate::pages::i18n::{DemoLanguage, DioxusShowcaseMessage};
use dioxus::prelude::*;
use es_fluent_manager_dioxus::use_i18n;
use iso_types::IntoEnumIterator as _;
use stayhydated_dioxus::{locale, select};

#[component]
pub(crate) fn DemoLanguageSwitcher() -> Element {
    let i18n = match use_i18n() {
        Ok(i18n) => i18n,
        Err(error) => {
            return rsx! {
                div { class: "locale-switcher-dropdown", "Failed to initialize i18n: {error}" }
            };
        },
    };

    let language_label = i18n.localize_message(&DioxusShowcaseMessage::LanguageLabel);
    let search_placeholder =
        i18n.localize_message(&DioxusShowcaseMessage::SearchLanguagesPlaceholder);
    let empty_message = i18n.localize_message(&DioxusShowcaseMessage::NoMatchingLanguages);
    let selected = DemoLanguage::from_requested_language(&i18n.requested_language());
    let mut selected_value = use_signal(move || Some(selected));
    let selected_for_effect = selected;
    use_effect(move || {
        let next_selected = Some(selected_for_effect);
        if selected_value() != next_selected {
            selected_value.set(next_selected);
        }
    });

    let items = use_hook(|| locale::items(DemoLanguage::iter()));
    let on_value_change = move |next_language: Option<DemoLanguage>| {
        let Some(next_language) = next_language else {
            return;
        };

        if Some(next_language) == selected_value() {
            return;
        }

        selected_value.set(Some(next_language));
        let _ = i18n.select_language(next_language);
    };

    rsx! {
        div { class: "locale-switcher-dropdown", lang: selected.code(),
            span { class: "locale-label", "{language_label}" }
            select::SearchableSelect::<DemoLanguage> {
                items,
                option_language: |language: DemoLanguage| language.code(),
                aria_label: language_label,
                placeholder: search_placeholder,
                empty_message,
                value: Some(selected_value.into()),
                on_value_change,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_configured_language_has_an_endonym() {
        let options = locale::items(DemoLanguage::iter());

        for option in &options {
            assert_ne!(
                option.label,
                option.value.code(),
                "missing endonym for {}",
                option.value.code()
            );
        }
        let label = |language| {
            options
                .iter()
                .find(|option| option.value == language)
                .expect("demo must configure this locale")
                .label
                .as_str()
        };
        assert_eq!(label(DemoLanguage::EnUs), "English");
        assert_eq!(label(DemoLanguage::FrFr), "Français");
        assert_ne!(label(DemoLanguage::ZhCn), label(DemoLanguage::ZhTw));
        assert_ne!(label(DemoLanguage::PtBr), label(DemoLanguage::PtPt));
    }
}
