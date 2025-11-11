use leptos::prelude::*;
use leptos::ev;

#[component]
pub fn Button(
    #[prop(into)] on_click: Callback<ev::MouseEvent>,
    #[prop(optional)] variant: Option<ButtonVariant>,
    #[prop(optional)] disabled: bool,
    #[prop(optional)] full_width: bool,
    children: Children,
) -> impl IntoView {
    let variant = variant.unwrap_or(ButtonVariant::Primary);let base_classes = "px-6 py-3 rounded-lg font-semibold transition-all focus:outline-none focus:ring-2 focus:ring-offset-2";
    
    let variant_classes = match variant {
        ButtonVariant::Primary => "bg-gradient-to-r from-purple-600 to-blue-600 text-white hover:opacity-90 focus:ring-purple-500",
        ButtonVariant::Secondary => "bg-gray-200 text-gray-800 hover:bg-gray-300 focus:ring-gray-500",
        ButtonVariant::Outline => "border-2 border-purple-600 text-purple-600 hover:bg-purple-50 focus:ring-purple-500",
        ButtonVariant::Danger => "bg-red-600 text-white hover:bg-red-700 focus:ring-red-500",
        ButtonVariant::Ghost => "text-purple-600 hover:bg-purple-50 focus:ring-purple-500",
    };
    
    let width_class = if full_width { "w-full" } else { "" };
    let disabled_class = if disabled { "opacity-50 cursor-not-allowed" } else { "" };
    
    let classes = format!("{} {} {} {}", base_classes, variant_classes, width_class, disabled_class);
    
    view! {
        <button
            class=classes
            on:click=move |e| {
                if !disabled {
                    on_click.run(e);
                }
            }
            disabled=disabled
        >
            {children()}
        </button>
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum ButtonVariant {
    Primary,
    Secondary,
    Outline,
    Danger,
    Ghost,
}