# IQBK API（Axum + SeaORM + PostgreSQL）

IQBK 的独立 JSON API 服务。它连接 PostgreSQL，为 Dioxus 前端（`iqbk-app`）和后台（`iqbk-admin`）提供书籍、章节、文章、分类、评论、收藏、搜索和认证接口。

数据库连接串、JWT 密钥等敏感配置只从环境变量读取，不写进 Rust 源码，也不要提交到 Git。

## 文档导航

| 文档 | 适合谁 | 内容 |
|---|---|---|
| 本文 | 所有人 | 快速启动、接口契约、配置项、安全约束 |
| [01-项目结构与二次开发](docs/01-项目结构与二次开发.md) | Rust 新手 / 二次开发者 | 分层结构、一次请求的完整链路、按步骤新增接口 |
| [02-部署上线与运维](docs/02-部署上线与运维.md) | 运维 / 后端 | 生产配置、迁移、systemd、Nginx、HTTPS |
| [03-以 api.iqbk.up 上线 Nginx](docs/03-以api.iqbk.up上线Nginx.md) | 运维 | 从 DNS 到证书的完整实操 |
| [04-安全与性能加固](docs/04-安全与性能加固.md) | 后端 / 安全 | 已修复的风险点、限流策略、上线检查清单 |
| [05-限流配置与修改指南](docs/05-限流配置与修改指南.md) | 后端 / 运维 | 每个接口的额度、修改位置、验证方法与常见坑 |
| [06-密码找回流程](docs/06-密码找回流程.md) | 后端 / 前端 | 验证码流程、接口契约、开发模式与邮件接入 |

## 快速启动

要求：Rust 1.85+、可访问的 PostgreSQL。

```bash
cd iqbk-api
test -f .env || cp env.example .env

# 编辑 .env，至少配置 DATABASE_URL 和 JWT_SECRET（32 字节以上随机字符串）
cargo run -p migration -- up   # 执行评论表、收藏表等迁移
cargo run                      # 启动 API
```

默认监听 `127.0.0.1:3000`（可用 `API_BIND_ADDR` 修改；本仓库开发环境常用 `127.0.0.1:5158`）。

```bash
curl http://127.0.0.1:5158/api/health
# {"status":"ok"}
```

健康检查会真实访问数据库；数据库不可用时服务在启动阶段就会报错退出，不会返回伪造数据。

## 配置项

| 环境变量 | 必需 | 默认值 | 说明 |
|---|---:|---|---|
| `DATABASE_URL` | 是 | 无 | PostgreSQL 连接串 |
| `JWT_SECRET` | 生产必需 | 无 | JWT 签名密钥，至少 32 字节；缺失时认证接口返回 500 |
| `API_BIND_ADDR` | 否 | `127.0.0.1:3000` | HTTP 监听地址 |
| `API_CORS_ORIGINS` | 否 | `http://localhost:8080,http://127.0.0.1:8080` | 允许的浏览器来源，逗号分隔，禁止 `*` |
| `API_TRUST_PROXY` | 否 | `false` | 是否信任 `X-Forwarded-For` / `X-Real-IP`；仅在 Nginx 等可信反代后面设为 `true` |
| `PASSWORD_RESET_DEV_MODE` | 否 | Debug 构建为 `true`，Release 为 `false` | 开发模式直接在响应里返回找回密码验证码；**生产禁止开启** |
| `RUST_LOG` | 否 | `iqbk_api=info,tower_http=info` | 日志级别 |

`API_TRUST_PROXY=false` 时，评论记录的 IP 和按 IP 限流都使用 TCP 连接的对端地址，客户端无法伪造。若部署在反向代理后面却不开这个开关，所有请求会被当成代理 IP，限流会误伤；开启前必须确保代理会覆盖而不是透传客户端自带的转发头。

## 代码分层

```text
请求 → routes → controllers → services → entities → PostgreSQL
                     ↓
                  models（JSON DTO）
```

| 目录 | 职责 | 不应该做 |
|---|---|---|
| `routes/` | 注册 URL 与 HTTP 方法 | 写 SQL、业务判断 |
| `controllers/` | 提取参数、调用服务、返回 JSON | 直接查数据库 |
| `services/` | 业务规则、查询、Entity→DTO 转换 | 读取 HTTP 请求对象 |
| `entities/` | SeaORM 表映射 | 暴露给客户端 |
| `models/` | 接口 JSON 契约 | 当作数据库模型 |

```text
src/
├── main.rs          # 配置、日志、数据库、中间件、监听
├── lib.rs           # 模块入口
├── config.rs        # 环境变量配置
├── db.rs            # 连接池
├── error.rs         # 统一错误 → HTTP 状态码
├── rate_limit.rs    # 进程内限流中间件
├── routes/mod.rs    # 全部路由
├── controllers/     # 每张主要表一个控制器
├── services/        # 查询与业务
├── entities/        # SeaORM 实体
└── models/          # API DTO
migrations/          # 评论表、收藏表、用户表等迁移
```

## API 契约

成功响应为 JSON；错误响应固定为 `{"error":"..."}`。

| 方法 | 路径 | 认证 | 说明 |
|---|---|---:|---|
| GET | `/api/health` | 否 | 数据库健康检查 |
| GET | `/api/bootstrap` | 否 | 首屏聚合数据（书籍首页、章节目录、文章、最近 50 条评论、分类） |
| GET | `/api/books?page=1&page_size=18&category=科幻` | 否 | 书籍分页列表 |
| GET | `/api/books/{id}` | 否 | 书籍详情 |
| GET | `/api/books/{id}/chapters` | 否 | 某本书的已发布章节目录（不含正文） |
| GET | `/api/chapters/{id}` | 否 | 章节详情（含正文） |
| GET | `/api/articles` | 否 | 文章列表（不含正文，最多 200 条） |
| GET | `/api/articles/{id}` | 否 | 文章详情（含正文） |
| GET | `/api/categories/books` | 否 | 可展示的书籍分类 |
| GET | `/api/categories/articles` | 否 | 可展示的文章分类 |
| GET | `/api/comments?target_type=book&target_id=37&limit=100` | 否 | 已发布评论；两个 target 参数必须同时出现 |
| GET | `/api/comments` | 否 | 全站最近评论（默认 50 条） |
| POST | `/api/comments` | Bearer | 发表评论/回复，JSON：`target_type`、`target_id`、`content`、`rating?`、`parent_id?` |
| DELETE | `/api/comments/{target_type}/{id}` | Bearer | 软删除自己的评论（管理员可删任意评论） |
| GET | `/api/collect/status?target_type=1&target_id=37` | Bearer | 收藏状态与总数 |
| POST | `/api/collect` | Bearer | 添加收藏，JSON：`{"target_type":1,"target_id":37}` |
| DELETE | `/api/collect` | Bearer | 取消收藏，JSON 同上 |
| GET | `/api/collect?target_type=1&before_id=100&limit=20` | Bearer | 收藏列表，keyset 分页 |
| GET | `/api/search?q=Rust` | 否 | 跨书籍/文章搜索，关键词最多 64 字 |
| POST | `/api/auth/register` | 否 | 注册并返回 Token |
| POST | `/api/auth/login` | 否 | 登录并返回 Token |
| POST | `/api/auth/forgot-password` | 否 | 申请找回密码验证码，JSON：`{"account":"用户名或邮箱"}` |
| POST | `/api/auth/reset-password` | 否 | 用验证码重置密码，JSON：`account`、`code`、`new_password` |
| GET | `/api/auth/me` | Bearer | 当前用户 |

认证方式：登录/注册响应中的 `token` 放在请求头：

```text
Authorization: Bearer <token>
```

Token 有效期 7 天。未登录访问受保护接口返回 **401**，参数错误返回 **400**，无权限返回 **403**，不存在返回 **404**，超过频率返回 **429**（带 `Retry-After` 响应头）。

## 安全与性能约束

这些是已经落地的保护措施，改动代码时不要绕过：

- **限流**：全站每 IP 600 次/分钟；登录 10 次/分钟；注册 5 次/5 分钟；搜索 30 次/分钟；启动聚合 30 次/分钟；发表评论 20 次/分钟（IP）+ 5 次/30 秒（用户）。
- **请求限制**：请求体最大 64 KiB，单请求最长 15 秒。
- **认证**：Argon2 哈希密码；JWT 密钥至少 32 字节；用户不存在时也执行一次假哈希，降低用户名枚举的时序差异。
- **找回密码**：6 位验证码 10 分钟过期、最多尝试 5 次，只存哈希；重置后旧 JWT 因密码指纹不匹配立即失效；申请接口不泄露账号是否存在。
- **输入校验**：用户名 2~32 字、昵称 1~50 字、密码 8~128 字节、评论 ≤1000 字、评分 1~5、搜索词 ≤64 字。
- **查询上限**：评论单次最多 200 条；文章最多 200 条；章节目录单本最多 2000 条；搜索结果每类最多 50 条；全站评论中心只取最近 50 条。
- **SQL 安全**：所有用户输入都通过参数绑定；动态表名只来自代码内常量。
- **错误信息**：数据库错误只写服务端日志，客户端只看到通用提示。

更完整的审计记录见 [04-安全与性能加固](docs/04-安全与性能加固.md)。

## 数据库与迁移

迁移只负责本项目拥有的表：

- `comments`（按 `target_type` 分区）及索引、触发器；
- `collect`（收藏）及唯一索引；
- `users`（用户）及认证字段；
- `books.comment_count` / `article.comment_count` 计数字段。

`books`、`article`、`book_chapters` 等内容表属于既有数据，不由本项目创建或重建。

```bash
cargo run -p migration -- status
cargo run -p migration -- up
cargo run -p migration -- down -n 1   # 只在确认需要回滚时执行
```

## 与前端联调

```bash
cd ../iqbk-app
IQBK_API_BASE_URL=http://127.0.0.1:5158 dx serve --platform web
```

浏览器来源必须出现在 `API_CORS_ORIGINS`。原生桌面/移动端通常不带 `Origin`，不走浏览器 CORS。

## 验证

```bash
cargo fmt --all -- --check
cargo check --workspace
cargo test --workspace
```

逻辑测试不连接数据库；接口联调需要单独准备测试库。

## 给 Rust 新手的学习路线

1. 从 `routes/mod.rs` 看有哪些接口；
2. 挑一个接口进入 `controllers/`，认识 Axum 提取器（`State`、`Path`、`Query`、`Json`）；
3. 跟到 `services/`，学习 `Result` + `?`、`Option`、SeaORM 查询链；
4. 看 `entities/` 理解 `derive` 宏和 `Option<T>` 与数据库 `NULL` 的对应；
5. 读 `error.rs`、`rate_limit.rs`、`main.rs`，理解错误转换、共享状态、中间件顺序；
6. 按 [01-项目结构与二次开发](docs/01-项目结构与二次开发.md) 动手新增一个只读接口。
