//! 应用配置。
//!
//! 配置集中从环境变量读取，避免把开发机地址或数据库密码写进 Rust 源码。

use std::{env, net::SocketAddr};

/// 服务启动所需的配置。
pub struct Settings {
    pub database_url: String,
    pub bind_addr: SocketAddr,
    pub cors_origins: Vec<String>,
}

impl Settings {
    /// 读取并校验必需配置。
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
