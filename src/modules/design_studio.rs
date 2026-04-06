use dioxus::prelude::*;

#[component]
pub fn DesignStudio() -> Element {
    rsx! {
        div { class: "flex-1 flex flex-col h-full w-full",
            div { class: "p-6 border-b border-gray-200 dark:border-white/10 shrink-0",
                h2 { class: "text-xl font-semibold text-gray-800 dark:text-[#88c0d0]", "设计工坊" }
                p { class: "text-sm text-gray-500 dark:text-gray-400 mt-1", "类 Milkdown 的所见即所得与 UML 生成器" }
            }
            div { class: "flex-1 p-6 flex items-center justify-center text-gray-400 font-medium",
                div { class: "text-center opacity-50",
                    div { class: "text-4xl mb-3", "✏️" }
                    "交互式需求画布在此加载..."
                }
            }
        }
    }
}
