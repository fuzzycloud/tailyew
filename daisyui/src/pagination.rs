use yew::prelude::*;
/// Controlled page navigation, including first/last and current-page semantics.
#[derive(Clone, Properties, PartialEq)]
pub struct PaginationProps {
    pub page: usize,
    pub total_pages: usize,
    #[prop_or_default]
    pub onchange: Callback<usize>,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or(AttrValue::from("Pagination"))]
    pub aria_label: AttrValue,
}
#[function_component(Pagination)]
pub fn pagination(props: &PaginationProps) -> Html {
    let total = props.total_pages.max(1);
    let page = props.page.clamp(1, total);
    let mut pages = vec![1];
    for n in page.saturating_sub(1).max(2)..=page.saturating_add(1).min(total.saturating_sub(1)) {
        pages.push(n);
    }
    if total > 1 {
        pages.push(total);
    }
    pages.sort_unstable();
    pages.dedup();
    let previous = props
        .onchange
        .reform(move |_| page.saturating_sub(1).max(1));
    let next = props
        .onchange
        .reform(move |_| page.saturating_add(1).min(total));
    html! { <nav aria-label={props.aria_label.clone()} class={classes!("join", props.class.clone())}>
        <button type="button" class="join-item btn" aria-label="Previous page" disabled={props.disabled || page == 1} onclick={previous}>{"‹"}</button>
        {for pages.iter().enumerate().map(|(i, &n)| {
            let gap = i > 0 && n > pages[i-1] + 1;
            let onclick = props.onchange.reform(move |_| n);
            html! { <>{if gap {html!{<span class="join-item btn btn-disabled" aria-hidden="true">{"…"}</span>}} else {Html::default()}}
                <button type="button" class={classes!("join-item", "btn", (n == page).then_some("btn-active"))}
                    aria-label={format!("Page {n}")} aria-current={(n == page).then_some("page")} disabled={props.disabled} {onclick}>{n}</button></> }
        })}
        <button type="button" class="join-item btn" aria-label="Next page" disabled={props.disabled || page == total} onclick={next}>{"›"}</button>
    </nav> }
}
