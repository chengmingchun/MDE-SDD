use dioxus::prelude::*;

#[component]
pub fn SelfHealing() -> Element {
    rsx! {
        div { class: "flex-1 flex flex-col h-full w-full",
            div { class: "p-6 border-b border-gray-200 dark:border-white/10 shrink-0 flex items-center justify-between",
                div {
                    h2 { class: "text-xl font-semibold text-gray-800 dark:text-[#88c0d0]", "自愈循环" }
                    p { class: "text-sm text-gray-500 dark:text-gray-400 mt-1", "自动化本地测试与 Prompt 纠正" }
                }
                button {
                    class: "px-4 py-2 bg-[#88c0d0] hover:bg-[#81b5c4] text-[#2e3440] font-bold rounded shadow-md text-sm transition-transform active:scale-95",
                    "运行循环 (npm test)"
                }
            }
            div { class: "flex-1 p-6 flex flex-col",
                div { class: "flex-1 bg-black/5 dark:bg-black/40 rounded-lg p-4 font-mono text-sm overflow-y-auto text-gray-800 dark:text-[#eceff4] shadow-inner",
                    div { class: "text-green-600 dark:text-green-400 mb-2", "$ 系统就绪。等待触发启动后台进程..." }
                }
            }
        }
    }
}
