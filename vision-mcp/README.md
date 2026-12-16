# vision-mcp

一个极小的 **MCP stdio server**，把「看图」能力接给任意 **OpenAI 兼容的多模态模型**（GPT-5.5 / GLM-4V …）。在 Claude Code 里作为 `vision` MCP 工具使用，主模型不需要是 Claude——视觉调用完全走这个独立进程。

## 配置

复制 `.env.example` 为仓库根目录的 `.env` 并填写：

```bash
VISION_BASE_URL=https://queqiao.online/v1   # 鹊桥或任意 OpenAI 兼容接口的基地址
VISION_API_KEY=sk-xxx
VISION_MODEL=gpt-5.5                          # 可换成 glm-4v-flash 等
# VISION_TIMEOUT=120                          # 可选，请求超时（秒）
```

server 启动时会用 `dotenv_override` 读取 `.env`（`.mcp.json` 里无需再传 env）。

## 接入 Claude Code

仓库根目录已有 `.mcp.json` 注册了该 server。改过源码后重建一次：

```bash
cargo build --release -p vision-mcp
```

重启 Claude Code（`/mcp` 可查看状态）。之后可用工具：

- `analyze_image(image_source, prompt?)`
  - `image_source`：本地图片路径或 http(s) URL
  - `prompt`：要模型从图里提取什么（可选，默认「详细描述图片内容」）

配套的触发说明在 `.claude/skills/vision/SKILL.md`，可选的子 Agent 在 `.claude/agents/vision-designer.md`。

## 独立测试

不经过 Claude Code，直接验证 MCP 协议：

```bash
{ printf '%s\n' \
  '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"t","version":"0.0.0"}}}' \
  '{"jsonrpc":"2.0","method":"notifications/initialized"}' \
  '{"jsonrpc":"2.0","id":2,"method":"tools/list"}'; sleep 1; } \
| VISION_BASE_URL=https://queqiao.online/v1 VISION_API_KEY=sk-dummy ./target/release/vision-mcp.exe
```

能看到 `initialize` 和 `tools/list` 两个响应即说明协议正常。

## 实现说明

- 基于 `rmcp`（v3.1.4）的 `#[tool_router]` + `#[tool_handler]` + `transport::stdio()`。
- 图片本地路径会被 base64 编码成 `data:image/...;base64,` 传给接口；http(s) URL 原样透传。
- 请求体是 OpenAI 兼容的 `chat/completions`：`content` 数组里 `image_url` + `text` 两块。
