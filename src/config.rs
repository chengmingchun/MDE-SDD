use serde::Deserialize;

/// 应用全局配置结构体
/// 使用 `Deserialize` 宏使其支持从配置文件（如 TOML）反序列化
/// `Clone` 允许配置在应用各处低成本被克隆传递
/// `PartialEq` 允许对配置对象的变更进行比较分析（对 Dioxus 的 state 追踪很有用）
#[derive(Debug, Deserialize, Clone, PartialEq)]
pub struct AppConfig {
    /// 后端 FastAPI 服务的运行地址，例如 "http://localhost:8000"
    pub fastapi_url: String,
    
    /// 当前启用的 AI 模型名称，例如 "claude-3.5-sonnet"
    pub ai_model: String,
}

impl AppConfig {
    /// 加载应用程序的配置
    /// 该方法将会尝试从当前目录读取 `config.toml` 文件
    /// 如果读取失败或文件不存在，则提供一组硬编码的默认后备配置
    pub fn load() -> Self {
        // 使用 config 库构建配置读取器
        let config_builder = config::Config::builder()
            // 尝试读取名为 "config.toml" 的配置文件
            // required(false) 表示即使文件不存在也不会在 build 阶段抛出严重错误
            .add_source(config::File::with_name("config.toml").required(false))
            .build()
            .expect("Failed to load configuration"); // 如果配置构建器初始化失败(例如权限问题)，则 panic
            
        // 尝试将读取到的配置项解析为 `AppConfig` 结构体
        // 如果文件不存在或解析失败(如字段缺失/类型不匹配)，
        // 则通过 `unwrap_or_else` 退回到提供的默认配置。
        config_builder.try_deserialize().unwrap_or_else(|_| AppConfig {
            fastapi_url: "http://localhost:8000".to_string(), // 默认 FastAPI 后端入口
            ai_model: "claude-3.5-sonnet".to_string(),        // 默认使用的 AI 大语言模型
        })
    }
}
