# Oxdraw GUI - Mermaid 可视化编辑器

## Public Portfolio Summary

This repository is a public AI-tooling support project for visual Mermaid editing. It shows a lightweight Tauri + Rust + vanilla JavaScript desktop wrapper around oxdraw, with file-oriented Mermaid editing, SVG export goals, and cross-platform packaging notes.

For interviews, use it as a compact example of turning a diagram/AI-workflow need into a desktop utility: product scope definition, MVP prioritization, Tauri integration, and a practical roadmap from prototype to distributable tool.

## Evidence Entry Points

- [`index.html`](index.html) and [`src/main.js`](src/main.js): frontend shell and editor interaction logic.
- [`src-tauri`](src-tauri): Tauri/Rust desktop integration layer.
- [`FEATURES.md`](FEATURES.md): feature planning and product-scope notes.

## Public Boundary

This repository should remain a generic public tool demo. Do not publish private diagrams, customer architecture files, internal Mermaid sources, API keys, model prompts, private workspace paths, or unreleased product roadmaps here. Keep examples generic and keep real project diagrams in private notes or sanitized exports.

基于 Tauri + oxdraw 的 Mermaid 可视化编辑器，支持拖拽编辑、实时预览、跨平台部署。

## 🚀 快速开始

### 开发模式

```bash
cd /path/to/P-007-Oxdraw-GUI
npm run tauri dev
```

### 构建应用

```bash
# macOS
npm run tauri build

# Windows（需要在 Windows 上运行）
npm run tauri build -- --target x86_64-pc-windows-msvc
```

## ✨ 核心功能

### 🔴 P0 - 必须（快速验证 MVP）

- ✅ 打开 Mermaid 文件（.mmd）
- ✅ 内嵌 oxdraw 可视化编辑器（拖拽节点、手动连线）
- ✅ 实时保存到源文件
- ✅ 导出 SVG 图片
- ✅ 深色/浅色主题切换

### 🟡 P1 - 重要（快速迭代）

- ⏳ 另存为
- ⏳ 最近文件列表（最近 10 个）
- ⏳ 撤销/重做（oxdraw 原生支持）
- ⏳ 快捷键支持（Cmd/Ctrl+O, Cmd/Ctrl+S, Cmd/Ctrl+Z）
- ⏳ 缩放控制（滚轮缩放）

### 🟢 P2 - 增强（后续优化）

- ⏳ 全屏模式
- ⏳ 多语言支持
- ⏳ 帮助文档
- ⏳ 自动更新
- ⏳ AI 辅助生成（集成 LLM API）

## 📁 项目结构

```
P-007-Oxdraw-GUI/
├── src/              # Tauri 前端代码
│   └── main.js       # 主逻辑
├── src-tauri/        # Tauri 后端代码
│   ├── src/
│   │   └── lib.rs    # Rust 命令
│   ├── Cargo.toml    # Rust 依赖
│   └── tauri.conf.json # Tauri 配置
├── index.html        # 主界面
├── package.json      # Node.js 依赖
├── README.md         # 项目文档
└── FEATURES.md       # 功能设计文档
```

## 🔧 技术栈

- **前端**: Vanilla JS + HTML5
- **后端**: Rust + Tauri 2.0
- **编辑器**: oxdraw（Rust 编写的 Mermaid 可视化编辑器）
- **打包**: Tauri Bundle（跨平台）

## 📊 功能优先级（快速开发原则）

### MVP（最小可行产品）- 1-2 天

1. ✅ oxdraw 集成（已完成）
2. ⏳ 文件打开/保存
3. ⏳ 导出 SVG
4. ⏳ 主题切换

### V1.0 - 3-5 天

1. ⏳ 最近文件列表
2. ⏳ 快捷键支持
3. ⏳ 缩放控制
4. ⏳ 撤销/重做

### V2.0 - 7-10 天

1. ⏳ AI 辅助生成
2. ⏳ 自动更新
3. ⏳ 多语言支持
4. ⏳ 插件系统

## 🎯 快速验证清单

- [ ] 能打开 Mermaid 文件
- [ ] 能拖拽节点
- [ ] 能手动连线
- [ ] 能实时保存
- [ ] 能导出 SVG
- [ ] 能切换主题
- [ ] macOS 打包成功
- [ ] Windows 打包成功
- [ ] 推送到 GitHub

## 📝 待办事项

- [ ] 修复 UI 错位问题（index.html 位置）
- [ ] 实现文件打开对话框
- [ ] 实现文件保存功能
- [ ] 实现导出 SVG
- [ ] 实现主题切换
- [ ] 添加快捷键支持
- [ ] 添加最近文件列表
- [ ] macOS 打包测试
- [ ] Windows 打包测试
- [ ] 推送到 GitHub

## 🚧 已知问题

1. **UI 错位**: index.html 在根目录，但 Tauri 默认加载 src/ 下的文件
2. **oxdraw 端口冲突**: 需要检测端口占用
3. **进程管理**: oxdraw 进程可能无法正确终止

## 🤝 贡献

欢迎提交 Issue 和 Pull Request！

## 📄 许可证

MIT License

## 🔗 相关链接

- [Tauri 文档](https://tauri.app/)
- [oxdraw GitHub](https://github.com/rubicon/oxdraw)
- [Mermaid 官网](https://mermaid.js.org/)