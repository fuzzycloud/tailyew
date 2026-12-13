use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <Drawer id="workspace-sidebar" class="w-full min-h-40">
        <DrawerContent class="p-6">
        <DrawerTrigger>{"Open sidebar"}</DrawerTrigger>
        <p class="mt-4">{"Page content remains here."}</p>
        </DrawerContent>
        <DrawerSide class="z-30">
        <div class="bg-base-200 min-h-full w-64 p-6 space-y-5">
        <h3 class="font-bold">{"Workspace"}</h3>
        <Menu>
        <li>
        <a href="#/components">{"Browse components"}</a>
        </li>
        </Menu>
        <DrawerClose />
        </div>
        </DrawerSide>
        </Drawer>
    }
}
