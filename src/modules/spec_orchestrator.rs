use dioxus::prelude::*;

#[component]
pub fn SpecOrchestrator() -> Element {
    rsx! {
        div { class: "flex-1 flex flex-col h-full w-full",
            div { class: "p-6 border-b border-gray-200 dark:border-white/10 shrink-0",
                h2 { class: "text-xl font-semibold text-gray-800 dark:text-[#88c0d0]", "规格编排器" }
                p { class: "text-sm text-gray-500 dark:text-gray-400 mt-1", "需求到 YAML 的转换器及本地验证" }
            }
            div { class: "flex-1 p-6 flex gap-4 overflow-hidden",
                div { class: "flex-1 bg-white dark:bg-[#3b4252] border border-gray-200 dark:border-transparent rounded-lg shadow-inner p-4",
                    h3 { class: "text-xs font-bold uppercase tracking-wider text-gray-400 mb-3", "实体规格验证" }
                    textarea { class: "w-full h-[80%] bg-transparent outline-none font-mono text-sm text-gray-700 dark:text-[#eceff4] resize-none",
                        readonly: true,
                        value: "apiVersion: sdd/v1\nkind: Specification\nmetadata:\n  name: Empty\nspec: {{}}"
                    }
                }
            }
        }
    }
}
