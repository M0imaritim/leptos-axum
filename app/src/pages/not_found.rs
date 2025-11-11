use leptos::prelude::*;
use leptos_router::components::A;

#[component]
pub fn NotFound() -> impl IntoView {
    view! {
        <div class="min-h-screen flex items-center justify-center bg-gray-50 px-4">
            <div class="text-center">
                <h1 class="text-9xl font-bold text-purple-600">"404"</h1>
                <p class="text-2xl font-semibold text-gray-900 mt-4">"Page not found"</p>
                <p class="text-gray-600 mt-2 mb-8">
                    "Sorry, we couldn't find the page you're looking for."
                </p>
                <A href="/" attr:class="inline-flex items-center px-6 py-3 bg-gradient-to-r from-purple-600 to-blue-600 text-white font-semibold rounded-lg hover:opacity-90 transition">
                    <svg class="w-5 h-5 mr-2" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M10 19l-7-7m0 0l7-7m-7 7h18"></path>
                    </svg>
                    "Go back home"
                </A>
            </div>
        </div>
    }
}