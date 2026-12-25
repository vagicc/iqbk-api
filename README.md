# IQBK API（Axum + SeaORM）

这是 IQBK Dioxus 前端的独立 API 服务。后端连接 PostgreSQL 并以 JSON 提供书籍、章节、文章、分类、评论读取和搜索接口。数据库连接串只从 `DATABASE_URL` 环境变量读取；不要把密码写入 Rust 源码、前端或提交到版本库。

新手文档：

- [后端项目树与二次开发教程](docs/01-后端项目树与二次开发.md)：从 Axum 路由、SeaORM 查询、DTO、错误处理到新增只读 API。
- [部署上线与运维指南](docs/02-部署上线与运维.md)：环境准备、迁移、systemd、Nginx/HTTPS、上线检查和回滚建议。
- [以 api.iqbk.up 上线 Nginx 实例](docs/03-以api.iqbk.up上线Nginx.md)：DNS、证书、Nginx 反代、systemd 部署与验证的完整实操步骤。

## 代码分层

后端按 `routes → controllers → services → entities` 分层：路由负责注册入口，控制器处理 HTTP 参数和响应，服务层实现查询/业务规则，SeaORM Entity 描述 PostgreSQL 表。`src/entities/` 和 `src/models/` 都按表拆分为独立文件：前者是数据库 Entity，后者是与 Dioxus 兼容的 JSON DTO；跨表聚合响应和请求参数另行放置，不直接把数据库实体作为 API 响应。

```text
src/
├── main.rs          # 加载配置、连接数据库、启动 HTTP 服务
├── lib.rs           # 模块入口
├── db.rs            # SeaORM 连接池初始化
├── routes/           # 路由注册
├── controllers/      # Axum HTTP handler
├── services/         # 业务查询与数据转换
├── entities/         # SeaORM 表模型
├── models/           # API DTO，每个表一个文件
│   ├── books.rs
│   ├── book_chapters.rs
│   ├── book_chapters_content.rs
│   ├── book_category.rs
│   ├── article.rs
│   ├── article_content.rs
│   ├── article_category.rs
│   └── comment.rs
├── config.rs         # 环境变量配置
└── error.rs          # 统一 API 错误
```

完整文件树、Entity 与 DTO 的区别，以及按分层新增接口的步骤，参见[二次开发教程](docs/01-后端项目树与二次开发.md)。

## 技术要求

- Rust 1.85 或更高版本（SeaORM 2.0.4 要求）。
- Axum **0.8.9**。
- SeaORM 和 sea-orm-migration **2.0.4**。
- PostgreSQL 数据库已建好项目提供的 `books`、`book_chapters`、`book_chapters_content`、`book_category`、`article`、`article_content`、`article_category` 表。

后端不创建或删除这些已有内容表。迁移只新增 `comment` 评论表。

## 新手快速启动

在终端进入 `iqbk-frontend` 目录。首次配置时复制环境变量示例：

```bash
cp env.example .env
```

用文本编辑器修改 `.env` 的 `DATABASE_URL` 为你本地测试数据库连接信息。当前工作区提供的 `.env` 是带占位符的启动模板，不包含可用的数据库账号；运行前必须替换为你获准使用的连接串。不要把此文件提交到 Git。

首次启动前执行评论表迁移：

```bash
# 查看迁移状态
cargo run -p iqbk-frontend-migration -- status
# 执行待处理迁移
cargo run -p iqbk-frontend-migration -- up
# 只在确认需要回滚时执行
cargo run -p iqbk-frontend-migration -- down -n 1
```

迁移会创建 `comment` 表和索引，不会更改书籍、文章等既有数据表。如果在共享或生产数据库运行，请先备份并确认连接目标。

启动 API：

```bash
cargo run
```

服务默认监听 `127.0.0.1:3000`。检查健康状态：

```bash
curl http://127.0.0.1:3000/api/health
```

预期响应为 `{"status":"ok"}`。数据库无法连接时服务会在启动阶段报错退出，不会以空数据或演示数据伪装成成功。

## 配置项

| 环境变量 | 必需 | 默认值 | 用途 | 
|---|---:|---|---|
| `DATABASE_URL` | 是 | 无 | PostgreSQL SeaORM 连接串 |
| `API_BIND_ADDR` | 否 | `127.0.0.1:3000` | HTTP 监听地址 |
| `API_CORS_ORIGINS` | 否 | `http://localhost:8080,http://127.0.0.1:8080` | 逗号分隔的允许前端来源 |
| `RUST_LOG` | 否 | `iqbk_frontend=info,tower_http=info` | 过滤日志级别 |

Android Emulator 联调推荐在开发机执行 `adb reverse tcp:3000 tcp:3000`，然后让客户端请求 `http://127.0.0.1:3000`。这样后端可继续使用默认的 `127.0.0.1:3000` 监听，不必开放局域网端口；模拟器重启或 ADB 断连后要重新执行转发。当前原生 Android 开发包的明文 HTTP 策略允许回环访问，改用 `10.0.2.2` 等非回环 HTTP 地址可能还需要额外修改 Android network security config。

如果要从局域网真机直接访问开发服务，把 `API_BIND_ADDR` 设成 `0.0.0.0:3000`，并配置防火墙及 Android 明文流量策略；生产环境应使用 HTTPS。CORS 仅适用于浏览器 Web 请求，**不要将 CORS 配置成任意来源**。

### 请求来源标记与排查日志
 
前端给每个 API 请求添加 `X-Client-Platform`：浏览器为 `web`、Android/iOS 原生程序为 `mobile`、桌面程序为 `desktop`。此字段只是诊断信息，客户端可以伪造，不能用于认证、授权或业务安全判断。

后端为每个请求生成 `X-Request-Id`，写入响应头并记录结构化 tracing 日志。每条 HTTP 日志会包含 request ID、平台、HTTP 方法、URL 路径、状态码和耗时；不会记录数据库连接串，也不会把 URL 查询参数或请求/响应正文写进访问日志。浏览器可以在 Network 面板查看响应头中的 `x-request-id`；前端的 API 错误提示也会显示请求编号。把这个编号提供给开发者即可在服务日志定位同一次请求。未发送或无法识别的平台标记会记为 `unknown`。

原生桌面/移动端请求通常不带浏览器 `Origin`，不受浏览器 CORS 检查；`API_CORS_ORIGINS` 主要用于 Web。不要通过放宽 CORS 来修复原生端网络连接问题。

## API 契约

除健康检查外，成功响应均为 JSON；错误响应形状为 `{"error":"..."}`。

| 方法 | 路径 | 说明 |
|---|---|---|
| GET | `/api/health` | 数据库健康检查 |
| GET | `/api/bootstrap` | 前端启动所需的书籍、章节目录、文章摘要、评论和分类 |
| GET | `/api/books` | 书籍列表 |
| GET | `/api/books/{id}` | 书籍详情 |
| GET | `/api/books/{id}/chapters` | 某本书已发布章节目录（正文为空） |
| GET | `/api/chapters/{id}` | 已发布章节及正文 |
| GET | `/api/articles` | 免费文章列表（正文为空） |
| GET | `/api/articles/{id}` | 免费文章详情及正文 |
| GET | `/api/categories/books` | 可显示书籍分类 |
| GET | `/api/categories/articles` | 可显示文章分类 |
| GET | `/api/comments` | 全站评论，按时间倒序 |
| GET | `/api/comments?target_type=book&target_id=1` | 按书籍/文章过滤评论 |
| GET | `/api/search?q=Rust` | 搜索书籍和免费文章 |
| POST | `/api/auth/login` | 预留；当前返回 HTTP 501 |
| POST | `/api/auth/register` | 预留；当前返回 HTTP 501 |

搜索关键字使用 PostgreSQL `ILIKE`，以参数绑定传递，避免将用户输入拼进 SQL。文章列表和章节目录不加载长正文，详情页再按需请求。

## 与 Dioxus 前端联调

在 `iqbk-app` 项目启动前端：

```bash
IQBK_API_BASE_URL=http://127.0.0.1:3000 dx serve --platform web
```

前端默认地址已经是 `http://127.0.0.1:3000`。跨域请求来源必须包含在 `API_CORS_ORIGINS`。修改数据库内容后刷新页面重新读取 bootstrap。

登录、注册、发表评论、发表文章和个人中心需要身份认证及授权。本版本仅保留登录/注册路由占位，前端相关写入操作关闭；不要在认证 API 实现前开放匿名写入。

## 现有 schema 的兼容说明

- PostgreSQL `money` 不直接序列化为 JSON 数字；查询显式转换为 `price::numeric::float8`，与前端 `f64` 字段一致。
- `create_time` / `last_time` 是 timestamp，API 转换为 Unix 秒，匹配前端模型。
- `book_chapters.create` 与 `article.create` 已是 Unix 秒字段。
- 分类表的列名 `show` 在 SQL 中加双引号，避免和 SQL 关键字冲突；书籍分类是 boolean，文章分类是 smallint，后端按各自类型判断是否显示。
- 前端要求章节 DTO 含 `content`。bootstrap 和目录接口返回空字符串，详情接口才连接 `book_chapters_content`。
- 原始数据库 schema 没有评论表，评论迁移新增 `comment` 表。`target_type` 为 1 表示书籍、2 表示文章；接口 JSON 使用 Rust serde 外部标签格式，例如 `{"Book":1}`。
- 评论表使用通用目标 ID，无法用单列外键同时引用书和文章；未来写入接口需要在事务中验证目标存在、已发布且操作者有权限。

## 验证

```bash
cargo fmt --all -- --check
cargo check -p iqbk-frontend
cargo check --workspace
cargo test --workspace
```

不执行连接数据库的集成测试时，这些命令不会更改数据库。API 运行时验证需要单独配置本机 `DATABASE_URL`。
