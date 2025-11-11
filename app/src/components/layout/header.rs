use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_navigate;

use crate::hooks::use_auth::use_auth;

#[component]
pub fn Header() -> impl IntoView {
    let auth = use_auth();
    let (menu_open, set_menu_open) = signal(false);

    let handle_logout = move |_| {
        auth.logout();
        let navigate = use_navigate();
        navigate("/", Default::default());
    };

    view! {
        <nav class="fixed w-full bg-white shadow-sm z-50">
            <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
                <div class="flex justify-between items-center h-16">
                    <div class="flex items-center">
                        <div class="flex-shrink-0">
                            <A href="/" attr:class="text-2xl font-bold bg-gradient-to-r from-purple-600 to-blue-600 bg-clip-text text-transparent">
                                "RunSafi"
                            </A>
                        </div>
                    </div>
                    
                    // Desktop Navigation
                    <div class="hidden md:flex items-center space-x-8">
                        <A href="/#features" attr:class="text-gray-700 hover:text-purple-600 transition">
                            "Features"
                        </A>
                        <A href="/#how-it-works" attr:class="text-gray-700 hover:text-purple-600 transition">
                            "How It Works"
                        </A>
                        <A href="/#pricing" attr:class="text-gray-700 hover:text-purple-600 transition">
                            "Pricing"
                        </A>
                        <Show
                            when=move || auth.is_authenticated()
                            fallback=move || view! {
                                <A href="/login" attr:class="text-gray-700 hover:text-purple-600 transition">
                                    "Sign In"
                                </A>
                                <A href="/register" attr:class="bg-gradient-to-r from-purple-600 to-blue-600 text-white px-6 py-2 rounded-lg hover:opacity-90 transition">
                                    "Get Started"
                                </A>
                            }
                        >
                            <A href="/dashboard" attr:class="text-gray-700 hover:text-purple-600 transition">
                                "Dashboard"
                            </A>
                            <A href="/profile" attr:class="text-gray-700 hover:text-purple-600 transition">
                                {move || auth.get_user().map(|u| u.full_name).unwrap_or_else(|| "Profile".to_string())}
                            </A>
                            <button
                                on:click=handle_logout
                                class="bg-red-500 text-white px-6 py-2 rounded-lg hover:bg-red-600 transition"
                            >
                                "Logout"
                            </button>
                        </Show>
                    </div>
                    
                    // Mobile Menu Button
                    <div class="md:hidden">
                        <button 
                            class="text-gray-700"
                            on:click=move |_| set_menu_open.update(|open| *open = !*open)
                        >
                            <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 6h16M4 12h16M4 18h16"></path>
                            </svg>
                        </button>
                    </div>
                </div>
                
                // Mobile Menu
                <Show when=move || menu_open.get()>
                    <div class="md:hidden pb-4 space-y-2">
                        <A href="/#features" attr:class="block text-gray-700 hover:text-purple-600 py-2">
                            "Features"
                        </A>
                        <A href="/#how-it-works" attr:class="block text-gray-700 hover:text-purple-600 py-2">
                            "How It Works"
                        </A>
                        <A href="/#pricing" attr:class="block text-gray-700 hover:text-purple-600 py-2">
                            "Pricing"
                        </A>
                        <A href="/login" attr:class="block text-gray-700 hover:text-purple-600 py-2">
                            "Sign In"
                        </A>
                        <A href="/register" attr:class="block bg-gradient-to-r from-purple-600 to-blue-600 text-white px-6 py-2 rounded-lg text-center">
                            "Get Started"
                        </A>
                    </div>
                </Show>
            </div>
        </nav>
    }
}