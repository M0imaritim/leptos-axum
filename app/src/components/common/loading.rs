use leptos::prelude::*;

#[component]
pub fn Loading(
    #[prop(optional)] size: Option<LoadingSize>,
    #[prop(optional)] text: Option<&'static str>,
) -> impl IntoView {
    let size = size.unwrap_or(LoadingSize::Medium);
    
    let spinner_size = match size {
        LoadingSize::Small => "w-4 h-4",
        LoadingSize::Medium => "w-8 h-8",
        LoadingSize::Large => "w-12 h-12",
    };
    
    view! {
        <div class="flex flex-col items-center justify-center gap-3">
            <div class=format!("animate-spin rounded-full border-4 border-purple-200 border-t-purple-600 {}", spinner_size)></div>
            {text.map(|t| view! { <p class="text-gray-600">{t}</p> })}
        </div>
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum LoadingSize {
    Small,
    Medium,
    Large,
}