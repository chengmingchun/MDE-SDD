use dioxus::prelude::*;

#[component]
pub fn ReviewCapturer() -> Element {
    rsx! {
        div { class: "flex-1 flex flex-col h-full w-full",
            div { class: "p-6 border-b border-gray-200 dark:border-white/10 shrink-0",
                h2 { class: "text-xl font-semibold text-gray-800 dark:text-[#88c0d0]", "评审捕获器" }
                p { class: "text-sm text-gray-500 dark:text-gray-400 mt-1", "CodeHub JS 注入与上下文提取器" }
            }
            div { class: "flex-1 p-6 relative flex flex-col gap-4",
                div { class: "w-full p-4 rounded-lg bg-yellow-50 dark:bg-yellow-900/20 border border-yellow-200 dark:border-yellow-600/50 text-sm",
                    span { class: "font-semibold text-yellow-800 dark:text-yellow-500", "正在注入Webview:" }
                    span { class: "text-yellow-700 dark:text-yellow-400 ml-2", "等待目标评审 URL 以构建不可见 iframe..." }
                }
                div { class: "flex-1 rounded-xl bg-gray-100 dark:bg-[#2e3440] border border-gray-200 dark:border-gray-700 shadow-inner flex items-center justify-center",
                    div { class: "text-gray-400 dark:text-gray-500 text-center font-medium",
                        div { class: "mb-2 text-2xl", "🌐" }
                        "嵌入式代码平台容器"
                    }
                }
            }
        }
    }
}
