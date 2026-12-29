//! IQBK HTTP API 服务入口。
//!
//! 程序启动后会连接 PostgreSQL，并在环境变量指定的地址监听 HTTP 请求。
//! 数据库连接串只从 `DATABASE_URL` 环境变量读取，不能写进源码或提交到版本库。
//!
//! # main 函数做了什么
//!
//! 1. 读取 `.env`（如果存在）；
//! 2. 初始化日志；
//! 3. 读取并校验配置；
//! 4. 建立数据库连接池；
//! 5. 组装中间件与路由；
//! 6. 开始监听端口。
//!
//! 任一初始化步骤失败都会返回错误，进程不会带着不完整的状态继续运行。
//!
//! # 给 Rust 新手
//!
//! * `#[tokio::main]` 把普通函数改造成异步运行时入口；
//! * `Result<(), Box<dyn std::error::Error>>` 表示“成功什么都不返回，失败返回任意错误”；
//! * 中间件的顺序很重要：后 `layer` 的在外层，先处理请求、最后处理响应。

use std::{net::SocketAddr, time::Duration};

use axum::{
    Router,
    extract::DefaultBodyLimit,
    http::{HeaderMap, HeaderName, HeaderValue, Method, header},
};
use iqbk_api::{config, db, rate_limit, routes};
use tokio::net::TcpListener;
use tower_http::{
    cors::CorsLayer,
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    timeout::TimeoutLayer,
    trace::{DefaultOnResponse, TraceLayer},
};

/// 单个请求体的大小上限：64 KiB。
///
/// 评论、登录等 JSON 请求都很小；限制请求体能避免攻击者用超大报文
/// 占用内存和带宽。Axum 的默认上限是 2 MiB，这里进一步收紧。
const MAX_BODY_BYTES: usize = 64 * 1024;

/// 单个请求允许处理的最长时间。
///
/// 超时后返回 408，避免慢请求长期占用连接和数据库资源。
const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);

#[tokio::main]
/// 应用进程入口。
///
/// 函数按顺序加载 `.env`、初始化日志、读取配置、建立数据库连接，
/// 然后注册中间件和路由并开始监听。
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "iqbk_api=info,tower_http=info".into()),
        )
        .init();

    let settings = config::Settings::from_env()?;
    let database = db::connect(&settings.database_url).await?;
    tracing::info!("PostgreSQL connection established");

    // CORS 只放行配置里列出的来源；不允许使用 `*`，否则任意网站都能调用接口。
    let allowed_origins: Result<Vec<HeaderValue>, _> = settings
        .cors_origins
        .iter()
        .map(|origin| origin.parse())
        .collect();
    let cors = CorsLayer::new()
        .allow_origin(allowed_origins?)
        .allow_methods([Method::GET, Method::POST, Method::DELETE, Method::OPTIONS])
        .allow_headers([
            header::CONTENT_TYPE,
            header::ACCEPT,
            header::AUTHORIZATION,
            HeaderName::from_static("x-client-platform"),
        ])
        .expose_headers([HeaderName::from_static("x-request-id")]);

    let app = Router::new()
        .merge(routes::router())
        // 请求体上限：超过上限的请求在解析阶段就会被拒绝。
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        // 请求超时：防止慢连接长时间占用资源。
        .layer(TimeoutLayer::with_status_code(
            axum::http::StatusCode::REQUEST_TIMEOUT,
            REQUEST_TIMEOUT,
        ))
        // 限流：按客户端 IP 控制调用频率，超限返回 429。
        .layer(axum::middleware::from_fn(rate_limit::guard))
        // 访问日志：每个请求一条结构化日志，并带上请求编号便于排查。
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(|request: &axum::http::Request<_>| {
                    let platform = client_platform(request.headers());
                    let request_id = request
                        .headers()
                        .get("x-request-id")
                        .and_then(|value| value.to_str().ok())
                        .unwrap_or("missing");
                    tracing::info_span!(
                        "http_request",
                        method = %request.method(),
                        path = %request.uri().path(),
                        client_platform = platform,
                        request_id = %request_id,
                    )
                })
                .on_response(DefaultOnResponse::new().level(tracing::Level::INFO)),
        )
        .layer(PropagateRequestIdLayer::x_request_id())
        .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
        .layer(cors)
        .with_state(database);

    let listener = TcpListener::bind(settings.bind_addr).await?;
    tracing::info!("IQBK API listening on http://{}", listener.local_addr()?);
    // `ConnectInfo` 让处理函数和限流中间件能拿到真实连接地址（客户端 IP）。
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await?;
    Ok(())
}

/// 将请求头中的客户端平台标识转换为受控枚举文本。
///
/// 未识别的平台统一记为 `unknown`，避免请求内容直接进入日志标签。
fn client_platform(headers: &HeaderMap) -> &'static str {
    match headers
        .get("x-client-platform")
        .map(|value| value.as_bytes())
    {
        Some(b"web") => "web",
        Some(b"mobile") => "mobile",
        Some(b"desktop") => "desktop",
        _ => "unknown",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn client_platform_is_restricted_to_known_values() {
        let mut headers = HeaderMap::new();
        assert_eq!(client_platform(&headers), "unknown");

        headers.insert("x-client-platform", HeaderValue::from_static("mobile"));
        assert_eq!(client_platform(&headers), "mobile");

        headers.insert(
            "x-client-platform",
            HeaderValue::from_static("untrusted-value"),
        );
        assert_eq!(client_platform(&headers), "unknown");
    }
}
