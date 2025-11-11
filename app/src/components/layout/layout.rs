use leptos::prelude::*;
use leptos_router::components::Outlet;

use super::{Header, Footer};

#[component]
pub fn Layout(children: Children) -> impl IntoView {
    view! {
        <div class="min-h-screen flex flex-col">
            <Header/>
            <main class="flex-grow">
                {children()}
            </main>
            <Footer/>
        </div>
    }
}