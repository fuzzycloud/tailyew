use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <div class="overflow-x-auto w-full">
        <Table variants={vec![TableVariant::Zebra, TableVariant::Small]}>
        <caption class="text-left p-3 font-semibold">{"Project builds"}</caption>
        <thead>
        <tr>
        <th scope="col">{"Project"}</th>
        <th scope="col">{"Language"}</th>
        <th scope="col">{"Status"}</th>
        </tr>
        </thead>
        <tbody>
        <tr>
        <th scope="row">{"TailYew"}</th>
        <td>{"Rust"}</td>
        <td>{"Passing"}</td>
        </tr>
        <tr>
        <th scope="row">{"Docs"}</th>
        <td>{"WebAssembly"}</td>
        <td>{"Deployed"}</td>
        </tr>
        </tbody>
        </Table>
        </div>
    }
}
