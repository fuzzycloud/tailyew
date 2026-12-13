use demo_components::catalog::{
    canonical_slug, find_component, ComponentPage, ComponentPageProps, COMPONENTS,
};
use std::collections::HashSet;

#[test]
fn every_family_has_a_unique_route_and_compiled_source_example() {
    assert_eq!(COMPONENTS.len(), 68);
    let mut slugs = HashSet::new();
    for doc in COMPONENTS {
        assert!(slugs.insert(doc.slug), "duplicate {}", doc.slug);
        assert!(
            doc.source.contains("#[function_component(Demo)]"),
            "{}",
            doc.slug
        );
        assert!(
            doc.source.contains("use daisyui::prelude::*;"),
            "{}",
            doc.slug
        );
        assert!(!doc.props.is_empty(), "{} missing API", doc.slug);
        assert!(!doc.parts.is_empty(), "{} missing elements", doc.slug);
        assert!(!doc.notes.is_empty());
        assert!(find_component(doc.slug).is_some());
    }
    for (old, current) in [
        ("text_input", "input"),
        ("nav", "navbar"),
        ("step", "steps"),
    ] {
        assert_eq!(canonical_slug(old), current);
        assert!(find_component(old).is_some());
    }
}

#[tokio::test]
async fn all_68_documentation_pages_render_their_real_examples() {
    for doc in COMPONENTS {
        let slug = doc.slug;
        let html = yew::ServerRenderer::<ComponentPage>::with_props(move || ComponentPageProps {
            slug: slug.into(),
        })
        .hydratable(false)
        .render()
        .await;
        assert!(html.contains("Live example"), "{}", doc.slug);
        assert!(html.contains("Props reference"), "{}", doc.slug);
        assert!(html.contains("Behavior and composition"), "{}", doc.slug);
        assert!(!html.contains("Component not found"), "{}", doc.slug);
    }
}
