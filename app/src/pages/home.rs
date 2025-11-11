use leptos::prelude::*;
use leptos_router::components::A;

use crate::components::common::*;

#[component]
pub fn Home() -> impl IntoView {
    view! {
        <div>
            <HeroSection/>
            <FeaturesSection/>
            <HowItWorksSection/>
            <PricingSection/>
            <CtaSection/>
        </div>
    }
}

#[component]
fn HeroSection() -> impl IntoView {
    view! {
        <section class="pt-24 pb-20 bg-gradient-to-br from-purple-600 to-blue-600 text-white">
            <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
                <div class="grid md:grid-cols-2 gap-12 items-center">
                    <div>
                        <h1 class="text-5xl md:text-6xl font-bold leading-tight mb-6">
                            "Your Errands, "
                            <br/>
                            <span class="text-yellow-300">"Done Right"</span>
                        </h1>
                        <p class="text-xl text-purple-100 mb-8">
                            "Connect with verified runners in Nairobi to handle your tasks safely and efficiently. From grocery shopping to document pickup, we've got you covered."
                        </p>
                        <div class="flex flex-col sm:flex-row gap-4">
                            <A href="/tasks/create" attr:class="bg-white text-purple-600 px-8 py-4 rounded-lg font-semibold hover:bg-gray-100 transition flex items-center justify-center">
                                "Post a Task"
                                <svg class="w-5 h-5 ml-2" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M13 7l5 5m0 0l-5 5m5-5H6"></path>
                                </svg>
                            </A>
                            <A href="/register" attr:class="bg-white bg-opacity-10 backdrop-blur-sm border border-white border-opacity-20 text-white px-8 py-4 rounded-lg font-semibold hover:bg-white hover:bg-opacity-20 transition">
                                "Become a Runner"
                            </A>
                        </div>
                        <div class="mt-12 flex items-center gap-8">
                            <div>
                                <p class="text-3xl font-bold">"1,200+"</p>
                                <p class="text-purple-200">"Tasks Completed"</p>
                            </div>
                            <div>
                                <p class="text-3xl font-bold">"500+"</p>
                                <p class="text-purple-200">"Verified Runners"</p>
                            </div>
                            <div>
                                <p class="text-3xl font-bold">"4.9★"</p>
                                <p class="text-purple-200">"Average Rating"</p>
                            </div>
                        </div>
                    </div>
                    
                    <div class="hidden md:block">
                        <TaskPreviewCard/>
                    </div>
                </div>
            </div>
        </section>
    }
}

#[component]
fn TaskPreviewCard() -> impl IntoView {
    view! {
        <div class="relative">
            <div class="w-full h-96 bg-white bg-opacity-10 rounded-3xl backdrop-blur-sm border border-white border-opacity-20 p-8">
                <div class="space-y-4">
                    <div class="bg-white rounded-lg p-4 hover:shadow-lg transition-all">
                        <div class="flex items-start gap-3">
                            <div class="w-12 h-12 bg-green-500 rounded-full flex items-center justify-center text-white flex-shrink-0">
                                <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M5 13l4 4L19 7"></path>
                                </svg>
                            </div>
                            <div class="flex-1 min-w-0">
                                <p class="font-semibold text-gray-800">"Grocery Shopping"</p>
                                <p class="text-sm text-gray-600">"Completed by John K."</p>
                                <p class="text-xs text-gray-500 mt-1">"2 hours ago"</p>
                            </div>
                            <span class="text-sm font-semibold text-gray-700 flex-shrink-0">"KSh 250"</span>
                        </div>
                    </div>
                    
                    <div class="bg-white rounded-lg p-4 hover:shadow-lg transition-all">
                        <div class="flex items-start gap-3">
                            <div class="w-12 h-12 bg-blue-500 rounded-full flex items-center justify-center text-white flex-shrink-0">
                                <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z"></path>
                                </svg>
                            </div>
                            <div class="flex-1 min-w-0">
                                <p class="font-semibold text-gray-800">"Document Pickup"</p>
                                <p class="text-sm text-gray-600">"In progress - Mary A."</p>
                                <p class="text-xs text-gray-500 mt-1">"Started 30 mins ago"</p>
                            </div>
                            <span class="text-sm font-semibold text-gray-700 flex-shrink-0">"KSh 150"</span>
                        </div>
                    </div>
                    
                    <div class="bg-white rounded-lg p-4 hover:shadow-lg transition-all">
                        <div class="flex items-start gap-3">
                            <div class="w-12 h-12 bg-purple-500 rounded-full flex items-center justify-center text-white flex-shrink-0">
                                <svg class="w-6 h-6" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 8v4l3 3m6-3a9 9 0 11-18 0 9 9 0 0118 0z"></path>
                                </svg>
                            </div>
                            <div class="flex-1 min-w-0">
                                <p class="font-semibold text-gray-800">"Queue for Services"</p>
                                <p class="text-sm text-gray-600">"Squad Available"</p>
                                <p class="text-xs text-gray-500 mt-1">"3 runners ready"</p>
                            </div>
                            <span class="text-sm font-semibold text-gray-700 flex-shrink-0">"KSh 400"</span>
                        </div>
                    </div>
                </div>
            </div>
        </div>
    }
}

#[component]
fn FeaturesSection() -> impl IntoView {
    view! {
        <section id="features" class="py-20 bg-white">
            <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
                <div class="text-center mb-16">
                    <h2 class="text-4xl font-bold text-gray-900 mb-4">"Why Choose RunSafi?"</h2>
                    <p class="text-xl text-gray-600 max-w-2xl mx-auto">
                        "Built with safety, efficiency, and trust at the core"
                    </p>
                </div>
                
                <div class="grid md:grid-cols-3 gap-8">
                    <FeatureCard
                        icon=view! {
                            <svg class="w-8 h-8 text-white" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 12l2 2 4-4m5.618-4.016A11.955 11.955 0 0112 2.944a11.955 11.955 0 01-8.618 3.04A12.02 12.02 0 003 9c0 5.591 3.824 10.29 9 11.622 5.176-1.332 9-6.03 9-11.622 0-1.042-.133-2.052-.382-3.016z"></path>
                            </svg>
                        }
                        title="Verified Runners"
                        description="All runners are ID-verified with police clearance certificates. Your safety is our priority."
                        bg_class="from-purple-50 to-blue-50"
                        icon_bg="bg-purple-600"
                    />
                    
                    <FeatureCard
                        icon=view! {
                            <svg class="w-8 h-8 text-white" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 15v2m-6 4h12a2 2 0 002-2v-6a2 2 0 00-2-2H6a2 2 0 00-2 2v6a2 2 0 002 2zm10-10V7a4 4 0 00-8 0v4h8z"></path>
                            </svg>
                        }
                        title="Secure Payments"
                        description="Funds held in escrow via M-PESA until task completion. Pay only when satisfied."
                        bg_class="from-green-50 to-teal-50"
                        icon_bg="bg-green-600"
                    />
                    
                    <FeatureCard
                        icon=view! {
                            <svg class="w-8 h-8 text-white" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M17 20h5v-2a3 3 0 00-5.356-1.857M17 20H7m10 0v-2c0-.656-.126-1.283-.356-1.857M7 20H2v-2a3 3 0 015.356-1.857M7 20v-2c0-.656.126-1.283.356-1.857m0 0a5.002 5.002 0 019.288 0M15 7a3 3 0 11-6 0 3 3 0 016 0zm6 3a2 2 0 11-4 0 2 2 0 014 0zM7 10a2 2 0 11-4 0 2 2 0 014 0z"></path>
                            </svg>
                        }
                        title="Squad System"
                        description="Need bigger tasks done? Runners can form squads of 3-7 members for complex errands."
                        bg_class="from-orange-50 to-red-50"
                        icon_bg="bg-orange-600"
                    />
                    
                    <FeatureCard
                        icon=view! {
                            <svg class="w-8 h-8 text-white" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M13 10V3L4 14h7v7l9-11h-7z"></path>
                            </svg>
                        }
                        title="Fast Matching"
                        description="Get matched instantly with nearby runners or let them bid on your task."
                        bg_class="from-pink-50 to-purple-50"
                        icon_bg="bg-pink-600"
                    />
                    
                    <FeatureCard
                        icon=view! {
                            <svg class="w-8 h-8 text-white" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M8 12h.01M12 12h.01M16 12h.01M21 12c0 4.418-4.03 8-9 8a9.863 9.863 0 01-4.255-.949L3 20l1.395-3.72C3.512 15.042 3 13.574 3 12c0-4.418 4.03-8 9-8s9 3.582 9 8z"></path>
                            </svg>
                        }
                        title="Real-time Chat"
                        description="Communicate directly with your runner through in-app messaging."
                        bg_class="from-blue-50 to-indigo-50"
                        icon_bg="bg-blue-600"
                    />
                    
                    <FeatureCard
                        icon=view! {
                            <svg class="w-8 h-8 text-white" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M11.049 2.927c.3-.921 1.603-.921 1.902 0l1.519 4.674a1 1 0 00.95.69h4.915c.969 0 1.371 1.24.588 1.81l-3.976 2.888a1 1 0 00-.363 1.118l1.518 4.674c.3.922-.755 1.688-1.538 1.118l-3.976-2.888a1 1 0 00-1.176 0l-3.976 2.888c-.783.57-1.838-.197-1.538-1.118l1.518-4.674a1 1 0 00-.363-1.118l-3.976-2.888c-.784-.57-.38-1.81.588-1.81h4.914a1 1 0 00.951-.69l1.519-4.674z"></path>
                            </svg>
                        }
                        title="Rating System"
                        description="Rate runners and view their history. Quality service guaranteed."
                        bg_class="from-yellow-50 to-orange-50"
                        icon_bg="bg-yellow-600"
                    />
                </div>
            </div>
        </section>
    }
}

#[component]
fn FeatureCard(
    icon: View<impl IntoView + 'static>,
    title: &'static str,
    description: &'static str,
    bg_class: &'static str,
    icon_bg: &'static str,
) -> impl IntoView {
    let card_class = format!("bg-gradient-to-br {} rounded-xl p-8 hover:scale-105 transition-all", bg_class);
    let icon_class = format!("{} w-16 h-16 rounded-lg flex items-center justify-center mb-6", icon_bg);
    
    view! {
        <div class=card_class>
            <div class=icon_class>
                {icon}
            </div>
            <h3 class="text-2xl font-bold text-gray-900 mb-3">{title}</h3>
            <p class="text-gray-600">{description}</p>
        </div>
    }
}

#[component]
fn HowItWorksSection() -> impl IntoView {
    view! {
        <section id="how-it-works" class="py-20 bg-gray-50">
            <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
                <div class="text-center mb-16">
                    <h2 class="text-4xl font-bold text-gray-900 mb-4">"How It Works"</h2>
                    <p class="text-xl text-gray-600">"Get your errands done in three simple steps"</p>
                </div>
                
                <div class="grid md:grid-cols-3 gap-12">
                    <div class="text-center">
                        <div class="w-20 h-20 bg-purple-600 rounded-full flex items-center justify-center text-white text-2xl font-bold mx-auto mb-6">
                            "1"
                        </div>
                        <h3 class="text-2xl font-bold text-gray-900 mb-4">"Post Your Task"</h3>
                        <p class="text-gray-600">
                            "Describe what you need done, set your budget, and escrow payment via M-PESA."
                        </p>
                    </div>
                    
                    <div class="text-center">
                        <div class="w-20 h-20 bg-purple-600 rounded-full flex items-center justify-center text-white text-2xl font-bold mx-auto mb-6">
                            "2"
                        </div>
                        <h3 class="text-2xl font-bold text-gray-900 mb-4">"Get Matched"</h3>
                        <p class="text-gray-600">
                            "We match you with nearby verified runners, or let them bid on your task."
                        </p>
                    </div>
                    
                    <div class="text-center">
                        <div class="w-20 h-20 bg-purple-600 rounded-full flex items-center justify-center text-white text-2xl font-bold mx-auto mb-6">
                            "3"
                        </div>
                        <h3 class="text-2xl font-bold text-gray-900 mb-4">"Task Complete"</h3>
                        <p class="text-gray-600">
                            "Runner completes task, you approve, payment released. Rate your experience!"
                        </p>
                    </div>
                </div>
            </div>
        </section>
    }
}

#[component]
fn PricingSection() -> impl IntoView {
    view! {
        <section id="pricing" class="py-20 bg-white">
            <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8">
                <div class="text-center mb-16">
                    <h2 class="text-4xl font-bold text-gray-900 mb-4">"Simple, Transparent Pricing"</h2>
                    <p class="text-xl text-gray-600">"Only 9% platform fee. No hidden charges."</p>
                </div>
                
                <div class="max-w-md mx-auto bg-gradient-to-br from-purple-600 to-blue-600 rounded-2xl p-8 text-white">
                    <h3 class="text-3xl font-bold mb-6">"Pay As You Go"</h3>
                    <div class="space-y-4 mb-8">
                        <div class="flex items-center gap-3">
                            <svg class="w-6 h-6 flex-shrink-0" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M5 13l4 4L19 7"></path>
                            </svg>
                            <span>"9% platform fee on completed tasks"</span>
                        </div>
                        <div class="flex items-center gap-3">
                            <svg class="w-6 h-6 flex-shrink-0" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M5 13l4 4L19 7"></path>
                            </svg>
                            <span>"Secure M-PESA payments"</span>
                        </div>
                        <div class="flex items-center gap-3">
                            <svg class="w-6 h-6 flex-shrink-0" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M5 13l4 4L19 7"></path>
                            </svg>
                            <span>"12% cancellation fee (if you cancel)"</span>
                        </div>
                        <div class="flex items-center gap-3">
                            <svg class="w-6 h-6 flex-shrink-0" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M5 13l4 4L19 7"></path>
                            </svg>
                            <span>"No subscription needed"</span>
                        </div>
                    </div>
                    <A href="/register" attr:class="block w-full bg-white text-purple-600 py-4 rounded-lg font-semibold hover:bg-gray-100 transition text-center">
                        "Get Started Now"
                    </A>
                </div>
            </div>
        </section>
    }
}

#[component]
fn CtaSection() -> impl IntoView {
    view! {
        <section class="py-20 bg-gradient-to-br from-purple-600 to-blue-600 text-white">
            <div class="max-w-4xl mx-auto px-4 sm:px-6 lg:px-8 text-center">
                <h2 class="text-4xl md:text-5xl font-bold mb-6">"Ready to Get Started?"</h2>
                <p class="text-xl text-purple-100 mb-8">
                    "Join hundreds of Nairobi residents getting their errands done safely and efficiently."
                </p>
                <div class="flex flex-col sm:flex-row gap-4 justify-center">
                    <A href="/tasks/create" attr:class="bg-white text-purple-600 px-8 py-4 rounded-lg font-semibold hover:bg-gray-100 transition">
                        "Post Your First Task"
                    </A>
                    <A href="/register" attr:class="bg-white bg-opacity-10 backdrop-blur-sm border border-white border-opacity-20 text-white px-8 py-4 rounded-lg font-semibold hover:bg-white hover:bg-opacity-20 transition">
                        "Become a Runner"
                    </A>
                </div>
            </div>
        </section>
    }
}