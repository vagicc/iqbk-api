//! IQBK HTTP API 服务入口。
//!
//! 程序启动后会连接 PostgreSQL，并在环境变量指定的地址监听 HTTP 请求。
//! 数据库连接串只从 `DATABASE_URL` 环境变量读取，不能写进源码或提交到版本库。
//! main 凭借 Tokio 宏启动异步运行时，并依次完成日志、配置、数据库和 HTTP 初始化。

use axum::{
    Router,
    http::{HeaderMap, HeaderName, HeaderValue, Method, header},
};
use iqbk_api::{config, db, routes};
use tokio::net::TcpListener;
use tower_http::{
    cors::CorsLayer,
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    trace::{DefaultOnResponse, TraceLayer},
};

#[tokio::main]
/// 应用进程入口。
///
/// 函数按顺序加载 `.env`、初始化日志、读取配置、建立数据库连接，
/// 然后注册中间件和路由并开始监听。任一初始化步骤失败都会返回错误。
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "iqbk_frontend=info,tower_http=info".into()),
        )
        .init();

    let settings = config::Settings::from_env()?;
    let database = db::connect(&settings.database_url).await?;
    tracing::info!("PostgreSQL connection established");

    let allowed_origins: Result<Vec<HeaderValue>, _> = settings
        .cors_origins
        .iter()
        .map(|origin| origin.parse())
        .collect();
    let cors = CorsLayer::new()
        .allow_origin(allowed_origins?)
        .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
        .allow_headers([
            header::CONTENT_TYPE,
            header::ACCEPT,
            header::AUTHORIZATION,
            HeaderName::from_static("x-client-platform"),
        ])
        .expose_headers([HeaderName::from_static("x-request-id")]);

    let app = Router::new()
        .merge(routes::router())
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
    axum::serve(listener, app).await?;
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
