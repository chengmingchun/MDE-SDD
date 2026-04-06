# MDE-SDD

**Model-Driven Engineering - Software Design Document**

[![Rust](https://img.shields.io/badge/Rust-000000?style=flat&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Dioxus](https://img.shields.io/badge/Dioxus-1E90FF?style=flat&logo=rust&logoColor=white)](https://dioxuslabs.com/)
[![License](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)

MDE-SDD 是一个**软件设计驱动开发辅助工具**，旨在帮助开发团队通过可视化界面进行软件设计、规格编排、代码评审和自动化测试。

## 功能特性

### 设计工坊 (Design Studio)

- 🎨 类 Milkdown 的所见即所得编辑器
- 📐 UML 图生成器
- 📝 交互式需求画布

### 规格编排器 (Spec Orchestrator)

- ✨ 需求到 YAML 的智能转换器
- ✅ 本地实体规格验证
- 📊 API 规格文档生成

### 评审捕获器 (Review Capturer)

- 🔍 CodeHub JS 代码注入
- 🌐 Webview 嵌入式代码平台
- 📝 上下文提取与分析

### 自愈循环 (Self Healing)

- 🔄 自动化本地测试
- 🛠️ Prompt 智能纠正
- 📈 测试结果可视化

## 技术栈

| 技术 | 用途 |
|------|------|
| [Rust](https://www.rust-lang.org/) | 后端核心语言 |
| [Dioxus](https://dioxuslabs.com/) | 响应式 UI 框架 |
| [Tokio](https://tokio.rs/) | 异步运行时 |
| [Reqwest](https://docs.rs/reqwest/) | HTTP 客户端 |
| [Tailwind CSS](https://tailwindcss.com/) | 样式框架 |
| [Nord Theme](https://www.nordtheme.com/) | 配色方案 |

## 安装

### 前置要求

- [Rust](https://www.rust-lang.org/tools/install) (最新稳定版)
- [Node.js](https://nodejs.org/) (可选，用于前端资源构建)

### 克隆仓库

```bash
git clone git@github.com:chengmingchun/MDE-SDD.git
cd MDE-SDD
```

### 构建并运行

```bash
# 开发模式运行
cargo run

# 生产模式构建
cargo build --release
```

## 配置文件

在应用目录下创建 `config.toml` 文件：

```toml
# FastAPI 后端服务地址
fastapi_url = "http://localhost:8000"

# 使用的 AI 模型
ai_model = "claude-3.5-sonnet"
```

## 项目结构

```
MDE-SDD/
├── src/
│   ├── main.rs              # 应用入口
│   ├── api.rs               # API 客户端
│   ├── config.rs            # 配置管理
│   └── modules/
│       ├── mod.rs           # 模块导出
│       ├── design_studio.rs     # 设计工坊
│       ├── spec_orchestrator.rs # 规格编排器
│       ├── review_capturer.rs   # 评审捕获器
│       └── self_healing.rs      # 自愈循环
├── Cargo.toml             # Rust 依赖配置
├── config.toml            # 应用配置文件
└── README.md              # 项目文档
```

## 贡献指南

我们欢迎社区贡献！请遵循以下步骤：

1. **Fork** 本仓库
2. **Clone** 你的 Fork
3. 创建新分支：`git checkout -b feature/amazing-feature`
4. 提交更改：`git commit -m 'Add amazing feature'`
5. 推送到分支：`git push origin feature/amazing-feature`
6. 创建 **Pull Request**

## 开发计划

- [ ] 设计工坊编辑器集成
- [ ] 后端 FastAPI 服务完善
- [ ] AI 模型接入（Claude/OpenAI）
- [ ] 代码评审自动化
- [ ] 测试覆盖率报告
- [ ] 多语言支持（i18n）

## 许可证

本项目采用 [MIT License](LICENSE) 开源协议。

## 联系方式

- **作者**: chengmingchun
- **GitHub**: [@chengmingchun](https://github.com/chengmingchun)
- **项目地址**: https://github.com/chengmingchun/MDE-SDD

---

<p align="center">
  <i>Made with ❤️ using Rust & Dioxus</i>
</p>
