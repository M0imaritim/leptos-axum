use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_navigate;

use crate::hooks::use_auth::use_auth;

#[component]
pub fn Dashboard() -> impl IntoView {
    let auth = use_auth();
    let navigate = use_navigate();

    // Redirect if not authenticated
    Effect::new(move || {
        if !auth.is_authenticated() {
            navigate("/login", Default::default());
        }
    });

    let user = move || auth.get_user();

    view! {
        <div class="container mx-auto px-4 py-8">
            <Show
                when=move || user().is_some()
                fallback=|| view! {
                    <div class="flex items-center justify-center min-h-screen">
                        <div class="animate-spin rounded-full h-12 w-12 border-4 border-purple-600 border-t-transparent"></div>
                    </div>
                }
            >
                {move || {
                    let user_data = user().unwrap();
                    view! {
                        <div>
                            <div class="mb-8">
                                <h1 class="text-3xl font-bold text-gray-900">
                                    "Welcome, " {user_data.full_name.clone()}
                                </h1>
                                <p class="text-gray-600 mt-2">
                                    {if user_data.is_runner {
                                        if user_data.is_verified_runner {
                                            "You are a verified runner"
                                        } else {
                                            "Your runner verification is pending"
                                        }
                                    } else {
                                        "Manage your tasks and errands"
                                    }}
                                </p>
                            </div>

                            <div class="grid md:grid-cols-3 gap-6">
                                <div class="bg-white p-6 rounded-lg shadow">
                                    <h3 class="text-lg font-semibold mb-2">"Active Tasks"</h3>
                                    <p class="text-3xl font-bold text-purple-600">"0"</p>
                                </div>

                                <div class="bg-white p-6 rounded-lg shadow">
                                    <h3 class="text-lg font-semibold mb-2">"Completed Tasks"</h3>
                                    <p class="text-3xl font-bold text-green-600">"0"</p>
                                </div>

                                <div class="bg-white p-6 rounded-lg shadow">
                                    <h3 class="text-lg font-semibold mb-2">"Total Spent"</h3>
                                    <p class="text-3xl font-bold text-blue-600">"KSh 0"</p>
                                </div>
                            </div>

                            <div class="mt-8">
                                <h2 class="text-2xl font-bold mb-4">"Quick Actions"</h2>
                                <div class="grid md:grid-cols-2 gap-4">
                                    <A
                                        href="/tasks/create"
                                        class="bg-gradient-to-r from-purple-600 to-blue-600 text-white p-6 rounded-lg hover:opacity-90 transition text-center"
                                    >
                                        <svg class="w-12 h-12 mx-auto mb-2" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 4v16m8-8H4"></path>
                                        </svg>
                                        "Create New Task"
                                    </A>

                                    <A
                                        href="/tasks"
                                        class="bg-white border-2 border-purple-600 text-purple-600 p-6 rounded-lg hover:bg-purple-50 transition text-center"
                                    >
                                        <svg class="w-12 h-12 mx-auto mb-2" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 5H7a2 2 0 00-2 2v12a2 2 0 002 2h10a2 2 0 002-2V7a2 2 0 00-2-2h-2M9 5a2 2 0 002 2h2a2 2 0 002-2M9 5a2 2 0 012-2h2a2 2 0 012 2"></path>
                                        </svg>
                                        "View My Tasks"
                                    </A>
                                </div>
                            </div>

                            <Show when=move || user_data.is_runner && !user_data.is_verified_runner>
                                <div class="mt-8 bg-yellow-50 border border-yellow-400 text-yellow-800 px-6 py-4 rounded-lg">
                                    <h3 class="font-semibold mb-2">"Complete Your Verification"</h3>
                                    <p class="mb-4">"Upload your ID and police clearance certificate to start accepting tasks."</p>
                                    <A
                                        href="/verification"
                                        class="inline-block bg-yellow-600 text-white px-6 py-2 rounded-lg hover:bg-yellow-700 transition"
                                    >
                                        "Complete Verification"
                                    </A>
                                </div>
                            </Show>
                        </div>
                    }
                }}
            </Show>
        </div>
    }
}