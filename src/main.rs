#![allow(non_snake_case)]
mod config;
mod api;
mod modules;

use dioxus::prelude::*;
use crate::config::AppConfig;
use crate::modules::design_studio::DesignStudio;
use crate::modules::spec_orchestrator::SpecOrchestrator;
use crate::modules::review_capturer::ReviewCapturer;
use crate::modules::self_healing::SelfHealing;

#[derive(Clone, Copy, PartialEq, Eq)]
enum ActiveTab {
    DesignStudio,
    SpecOrchestrator,
    ReviewCapturer,
    SelfHealing,
}

fn main() {
    let custom_head = r#"
        <script>
        window.tailwind = { 
            darkMode: 'class',
            theme: { 
                extend: {
                    colors: {
                        nord: {
                            0: '#2e3440', 1: '#3b4252', 2: '#434c5e', 3: '#4c566a',
                            4: '#d8dee9', 5: '#e5e9f0', 6: '#eceff4', 7: '#8fbcbb',
                            8: '#88c0d0', 9: '#81a1c1', 10: '#5e81ac', 11: '#bf616a',
                            12: '#d08770', 13: '#ebcb8b', 14: '#a3be8c', 15: '#b48ead',
                        }
                    }
                }
            }
        };
        </script>
        <script src="https://cdn.tailwindcss.com"></script>
        <style>body { margin: 0; padding: 0; background-color: #ffffff; }</style>
    "#.to_string();

    LaunchBuilder::desktop()
        .with_cfg(dioxus::desktop::Config::new().with_custom_head(custom_head))
        .launch(App);
}

fn App() -> Element {
    let mut is_dark = use_signal(|| true);
    let mut active_tab = use_signal(|| ActiveTab::SpecOrchestrator);
    let _config = use_memo(|| AppConfig::load()); // Prepared for use_coroutine inside modules

    let theme_class = if is_dark() { "dark" } else { "" };
    
    // Toggle theme callback
    let handle_theme_toggle = move |_| {
        is_dark.set(!is_dark());
    };

    rsx! {
        div { class: "h-screen w-screen flex flex-col font-sans transition-colors duration-200 {theme_class}",
            div { class: "flex-1 flex overflow-hidden bg-white dark:bg-[#2e3440]",
                // Left Sidebar
                div { class: "w-64 flex flex-col border-r border-gray-200 dark:border-white/5 bg-gray-50 dark:bg-[#3b4252]",
                    div { class: "p-5 border-b border-gray-200 dark:border-white/5 flex items-center justify-between",
                        div { class: "flex items-center gap-3",
                            div { class: "w-8 h-8 rounded shrink-0 bg-[#88c0d0] text-[#2e3440] flex items-center justify-center font-bold font-mono text-xl", "M" }
                            h1 { class: "font-semibold tracking-tight text-gray-800 dark:text-[#eceff4] text-sm", "MDE-SDD" }
                        }
                    }
                    div { class: "flex-1 overflow-y-auto py-4 px-3 flex flex-col gap-2",
                        SidebarItem { 
                            title: "设计工坊", icon: "📐", active: active_tab() == ActiveTab::DesignStudio, 
                            onclick: move |_| active_tab.set(ActiveTab::DesignStudio) 
                        }
                        SidebarItem { 
                            title: "规格编排器", icon: "✨", active: active_tab() == ActiveTab::SpecOrchestrator, 
                            onclick: move |_| active_tab.set(ActiveTab::SpecOrchestrator) 
                        }
                        SidebarItem { 
                            title: "评审捕获器", icon: "🔍", active: active_tab() == ActiveTab::ReviewCapturer, 
                            onclick: move |_| active_tab.set(ActiveTab::ReviewCapturer) 
                        }
                        SidebarItem { 
                            title: "自愈循环", icon: "🔄", active: active_tab() == ActiveTab::SelfHealing, 
                            onclick: move |_| active_tab.set(ActiveTab::SelfHealing) 
                        }
                    }
                    div { class: "p-4 border-t border-gray-200 dark:border-white/5",
                        button {
                            class: "w-full py-2 px-3 rounded text-sm font-medium flex items-center gap-2 text-gray-600 dark:text-[#d8dee9] hover:bg-gray-200 dark:hover:bg-[#434c5e] transition-colors",
                            onclick: handle_theme_toggle,
                            if is_dark() { "☀️ 浅色模式" } else { "🌙 深色模式" }
                        }
                    }
                }
                
                // Main Working Area
                div { class: "flex-1 flex flex-col bg-white dark:bg-[#2e3440] overflow-hidden",
                    match active_tab() {
                        ActiveTab::DesignStudio => rsx! { DesignStudio {} },
                        ActiveTab::SpecOrchestrator => rsx! { SpecOrchestrator {} },
                        ActiveTab::ReviewCapturer => rsx! { ReviewCapturer {} },
                        ActiveTab::SelfHealing => rsx! { SelfHealing {} },
                    }
                }
            }
        }
    }
}

#[component]
fn SidebarItem(title: String, icon: String, active: bool, onclick: EventHandler<MouseEvent>) -> Element {
    let active_class = if active {
        "bg-gray-200 dark:bg-[#4c566a] text-gray-900 dark:text-[#88c0d0] font-medium shadow-sm"
    } else {
        "text-gray-600 dark:text-[#d8dee9] hover:bg-gray-100 dark:hover:bg-[#434c5e]"
    };
    
    rsx! {
        button {
            class: "w-full text-left px-3 py-2.5 rounded-lg flex items-center gap-3 text-sm transition-colors {active_class}",
            onclick: move |e| onclick.call(e),
            span { class: "text-lg opacity-80", "{icon}" }
            span { "{title}" }
        }
    }
}
