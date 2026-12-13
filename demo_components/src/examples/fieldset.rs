use daisyui::prelude::*;
use yew::prelude::*;

#[function_component(Demo)]
pub fn demo() -> Html {
    html! {
        <Fieldset class="bg-base-200 border border-base-300 rounded-box p-5 w-full max-w-sm">
        <FieldsetLegend>{"Profile"}</FieldsetLegend>
        <Label html_for="profile-name">{"Display name"}</Label>
        <TextInput id="profile-name" name="display_name" placeholder="Ada Lovelace" />
        <Label html_for="profile-bio">{"Short bio"}</Label>
        <Textarea id="profile-bio" name="bio" placeholder="A little about yourself" />
        </Fieldset>
    }
}
