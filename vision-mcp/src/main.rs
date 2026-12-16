//! Vision MCP server — 把「看图」能力接给任意 OpenAI 兼容的多模态模型。
//!
//! 由 `.mcp.json` 以 stdio 方式启动。配置走环境变量 / 仓库根目录 `.env`：
//!
//! ```text
//! VISION_BASE_URL   视觉接口基地址，如 https://queqiao.online/v1
//! VISION_API_KEY    你的 API key
//! VISION_MODEL      模型 ID，如 gpt-5.5（或 glm-4v-flash 等）
//! VISION_TIMEOUT    请求超时（秒，默认 120）
//! ```
//!
//! 独立测试（不经过 Claude Code）：
//! ```text
//! cargo run --release -p vision-mcp
//! ```
//! 然后用任意 MCP 客户端（或 Claude Code 的 vision 工具）调用 `analyze_image`。

use base64::Engine as _;
use rmcp::{
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::{ServerCapabilities, ServerInfo},
    tool, tool_handler, tool_router, ErrorData, ServerHandler, ServiceExt,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// `analyze_image` 工具的参数（自动生成输入 JSON Schema）。
#[derive(Serialize, Deserialize, JsonSchema)]
struct AnalyzeImageParams {
    /// 图片的本地文件路径，或可访问的 http(s) 图片 URL。
    image_source: String,
    /// 想让模型从图里提取什么，例如「描述这个设计稿的布局、配色和组件」。
    prompt: Option<String>,
}

#[derive(Clone, Debug)]
struct Config {
    base_url: String,
    api_key: String,
    model: String,
    timeout_secs: u64,
}

fn load_config() -> Config {
    Config {
        base_url: std::env::var("VISION_BASE_URL")
            .unwrap_or_default()
            .trim_end_matches('/')
            .to_string(),
        api_key: std::env::var("VISION_API_KEY").unwrap_or_default(),
        model: std::env::var("VISION_MODEL").unwrap_or_else(|_| "gpt-5.5".to_string()),
        timeout_secs: std::env::var("VISION_TIMEOUT")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(120),
    }
}

#[derive(Debug, Clone)]
struct VisionServer {
    tool_router: ToolRouter<Self>,
    config: std::sync::Arc<Config>,
    client: reqwest::Client,
}

impl VisionServer {
    fn new(config: Config) -> Self {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(config.timeout_secs))
            .build()
            .expect("构建 HTTP client 失败");
        Self {
            tool_router: Self::tool_router(),
            config: std::sync::Arc::new(config),
            client,
        }
    }

    /// 把图片来源解析为请求里的 `image_url.url`（本地路径 → base64 data URL）。
    fn image_to_url(&self, image_source: &str) -> Result<String, String> {
        if image_source.starts_with("http://") || image_source.starts_with("https://") {
            return Ok(image_source.to_string());
        }
        let path = std::path::Path::new(image_source);
        if !path.exists() {
            return Err(format!("找不到图片文件: {image_source}"));
        }
        let data = std::fs::read(path).map_err(|e| format!("读取图片失败 {image_source}: {e}"))?;
        let mime = match path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str()
        {
            "jpg" | "jpeg" => "image/jpeg",
            "png" => "image/png",
            "webp" => "image/webp",
            "bmp" => "image/bmp",
            "gif" => "image/gif",
            _ => "image/jpeg",
        };
        let encoded = base64::engine::general_purpose::STANDARD.encode(&data);
        Ok(format!("data:{mime};base64,{encoded}"))
    }

    /// 调用 OpenAI 兼容的 `/chat/completions` 视觉接口。
    async fn call_vision(&self, image_source: &str, prompt: &str) -> Result<String, String> {
        let image_url = self.image_to_url(image_source)?;

        let payload = serde_json::json!({
            "model": self.config.model,
            "messages": [{
                "role": "user",
                "content": [
                    { "type": "image_url", "image_url": { "url": image_url } },
                    { "type": "text", "text": prompt },
                ],
            }],
        });

        let endpoint = format!("{}/chat/completions", self.config.base_url);
        let resp = self
            .client
            .post(&endpoint)
            .bearer_auth(&self.config.api_key)
            .json(&payload)
            .send()
            .await
            .map_err(|e| format!("无法连接 {}: {e}", self.config.base_url))?;

        let status = resp.status();
        let body = resp
            .text()
            .await
            .map_err(|e| format!("读取响应失败: {e}"))?;
        if !status.is_success() {
            let snippet: String = body.chars().take(2000).collect();
            return Err(format!("视觉接口返回 HTTP {status}: {snippet}"));
        }

        let v: serde_json::Value =
            serde_json::from_str(&body).map_err(|e| format!("解析响应失败: {e}"))?;

        match &v["choices"][0]["message"]["content"] {
            serde_json::Value::String(s) => Ok(s.clone()),
            serde_json::Value::Array(items) => {
                let mut parts = Vec::new();
                for item in items {
                    if let Some(t) = item.get("text").and_then(|x| x.as_str()) {
                        parts.push(t.to_string());
                    }
                }
                if !parts.is_empty() {
                    Ok(parts.join("\n"))
                } else {
                    Err(format!("响应中没有文本内容: {body}"))
                }
            }
            other => Err(format!(
                "接口返回了意外结构 content={other:?}, 原始响应={body}"
            )),
        }
    }
}

#[tool_router(router = tool_router)]
impl VisionServer {
    /// 分析一张图片（设计稿 / 截图 / 照片 / 流程图 / 报错截图）。
    #[tool(
        description = "分析一张图片（设计稿/截图/照片/流程图等）：传入 image_source（本地路径或 http(s) URL）和 prompt（要提取的内容），返回视觉模型的文本回答。"
    )]
    async fn analyze_image(
        &self,
        params: Parameters<AnalyzeImageParams>,
    ) -> Result<String, ErrorData> {
        let prompt = params
            .0
            .prompt
            .unwrap_or_else(|| "请详细描述这张图片的内容。".to_string());
        self.call_vision(&params.0.image_source, &prompt)
            .await
            .map_err(|e| ErrorData::internal_error(e, None))
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for VisionServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo::new(ServerCapabilities::builder().enable_tools().build())
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // override：让 .env 里的值覆盖环境变量（防止 Claude Code 注入空字符串后无法回填）
    dotenvy::dotenv_override().ok();

    let config = load_config();
    if config.base_url.is_empty() || config.api_key.is_empty() {
        eprintln!(
            "[vision-mcp] 未配置 VISION_BASE_URL / VISION_API_KEY。\
             请复制 .env.example 为 .env 并填入，然后重启 Claude Code。"
        );
        std::process::exit(1);
    }

    let server = VisionServer::new(config)
        .serve(rmcp::transport::stdio())
        .await?;
    server.waiting().await?;
    Ok(())
}
