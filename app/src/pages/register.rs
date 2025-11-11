use leptos::prelude::*;
// use leptos::task::spawn_local;
use wasm_bindgen_futures::spawn_local;
use leptos::ev;
use leptos_router::components::A;
use leptos_router::hooks::use_navigate;

use crate::components::common::{Button, Loading};
use crate::{api::register_user, hooks::use_auth::use_auth};

#[component]
pub fn Register() -> impl IntoView {
    let auth = use_auth();
    let navigate = use_navigate();
    
    let (full_name, set_full_name) = signal(String::new());
    let (email, set_email) = signal(String::new());
    let (phone, set_phone) = signal(String::new());
    let (password, set_password) = signal(String::new());
    let (confirm_password, set_confirm_password) = signal(String::new());
    let (is_runner, set_is_runner) = signal(false);
    let (loading, set_loading) = signal(false);
    let (error, set_error) = signal(None::<String>);
    
    let handle_submit = move |ev: ev::SubmitEvent| {
        ev.prevent_default();
        
        // Validate passwords match
        if password.get() != confirm_password.get() {
            set_error.set(Some("Passwords do not match".to_string()));
            return;
        }
        
        set_loading.set(true);
        set_error.set(None);

        let full_name_value = full_name.get();
        let email_value = email.get();
        let phone_value = phone.get();
        let password_value = password.get();
        let is_runner_value = is_runner.get();
        let navigate = navigate.clone();
        
        spawn_local(async move {
            match register_user(
                full_name_value,
                email_value,
                phone_value,
                password_value,
                is_runner_value,
            )
            .await
            {
                Ok(response) => {
                    auth.login(response.token, response.user.clone());

                    // Redirect based on user type
                    if response.user.is_runner {
                        navigate("/verification", Default::default());
                    } else {
                        navigate("/dashboard", Default::default());
                    }
                }
                Err(e) => {
                    set_error.set(Some(e));
                    set_loading.set(false);
                }
            }
        });
    };
    
    view! {
        <div class="min-h-screen flex items-center justify-center bg-gray-50 py-12 px-4 sm:px-6 lg:px-8">
            <div class="max-w-md w-full space-y-8">
                <div>
                    <h2 class="mt-6 text-center text-3xl font-extrabold text-gray-900">
                        "Create your account"
                    </h2>
                    <p class="mt-2 text-center text-sm text-gray-600">
                        "Already have an account? "
                        <A href="/login" attr:class="font-medium text-purple-600 hover:text-purple-500">
                            "Sign in"
                        </A>
                    </p>
                </div>
                
                <form class="mt-8 space-y-6" on:submit=handle_submit>
                    <Show when=move || error.get().is_some()>
                        <div class="bg-red-50 border border-red-400 text-red-700 px-4 py-3 rounded">
                            {move || error.get().unwrap_or_default()}
                        </div>
                    </Show>
                    
                    <div class="space-y-4">
                        <div>
                            <label for="full_name" class="block text-sm font-medium text-gray-700 mb-1">
                                "Full Name"
                            </label>
                            <input
                                id="full_name"
                                name="full_name"
                                type="text"
                                required
                                class="appearance-none relative block w-full px-3 py-2 border border-gray-300 placeholder-gray-500 text-gray-900 rounded-lg focus:outline-none focus:ring-purple-500 focus:border-purple-500 sm:text-sm"
                                placeholder="John Doe"
                                prop:value=move || full_name.get()
                                on:input=move |ev| set_full_name.set(event_target_value(&ev))
                            />
                        </div>
                        
                        <div>
                            <label for="email" class="block text-sm font-medium text-gray-700 mb-1">
                                "Email address"
                            </label>
                            <input
                                id="email"
                                name="email"
                                type="email"
                                required
                                class="appearance-none relative block w-full px-3 py-2 border border-gray-300 placeholder-gray-500 text-gray-900 rounded-lg focus:outline-none focus:ring-purple-500 focus:border-purple-500 sm:text-sm"
                                placeholder="you@example.com"
                                prop:value=move || email.get()
                                on:input=move |ev| set_email.set(event_target_value(&ev))
                            />
                        </div>
                        
                        <div>
                            <label for="phone" class="block text-sm font-medium text-gray-700 mb-1">
                                "Phone Number"
                            </label>
                            <input
                                id="phone"
                                name="phone"
                                type="tel"
                                required
                                class="appearance-none relative block w-full px-3 py-2 border border-gray-300 placeholder-gray-500 text-gray-900 rounded-lg focus:outline-none focus:ring-purple-500 focus:border-purple-500 sm:text-sm"
                                placeholder="0712345678"
                                prop:value=move || phone.get()
                                on:input=move |ev| set_phone.set(event_target_value(&ev))
                            />
                        </div>
                        
                        <div>
                            <label for="password" class="block text-sm font-medium text-gray-700 mb-1">
                                "Password"
                            </label>
                            <input
                                id="password"
                                name="password"
                                type="password"
                                required
                                class="appearance-none relative block w-full px-3 py-2 border border-gray-300 placeholder-gray-500 text-gray-900 rounded-lg focus:outline-none focus:ring-purple-500 focus:border-purple-500 sm:text-sm"
                                placeholder="••••••••"
                                prop:value=move || password.get()
                                on:input=move |ev| set_password.set(event_target_value(&ev))
                            />
                        </div>
                        
                        <div>
                            <label for="confirm_password" class="block text-sm font-medium text-gray-700 mb-1">
                                "Confirm Password"
                            </label>
                            <input
                                id="confirm_password"
                                name="confirm_password"
                                type="password"
                                required
                                class="appearance-none relative block w-full px-3 py-2 border border-gray-300 placeholder-gray-500 text-gray-900 rounded-lg focus:outline-none focus:ring-purple-500 focus:border-purple-500 sm:text-sm"
                                placeholder="••••••••"
                                prop:value=move || confirm_password.get()
                                on:input=move |ev| set_confirm_password.set(event_target_value(&ev))
                            />
                        </div>
                        
                        <div class="flex items-center">
                            <input
                                id="is_runner"
                                name="is_runner"
                                type="checkbox"
                                class="h-4 w-4 text-purple-600 focus:ring-purple-500 border-gray-300 rounded"
                                prop:checked=move || is_runner.get()
                                on:change=move |ev| set_is_runner.set(event_target_checked(&ev))
                            />
                            <label for="is_runner" class="ml-2 block text-sm text-gray-900">
                                "I want to become a runner"
                            </label>
                        </div>
                    </div>
                    
                    <div>
                        <button
                            type="submit"
                            disabled=move || loading.get()
                            class="group relative w-full flex justify-center py-3 px-4 border border-transparent text-sm font-medium rounded-lg text-white bg-gradient-to-r from-purple-600 to-blue-600 hover:opacity-90 focus:outline-none focus:ring-2 focus:ring-offset-2 focus:ring-purple-500 disabled:opacity-50"
                        >
                            <Show
                                when=move || loading.get()
                                fallback=|| view! { "Create Account" }
                            >
                                <Loading size=crate::components::common::loading::LoadingSize::Small/>
                            </Show>
                        </button>
                    </div>
                    
                    <div class="text-xs text-center text-gray-600">
                        "By creating an account, you agree to our "
                        <a href="#" class="text-purple-600 hover:text-purple-500">"Terms of Service"</a>
                        " and "
                        <a href="#" class="text-purple-600 hover:text-purple-500">"Privacy Policy"</a>
                    </div>
                </form>
            </div>
        </div>
    }
}