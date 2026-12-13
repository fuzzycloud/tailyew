use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <TabSet id="project-tabs" variants={vec![TabsVariant::Border]} aria_label="Project information" items={vec![TabItem::new("Overview", html!{<p>{"Your project overview."}</p>}),TabItem::new("Activity", html!{<p>{"Recent build activity."}</p>}),TabItem {label:"Disabled".into(),content:Html::default(),disabled:true},TabItem::new("Settings", html!{<p>{"Workspace settings."}</p>})]} class="w-full" />
    }
}
