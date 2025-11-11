use leptos::prelude::*;
use leptos_router::components::A;

#[component]
pub fn Footer() -> impl IntoView {
    view! {
        <footer class="bg-gray-900 text-white py-12">
            <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
                <div class="grid md:grid-cols-4 gap-8">
                    <div>
                        <h3 class="text-2xl font-bold bg-gradient-to-r from-purple-400 to-blue-400 bg-clip-text text-transparent mb-4">
                            "RunSafi"
                        </h3>
                        <p class="text-gray-400">"Your trusted errands partner in Nairobi."</p>
                    </div>
                    
                    <div>
                        <h4 class="font-semibold mb-4">"Product"</h4>
                        <ul class="space-y-2 text-gray-400">
                            <li>
                                <A href="/#features" attr:class="hover:text-white transition">
                                    "Features"
                                </A>
                            </li>
                            <li>
                                <A href="/#pricing" attr:class="hover:text-white transition">
                                    "Pricing"
                                </A>
                            </li>
                            <li>
                                <A href="/#how-it-works" attr:class="hover:text-white transition">
                                    "How It Works"
                                </A>
                            </li>
                        </ul>
                    </div>
                    
                    <div>
                        <h4 class="font-semibold mb-4">"Company"</h4>
                        <ul class="space-y-2 text-gray-400">
                            <li>
                                <a href="#" class="hover:text-white transition">"About Us"</a>
                            </li>
                            <li>
                                <a href="#" class="hover:text-white transition">"Contact"</a>
                            </li>
                            <li>
                                <a href="#" class="hover:text-white transition">"Careers"</a>
                            </li>
                        </ul>
                    </div>
                    
                    <div>
                        <h4 class="font-semibold mb-4">"Legal"</h4>
                        <ul class="space-y-2 text-gray-400">
                            <li>
                                <a href="#" class="hover:text-white transition">"Privacy Policy"</a>
                            </li>
                            <li>
                                <a href="#" class="hover:text-white transition">"Terms of Service"</a>
                            </li>
                            <li>
                                <a href="#" class="hover:text-white transition">"Safety"</a>
                            </li>
                        </ul>
                    </div>
                </div>
                
                <div class="border-t border-gray-800 mt-8 pt-8 text-center text-gray-400">
                    <p>"© 2024 RunSafi. All rights reserved. Built with ❤️ in Nairobi."</p>
                </div>
            </div>
        </footer>
    }
}