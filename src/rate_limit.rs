//! 进程内限流（固定窗口）中间件。
//!
//! # 为什么需要限流
//!
//! 登录要计算 Argon2 密码哈希、评论要写数据库、搜索要扫描全文。
//! 如果同一个来源在一分钟内发几千次请求，服务器会把 CPU 和数据库连接
//! 都耗在这些请求上，正常用户反而得不到响应——这就是最简单的拒绝服务攻击。
//!
//! 本模块给这些“昂贵接口”加上次数上限，超限时返回 HTTP 429。
//!
//! # 算法说明（固定窗口）
//!
//! 为每个来源维护 `(窗口开始时间, 已用次数)`：
//! * 当前时间还在窗口内：次数 +1，超过上限就拒绝；
//! * 窗口已过期：重新开始计数。
//!
//! 它的优点是实现简单、开销极小；缺点是窗口边界附近的流量可能短暂翻倍。
//! 对本项目足够用，生产环境如果需要更严格可以换成 Redis + 滑动窗口。
//!
//! # 给 Rust 新手
//!
//! * [`std::sync::Mutex`] 用来在多线程之间安全地修改同一份数据；
//! * [`std::sync::LazyLock`] 让全局限流器在第一次使用时才创建；
//! * `async fn` 中间件接收 `Request`，调用 `next.run(request)` 继续后面的处理，
//!   也可以像本模块这样提前返回一个响应，直接“截断”请求。

use std::{
    collections::HashMap,
    net::{IpAddr, SocketAddr},
    sync::{LazyLock, Mutex},
    time::{Duration, Instant},
};

use axum::{
    extract::{ConnectInfo, Request},
    http::HeaderMap,
    middleware::Next,
    response::{IntoResponse, Response},
};

use crate::{config, error::ApiError};

/// 一个限流窗口内的计数。
struct Bucket {
    /// 本窗口开始的时间点。
    started: Instant,
    /// 本窗口内已经放行的请求数。
    count: u32,
}

/// 固定窗口限流器。
///
/// 这个类型本身不区分业务，只关心“某个 key 在一个时间窗口内最多几次”。
pub struct RateLimiter {
    /// 窗口长度。
    window: Duration,
    /// 一个窗口内允许的最大请求数。
    max_requests: u32,
    /// key → 当前窗口状态。`Mutex` 保证多线程同时访问也不会数据错乱。
    buckets: Mutex<HashMap<String, Bucket>>,
}

impl RateLimiter {
    /// 创建一个限流器。
    pub fn new(window: Duration, max_requests: u32) -> Self {
        Self {
            window,
            max_requests,
            buckets: Mutex::new(HashMap::new()),
        }
    }

    /// 尝试放行一次请求。
    ///
    /// 返回 `Ok(())` 表示允许；`Err(秒数)` 表示被限流，建议客户端等待的秒数。
    pub fn check(&self, key: &str) -> Result<(), u64> {
        let now = Instant::now();
        // `lock()` 在别的线程 panic 时会让锁“中毒”；用 `into_inner` 继续使用，
        // 避免一个无关的 panic 导致整个限流器不可用。
        let mut buckets = self
            .buckets
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());

        // 防止大量不同 IP 把内存撑大：数量过多时清理已过期的窗口。
        if buckets.len() > 8192 {
            buckets.retain(|_, bucket| now.duration_since(bucket.started) < self.window);
        }

        match buckets.get_mut(key) {
            Some(bucket) if now.duration_since(bucket.started) < self.window => {
                if bucket.count >= self.max_requests {
                    let remaining = self.window - now.duration_since(bucket.started);
                    return Err(remaining.as_secs().max(1));
                }
                bucket.count += 1;
                Ok(())
            }
            _ => {
                buckets.insert(
                    key.to_string(),
                    Bucket {
                        started: now,
                        count: 1,
                    },
                );
                Ok(())
            }
        }
    }
}

/// 全站兜底限流：每个 IP 每分钟最多 600 次请求。
static GLOBAL: LazyLock<RateLimiter> =
    LazyLock::new(|| RateLimiter::new(Duration::from_secs(60), 600));

/// 登录：每个 IP 每分钟最多 10 次，防止暴力猜密码。
static LOGIN: LazyLock<RateLimiter> =
    LazyLock::new(|| RateLimiter::new(Duration::from_secs(60), 10));

/// 注册：每个 IP 每 5 分钟最多 5 次，防止批量注册垃圾账号。
static REGISTER: LazyLock<RateLimiter> =
    LazyLock::new(|| RateLimiter::new(Duration::from_secs(300), 5));

/// 申请找回密码：每个 IP 每 5 分钟最多 3 次，防止短信/邮件轰炸。
static FORGOT_PASSWORD: LazyLock<RateLimiter> =
    LazyLock::new(|| RateLimiter::new(Duration::from_secs(300), 3));

/// 提交新密码：每个 IP 每 5 分钟最多 10 次，防止暴力猜 6 位验证码。
static RESET_PASSWORD: LazyLock<RateLimiter> =
    LazyLock::new(|| RateLimiter::new(Duration::from_secs(300), 10));

/// 发表评论：每个 IP 每分钟最多 20 次。
static COMMENT: LazyLock<RateLimiter> =
    LazyLock::new(|| RateLimiter::new(Duration::from_secs(60), 20));

/// 搜索：每个 IP 每分钟最多 30 次，避免全文扫描被滥用。
static SEARCH: LazyLock<RateLimiter> =
    LazyLock::new(|| RateLimiter::new(Duration::from_secs(60), 30));

/// 启动聚合数据：每个 IP 每分钟最多 30 次，这个接口会串联多次查询。
static BOOTSTRAP: LazyLock<RateLimiter> =
    LazyLock::new(|| RateLimiter::new(Duration::from_secs(60), 30));

/// 收藏写操作：每个 IP 每分钟最多 60 次。
static COLLECT: LazyLock<RateLimiter> =
    LazyLock::new(|| RateLimiter::new(Duration::from_secs(60), 60));

/// 申请邮箱绑定验证码：每个 IP 每 5 分钟最多 5 次，防止邮件轰炸。
static EMAIL_CODE: LazyLock<RateLimiter> =
    LazyLock::new(|| RateLimiter::new(Duration::from_secs(300), 5));

/// 提交邮箱验证码：每个 IP 每 5 分钟最多 10 次，防止暴力猜 6 位验证码。
static EMAIL_VERIFY: LazyLock<RateLimiter> =
    LazyLock::new(|| RateLimiter::new(Duration::from_secs(300), 10));

/// 修改密码：每个 IP 每 5 分钟最多 10 次，防止用旧密码爆破新密码。
static CHANGE_PASSWORD: LazyLock<RateLimiter> =
    LazyLock::new(|| RateLimiter::new(Duration::from_secs(300), 10));

/// 单个登录用户发表评论：每 30 秒最多 5 条，防止刷屏。
pub static COMMENT_BY_USER: LazyLock<RateLimiter> =
    LazyLock::new(|| RateLimiter::new(Duration::from_secs(30), 5));

/// Axum 中间件入口：在路由处理函数之前执行限流判断。
///
/// 读取真实客户端 IP 的规则：
/// * 默认使用 TCP 连接的对端地址，客户端无法伪造；
/// * 只有配置了 `API_TRUST_PROXY=true` 时才读取代理头。
pub async fn guard(
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    request: Request,
    next: Next,
) -> Response {
    let client = client_ip(request.headers(), peer);

    // 第一层：所有接口共享的总次数上限。
    if let Err(seconds) = GLOBAL.check(&client) {
        return ApiError::TooManyRequests("请求过于频繁，请稍后再试", seconds).into_response();
    }

    // 第二层：针对昂贵接口的更严格限制。
    let method = request.method().as_str();
    let limiter = match (method, request.uri().path()) {
        ("POST", "/api/auth/login") => Some(&LOGIN),
        ("POST", "/api/auth/register") => Some(&REGISTER),
        ("POST", "/api/auth/forgot-password") => Some(&FORGOT_PASSWORD),
        ("POST", "/api/auth/reset-password") => Some(&RESET_PASSWORD),
        ("POST", "/api/comments") => Some(&COMMENT),
        ("GET", "/api/search") => Some(&SEARCH),
        ("GET", "/api/bootstrap") => Some(&BOOTSTRAP),
        ("POST" | "DELETE", "/api/collect") => Some(&COLLECT),
        ("POST", "/api/auth/me/email/code") => Some(&EMAIL_CODE),
        ("POST", "/api/auth/me/email/verify") => Some(&EMAIL_VERIFY),
        ("POST", "/api/auth/me/password") => Some(&CHANGE_PASSWORD),
        _ => None,
    };

    if let Some(limiter) = limiter {
        if let Err(seconds) = limiter.check(&client) {
            return ApiError::TooManyRequests("请求过于频繁，请稍后再试", seconds).into_response();
        }
    }

    next.run(request).await
}

/// 计算用于限流的客户端标识。
///
/// 返回值作为限流器的 key，所以必须是稳定的字符串。
pub fn client_ip(headers: &HeaderMap, peer: SocketAddr) -> String {
    if config::trust_proxy() {
        if let Some(ip) = forwarded_ip(headers) {
            return ip.to_string();
        }
    }
    peer.ip().to_string()
}

/// 从反向代理请求头中取第一个合法 IP。
///
/// `X-Forwarded-For` 可能是 `客户端, 代理1, 代理2` 这样的列表，取最左边的一个。
fn forwarded_ip(headers: &HeaderMap) -> Option<IpAddr> {
    ["x-forwarded-for", "x-real-ip"].iter().find_map(|name| {
        headers
            .get(*name)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.split(',').next())
            .map(str::trim)
            .and_then(|value| value.parse::<IpAddr>().ok())
    })
}

/// 测试：确认固定窗口的计数与重置行为符合预期。
#[cfg(test)]
mod tests {
    use super::RateLimiter;
    use std::time::Duration;

    #[test]
    fn allows_requests_until_the_limit_then_rejects() {
        let limiter = RateLimiter::new(Duration::from_secs(60), 2);

        assert!(limiter.check("ip-a").is_ok());
        assert!(limiter.check("ip-a").is_ok());
        assert!(limiter.check("ip-a").is_err());
        // 不同的 key 互不影响。
        assert!(limiter.check("ip-b").is_ok());
    }
}
