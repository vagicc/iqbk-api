//! 应用配置。
//!
//! 配置集中从环境变量读取，避免把开发机地址或数据库密码写进 Rust 源码。
//!
//! # 为什么用环境变量
//!
//! 同一份二进制程序会部署到开发机、测试机和正式服务器，只有“外部参数”不同。
//! 把这些参数放进环境变量，代码不用改，也不会把密码提交到 Git。
//!
//! # 给 Rust 新手
//!
//! [`std::sync::LazyLock`] 表示“第一次使用时才初始化，之后一直复用”。
//! 它适合缓存只读配置，避免每个请求都重复解析环境变量。

use std::{env, net::SocketAddr, sync::LazyLock};

/// 服务启动所需的配置。
///
/// 字段在 [`Settings::from_env`] 中完成读取和基础校验。
pub struct Settings {
    /// PostgreSQL 连接字符串。
    pub database_url: String,
    /// HTTP 服务监听的 IP 地址和端口。
    pub bind_addr: SocketAddr,
    /// 允许访问 API 的浏览器来源列表。
    pub cors_origins: Vec<String>,
}

impl Settings {
    /// 从进程环境变量读取并校验启动配置。
    ///
    /// `DATABASE_URL` 是必需项；监听地址和 CORS 列表未设置时使用默认值。
    /// 返回的 `Err` 使用 `Box<dyn std::error::Error>`，这样 `main` 里可以直接
    /// 用 `?` 把任意类型的错误向上抛出。
    pub fn from_env() -> Result<Self, Box<dyn std::error::Error>> {
        let database_url = env::var("DATABASE_URL")
            .map_err(|_| "missing required environment variable DATABASE_URL")?;
        if database_url.trim().is_empty() {
            return Err("DATABASE_URL must not be empty".into());
        }

        let bind_addr = env::var("API_BIND_ADDR")
            .unwrap_or_else(|_| "127.0.0.1:3000".to_string())
            .parse()?;
        let cors_origins = env::var("API_CORS_ORIGINS")
            .unwrap_or_else(|_| "http://localhost:8080,http://127.0.0.1:8080".to_string())
            .split(',')
            .map(str::trim)
            .filter(|origin| !origin.is_empty())
            .map(str::to_string)
            .collect();

        Ok(Self {
            database_url,
            bind_addr,
            cors_origins,
        })
    }
}

/// 是否信任反向代理写入的客户端 IP 请求头。
///
/// 默认是 `false`：直连客户端可以随意伪造 `X-Forwarded-For`，如果无条件相信它，
/// 攻击者只要每次换一个假 IP，就能绕过按 IP 的限流。
///
/// 只有确认服务前面是可信的 Nginx 等反向代理时，才把 `API_TRUST_PROXY`
/// 设置为 `true`，这时才会读取代理传来的真实 IP。
pub fn trust_proxy() -> bool {
    static TRUST_PROXY: LazyLock<bool> = LazyLock::new(|| {
        matches!(
            env::var("API_TRUST_PROXY").as_deref(),
            Ok("1") | Ok("true") | Ok("TRUE") | Ok("yes") | Ok("YES")
        )
    });
    *TRUST_PROXY
}

/// 密码找回是否处于“开发模式”。
///
/// 开发模式会把验证码放进接口响应，方便本地联调，**绝不能用于生产**。
///
/// 默认值：
/// * 通过 `PASSWORD_RESET_DEV_MODE` 显式设置时以它为准；
/// * 未设置时，Debug 构建（`cargo run` / `dx serve`）为 `true`，
///   Release 构建（`cargo build --release`）为 `false`。
pub fn password_reset_dev_mode() -> bool {
    static DEV_MODE: LazyLock<bool> = LazyLock::new(|| match env::var("PASSWORD_RESET_DEV_MODE") {
        Ok(value) => matches!(value.as_str(), "1" | "true" | "TRUE" | "yes" | "YES"),
        Err(_) => cfg!(debug_assertions),
    });
    *DEV_MODE
}
