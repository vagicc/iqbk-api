# 以 api.iqbk.up 域名上线 Nginx 实例

本文以域名 `api.iqbk.up` 为示例，给出把 IQBK API 部署到一台 Linux 服务器 + Nginx 的完整步骤。所有命令默认以 Ubuntu/Debian 为例，其它发行版命令略有不同。

## 0. 拓扑与约定

```text
客户端 (浏览器 / Dioxus Web / 桌面 / 移动端)
        │  HTTPS 443
        ▼
   api.iqbk.up ──► Nginx (443, TLS 终止)
                        │  HTTP 3000 (仅 127.0.0.1)
                        ▼
                 iqbk-api (Axum, systemd 托管)
                        │
                        ▼
                 PostgreSQL
```

约定：

- 服务器 IP：`<SERVER_IP>`（以下命令中替换为你的服务器公网 IP）。
- 部署目录：`/opt/iqbk-api`
- 运行用户：`iqbk`
- 环境文件：`/etc/iqbk-api/iqbk-api.env`
- Web 前端域名：`iqbk.up`（若也部署在同一台 Nginx 上）
- Axum 固定监听 `127.0.0.1:3000`，对外只暴露 80/443

## 1. DNS 解析

在域名服务商控制台把 `api.iqbk.up` 的 A 记录指向服务器公网 IP：

```text
类型  主机记录  值          TTL
A     api       <SERVER_IP>  300
```

验证解析（需等待生效，通常几分钟到几小时）：

```bash
dig +short api.iqbk.up
# 应输出 <SERVER_IP>
```

## 2. 安装基础环境

```bash
# Nginx、Certbot（Let's Encrypt）
sudo apt update
sudo apt install -y nginx certbot python3-certbot-nginx ufw

# Rust 工具链（若在本机编译；也可在 CI 构建机编译后上传二进制）
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

创建部署用户和目录：

```bash
sudo useradd --system --shell /usr/sbin/nologin --home /opt/iqbk-api iqbk
sudo install -d -o iqbk -g iqbk -m 0755 /opt/iqbk-api
sudo install -d -o root -g iqbk -m 0750 /etc/iqbk-api
sudo install -o root -g iqbk -m 0640 /dev/null /etc/iqbk-api/iqbk-api.env
```

## 3. 构建与部署二进制

### 方式 A：服务器本地编译

```bash
cd /opt/iqbk-api
# 上传源码后（或 git clone）
git clone <你的仓库地址> iqbk-api-src
cd iqbk-api-src
cargo build --release -p iqbk-api -p migration

sudo install -o iqbk -g iqbk -m 0755 \
  target/release/iqbk-api target/release/migrations /opt/iqbk-api/
```

### 方式 B：本地/CI 编译后上传

```bash
# 本地或构建机
cargo build --release -p iqbk-api -p migration

# 上传到服务器
scp target/release/iqbk-api target/release/migrations \
    <user>@<SERVER_IP>:/tmp/
ssh <user>@<SERVER_IP>
sudo install -o iqbk -g iqbk -m 0755 /tmp/iqbk-api /tmp/migrations /opt/iqbk-api/
```

## 4. 配置环境变量

编辑 `/etc/iqbk-api/iqbk-api.env`：

```bash
sudoedit /etc/iqbk-api/iqbk-api.env
```

内容：

```dotenv
DATABASE_URL=postgres://iqbk_app:URL_ENCODED_PASSWORD@127.0.0.1:5432/iqbk
JWT_SECRET=至少32字节的随机字符串_请用openssl_rand_hex_32生成
API_BIND_ADDR=127.0.0.1:3000
API_CORS_ORIGINS=https://iqbk.up
# 本机 Nginx 反代时设为 true，才能拿到真实客户端 IP
API_TRUST_PROXY=true
RUST_LOG=iqbk_api=info,tower_http=info
```

注意：

- `DATABASE_URL` 中密码含 `@ : /` 等保留字符必须 percent-encode。
- `API_CORS_ORIGINS` 填实际 Web 站点的 HTTPS Origin（例如 `https://iqbk.up`），多个用英文逗号分隔，不要用 `*`。
- 文件权限已设为 `root:iqbk 0640`，确认 `iqbk` 用户可读：`sudo -u iqbk cat /etc/iqbk-api/iqbk-api.env`。

## 5. 数据库迁移

先确认 PostgreSQL 已运行且目标库存在，然后执行迁移（仅新增 `comment` 表及索引）：

```bash
sudo systemd-run --wait --pipe --collect \
  --property=User=iqbk \
  --property=WorkingDirectory=/opt/iqbk-api \
  --property=EnvironmentFile=/etc/iqbk-api/iqbk-api.env \
  /opt/iqbk-api/migrations up
```

迁移前务必备份数据库。`migration down` 会删除评论表数据，不要当普通回滚手段。

## 6. systemd 托管 API

创建 `/etc/systemd/system/iqbk-api.service`：

```bash
sudo tee /etc/systemd/system/iqbk-api.service <<'EOF'
[Unit]
Description=IQBK Axum API
After=network-online.target
Wants=network-online.target

[Service]
Type=simple
User=iqbk
Group=iqbk
WorkingDirectory=/opt/iqbk-api
EnvironmentFile=/etc/iqbk-api/iqbk-api.env
ExecStart=/opt/iqbk-api/iqbk-api
Restart=on-failure
RestartSec=3
NoNewPrivileges=true
PrivateTmp=true
ProtectSystem=strict
ProtectHome=true

[Install]
WantedBy=multi-user.target
EOF
```

启动并验证：

```bash
sudo systemctl daemon-reload
sudo systemctl enable --now iqbk-api
sudo systemctl status iqbk-api
curl -i http://127.0.0.1:3000/api/health
# 期望: {"status":"ok"}
sudo journalctl -u iqbk-api -n 50 --no-pager
```

## 7. 防火墙

```bash
sudo ufw allow OpenSSH
sudo ufw allow 'Nginx Full'
sudo ufw enable
sudo ufw status
```

确认 3000 端口没有对外开放（UFW 默认拒绝入站，Axum 也只绑回环地址）。

## 8. Nginx 反向代理 + HTTPS 证书

### 8.1 先创建 HTTP 站点以便 Certbot 验证

`/etc/nginx/sites-available/api.iqbk.up`：

```nginx
server {
    listen 80;
    listen [::]:80;
    server_name api.iqbk.up;

    location / {
        proxy_pass http://127.0.0.1:3000;
        proxy_http_version 1.1;
        proxy_set_header Host $host;
        proxy_set_header X-Forwarded-Proto $scheme;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Real-IP $remote_addr;
        # 透传前端诊断头
        proxy_set_header X-Client-Platform $http_x_client_platform;
        proxy_pass_header X-Request-Id;
    }
}
```

启用站点：

```bash
sudo ln -s /etc/nginx/sites-available/api.iqbk.up /etc/nginx/sites-enabled/
sudo nginx -t && sudo systemctl reload nginx
curl -i http://api.iqbk.up/api/health   # HTTP 阶段先确认代理通
```

### 8.2 申请 Let's Encrypt 证书并自动配置 HTTPS

```bash
sudo certbot --nginx -d api.iqbk.up
```

Certbot 会自动改写配置为 HTTPS。之后手动检查/补全 `/etc/nginx/sites-available/api.iqbk.up`，最终应类似：

```nginx
server {
    listen 80;
    listen [::]:80;
    server_name api.iqbk.up;
    return 301 https://$host$request_uri;
}

server {
    listen 443 ssl http2;
    listen [::]:443 ssl http2;
    server_name api.iqbk.up;

    ssl_certificate     /etc/letsencrypt/live/api.iqbk.up/fullchain.pem;
    ssl_certificate_key /etc/letsencrypt/live/api.iqbk.up/privkey.pem;

    location / {
        proxy_pass http://127.0.0.1:3000;
        proxy_http_version 1.1;
        proxy_set_header Host $host;
        proxy_set_header X-Forwarded-Proto $scheme;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Client-Platform $http_x_client_platform;
        proxy_pass_header X-Request-Id;
        # 超时与缓冲（API 为 JSON，正文不大）
        proxy_read_timeout 60s;
        proxy_send_timeout 60s;
        client_max_body_size 10m;
    }
}
```

证书自动续期已由 certbot.timer 处理，检查：

```bash
sudo systemctl list-timers | grep certbot
sudo certbot renew --dry-run
```

## 9. 上线验证

```bash
# 1. 健康检查（经 Nginx + HTTPS）
curl -i https://api.iqbk.up/api/health
# 期望 200 {"status":"ok"}，响应头含 x-request-id

# 2. 平台头与 request id 透传
curl -i -H "X-Client-Platform: web" https://api.iqbk.up/api/books | head -20

# 3. HTTP 自动跳转 HTTPS
curl -I http://api.iqbk.up/api/health   # 期望 301 -> https

# 4. 本机直连确认 Axum 正常、外部只走 Nginx
curl -i http://127.0.0.1:3000/api/health
```

服务端日志确认请求被记录：

```bash
sudo journalctl -u iqbk-api -n 100 --no-pager | grep iqbk_api
```

## 10. 部署 Web 前端（可选）

若 `iqbk.up` 主站也由本机 Nginx 托管，另建 `/etc/nginx/sites-available/iqbk.up`，`root` 指向 Dioxus 构建产物目录，构建时务必注入 API 地址：

```bash
cd ../iqbk-app
IQBK_API_BASE_URL=https://api.iqbk.up dx bundle --release --platform web
```

静态站点配置要点：SPA 路由回退 `try_files $uri $uri/ /index.html;`，静态资源长缓存，`/api/` 不要在主站配置里重复代理（API 走 api.iqbk.up 子域名）。

## 11. 更新发布流程（后续版本）

```bash
# 1. 本地/CI 构建 release
cargo build --release -p iqbk-api -p migration

# 2. 上传新二进制
scp target/release/iqbk-api target/release/migrations <user>@<SERVER_IP>:/tmp/

# 3. 替换并重启
ssh <user>@<SERVER_IP>
sudo install -o iqbk -g iqbk -m 0755 /tmp/iqbk-api /tmp/migrations /opt/iqbk-api/
sudo systemctl restart iqbk-api
curl -i http://127.0.0.1:3000/api/health

# 4. 如有迁移变更，再执行 migration up（先备份）
```

回滚：保留上一版二进制（如 `/opt/iqbk-api/iqbk-api.prev`），异常时 `sudo install` 换回并 `systemctl restart`；数据库 schema 变更需另行审核，不能直接 `migration down`。

## 12. 常见问题

| 现象 | 排查 |
|---|---|
| `curl https://api.iqbk.up` 证书错误 | DNS 未生效或证书未签发，`sudo certbot certificates` 查看 |
| 502 Bad Gateway | `systemctl status iqbk-api`、`journalctl -u iqbk-api`，确认 3000 在监听 |
| 浏览器跨域报错 | `API_CORS_ORIGINS` 是否包含实际 Web Origin（协议+域名+端口） |
| 请求超时 | `proxy_read_timeout`、Axum 日志中 request 耗时、数据库连接 |
| 日志找不到请求 | 用响应头 `x-request-id` 在 `journalctl -u iqbk-api` 中检索 |
