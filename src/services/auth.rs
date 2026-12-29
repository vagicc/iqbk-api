//! 用户注册、登录、JWT 签发及当前用户查询。
//!
//! # 认证是怎么工作的
//!
//! 1. 注册时把密码用 Argon2 哈希后存入数据库（**永远不存明文密码**）；
//! 2. 登录时用 Argon2 校验密码，成功后签发一个 JWT；
//! 3. 客户端之后每次请求把 JWT 放进 `Authorization: Bearer <token>`；
//! 4. 服务端用同一个密钥验证签名和过期时间，取出用户 ID。
//!
//! # 安全要点
//!
//! * 密钥来自环境变量 `JWT_SECRET`，长度至少 32 字节，缺失时接口返回 500；
//! * 密码长度在哈希前检查，避免攻击者用超长密码消耗 CPU；
//! * 用户不存在时也执行一次哈希校验，减少“通过响应时间猜用户名”的信息泄露。
//!
//! # 给 Rust 新手
//!
//! * `#[derive(Serialize, Deserialize)]` 让结构体能自动转成 JSON / 从 JSON 解析；
//! * `Option<T>` 表示“可能有值，也可能没有”，这里用 `?` 或 `ok_or` 处理缺失；
//! * `static LazyLock<T>` 表示全局只初始化一次的值，适合缓存密钥。

use std::sync::LazyLock;

use argon2::{
    Argon2,
    password_hash::{
        PasswordHash, PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng,
        rand_core::RngCore,
    },
};
use chrono::{Duration, Utc};
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode, encode};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, DatabaseConnection, EntityTrait, IntoActiveModel,
    QueryFilter, QueryOrder, Set, TransactionTrait, sea_query::Expr,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{
    config,
    entities::{email_bind_code, password_reset_code, users},
    error::ApiError,
    models::{
        AuthResponse, AuthUser, ChangePasswordRequest, ForgotPasswordRequest,
        ForgotPasswordResponse, LoginRequest, MessageResponse, RegisterRequest, ResetPasswordRequest,
        SendEmailCodeRequest, UpdateNicknameRequest, VerifyEmailRequest,
    },
};

/// JWT 里保存的内容。
///
/// `sub` 是用户 ID，`exp` 是过期时间（Unix 秒）。字段名使用 JWT 标准短名。
#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    /// 用户 ID。
    sub: i32,
    /// 过期时间（Unix 时间戳，单位秒）。
    exp: usize,
    /// 密码指纹：密码被修改后，旧令牌的指纹对不上，从而自动失效。
    #[serde(default)]
    pwd: String,
}

/// 用户名允许的最大字符数，与数据库列宽保持一致。
const MAX_USERNAME_CHARS: usize = 32;
/// 昵称允许的最大字符数。
const MAX_NICKNAME_CHARS: usize = 50;
/// 密码允许的最小/最大字节数；上限用于防止超长密码拖慢哈希计算。
const MIN_PASSWORD_BYTES: usize = 8;
const MAX_PASSWORD_BYTES: usize = 128;
/// 邮箱允许的最大字符数。
const MAX_EMAIL_CHARS: usize = 254;
/// 令牌有效期：7 天。
const TOKEN_TTL_SECONDS: i64 = 7 * 24 * 60 * 60;
/// 找回密码验证码的有效期（分钟）。
const RESET_CODE_TTL_MINUTES: i64 = 10;
/// 找回密码验证码允许的最大尝试次数。
const RESET_CODE_MAX_ATTEMPTS: i16 = 5;
/// 邮箱绑定验证码的有效期（分钟）。
const EMAIL_CODE_TTL_MINUTES: i64 = 10;
/// 邮箱绑定验证码允许的最大尝试次数。
const EMAIL_CODE_MAX_ATTEMPTS: i16 = 5;

/// 读取并缓存 `JWT_SECRET`。
///
/// 只读取一次环境变量；之后所有请求复用同一份密钥。
/// 长度不足 32 字节视为配置错误，返回 500 而不是把问题暴露成 400。
fn jwt_secret() -> Result<&'static str, ApiError> {
    static SECRET: LazyLock<Option<String>> = LazyLock::new(|| {
        std::env::var("JWT_SECRET")
            .ok()
            .filter(|value| value.len() >= 32)
    });

    SECRET.as_deref().ok_or(ApiError::Internal(
        "JWT_SECRET must be configured with at least 32 characters",
    ))
}

/// 计算密码哈希的短指纹，写入 JWT。
///
/// 这里不是把密码哈希发给客户端，而是取它的 SHA-256 前 16 个十六进制字符，
/// 只用于“密码变没变”的比较。即使令牌泄露，也无法从中还原密码。
fn password_fingerprint(password_hash: &str) -> String {
    let digest = Sha256::digest(password_hash.as_bytes());
    format!("{digest:x}").chars().take(16).collect()
}

/// 为一个用户 ID 和当前密码哈希生成 JWT。
fn sign_token(user_id: i32, password_hash: &str) -> Result<String, ApiError> {
    let exp = (Utc::now().timestamp() + TOKEN_TTL_SECONDS) as usize;
    encode(
        &Header::default(),
        &Claims {
            sub: user_id,
            exp,
            pwd: password_fingerprint(password_hash),
        },
        &EncodingKey::from_secret(jwt_secret()?.as_bytes()),
    )
    .map_err(|error| {
        tracing::error!(error = %error, "failed to sign jwt");
        ApiError::Internal("failed to sign token")
    })
}

/// 校验 JWT 并取出用户 ID 与密码指纹。
///
/// `Validation::default()` 会检查签名算法、签名是否正确以及是否过期。
fn verify_token(token: &str) -> Result<(i32, String), ApiError> {
    decode::<Claims>(
        token,
        &DecodingKey::from_secret(jwt_secret()?.as_bytes()),
        &Validation::default(),
    )
    .map(|data| (data.claims.sub, data.claims.pwd))
    .map_err(|_| ApiError::Unauthorized("invalid or expired token"))
}

/// 把数据库用户行转换成对外返回的用户信息。
fn auth_user(row: users::Model) -> AuthUser {
    AuthUser {
        id: row.id,
        username: row.username,
        nickname: row.nickname,
        email: row.email,
        avatar: row.avatar,
        role: row.role,
        status: row.status,
        email_verified: row.email_verified,
    }
}

/// 一个用于“用户不存在”分支的假哈希。
///
/// 攻击者可以测量登录响应时间：如果用户名不存在时立刻返回、
/// 存在时才计算 Argon2，就能推断出哪些用户名已被注册。
/// 这里预先构造一个合法哈希，让两条分支都要付出同样的计算成本。
fn dummy_password_hash() -> Option<&'static str> {
    static HASH: LazyLock<Option<String>> = LazyLock::new(|| {
        let salt = SaltString::generate(&mut OsRng);
        Argon2::default()
            .hash_password(b"iqbk-dummy-password", &salt)
            .ok()
            .map(|hash| hash.to_string())
    });
    HASH.as_deref()
}

/// 只做一次“看起来像校验”的计算，用于抹平用户不存在时的响应时间差异。
fn waste_password_check(password: &str) {
    if let Some(hash) = dummy_password_hash() {
        if let Ok(parsed) = PasswordHash::new(hash) {
            let _ = Argon2::default().verify_password(password.as_bytes(), &parsed);
        }
    }
}

/// 校验并规范化邮箱：空字符串等于没填，其余必须形如 `a@b`。
fn normalize_email(value: Option<String>) -> Result<Option<String>, ApiError> {
    let Some(value) = value else {
        return Ok(None);
    };
    let value = value.trim();
    if value.is_empty() {
        return Ok(None);
    }
    if value.chars().count() > MAX_EMAIL_CHARS
        || value.chars().any(char::is_whitespace)
        || !value.contains('@')
        || value.starts_with('@')
        || value.ends_with('@')
    {
        return Err(ApiError::BadRequest("email format is invalid"));
    }
    Ok(Some(value.to_string()))
}

/// 校验并规范化昵称：去首尾空白，长度 1~50 字符，不允许控制字符。
fn normalize_nickname(value: &str) -> Result<String, ApiError> {
    let nickname = value.trim();
    let chars = nickname.chars().count();
    if !(1..=MAX_NICKNAME_CHARS).contains(&chars) {
        return Err(ApiError::BadRequest(
            "nickname must contain 1 to 50 characters",
        ));
    }
    if nickname.chars().any(char::is_control) {
        return Err(ApiError::BadRequest(
            "nickname must not contain control characters",
        ));
    }
    Ok(nickname.to_string())
}

/// 校验新密码长度。
///
/// 在计算 Argon2 之前检查长度：哈希很贵，不能把任意长度的输入交给它。
fn validate_new_password(password: &str) -> Result<(), ApiError> {
    if !(MIN_PASSWORD_BYTES..=MAX_PASSWORD_BYTES).contains(&password.len()) {
        return Err(ApiError::BadRequest(
            "password must contain 8 to 128 characters",
        ));
    }
    Ok(())
}

/// 判断数据库错误是否由唯一索引冲突引起。
///
/// 两个相同用户名同时注册时，先查后插仍可能撞上唯一索引。
/// 与其返回 500，不如把它翻译成“用户名已存在”。
fn is_duplicate_key(error: &sea_orm::DbErr) -> bool {
    let text = error.to_string();
    text.contains("duplicate key") || text.contains("23505")
}

/// 注册新本地用户。
///
/// 参数 `request` 由 Axum 从 JSON 请求体解析得到；这里做业务校验、
/// 生成密码哈希并写入 `users` 表，最后直接返回登录令牌。
pub async fn register(
    db: &DatabaseConnection,
    request: RegisterRequest,
) -> Result<AuthResponse, ApiError> {
    let username = request.username.trim();
    let username_chars = username.chars().count();
    if !(2..=MAX_USERNAME_CHARS).contains(&username_chars) {
        return Err(ApiError::BadRequest(
            "username must contain 2 to 32 characters",
        ));
    }
    if username.chars().any(char::is_whitespace) {
        return Err(ApiError::BadRequest("username must not contain whitespace"));
    }
    // 控制字符会破坏日志和界面显示，注册时直接拒绝。
    if username.chars().any(char::is_control) {
        return Err(ApiError::BadRequest(
            "username must not contain control characters",
        ));
    }

    let nickname = normalize_nickname(request.nickname.as_deref().unwrap_or(username))?;
    validate_new_password(&request.password)?;

    let email = normalize_email(request.email)?;

    // 提前查一次只是为了让绝大多数重复注册得到友好提示；
    // 真正的并发安全由数据库唯一索引保证（见下面的 `is_duplicate_key`）。
    if users::Entity::find()
        .filter(users::Column::Username.eq(username))
        .one(db)
        .await?
        .is_some()
    {
        return Err(ApiError::BadRequest("username already exists"));
    }

    let salt = SaltString::generate(&mut OsRng);
    let password_hash = Argon2::default()
        .hash_password(request.password.as_bytes(), &salt)
        .map_err(|error| {
            tracing::error!(error = %error, "failed to hash password");
            ApiError::Internal("failed to process password")
        })?
        .to_string();

    let active = users::ActiveModel {
        username: Set(username.to_string()),
        nickname: Set(nickname),
        email: Set(email),
        password_hash: Set(Some(password_hash)),
        ..Default::default()
    };
    let row = match active.insert(db).await {
        Ok(row) => row,
        Err(error) if is_duplicate_key(&error) => {
            return Err(ApiError::BadRequest("username already exists"));
        }
        Err(error) => return Err(error.into()),
    };
    let token = sign_token(row.id, row.password_hash.as_deref().unwrap_or_default())?;
    Ok(AuthResponse {
        token,
        user: auth_user(row),
    })
}

/// 校验用户名和密码并签发登录令牌。
pub async fn login(
    db: &DatabaseConnection,
    request: LoginRequest,
) -> Result<AuthResponse, ApiError> {
    let username = request.username.trim();

    // 明显非法的输入直接按“用户名或密码错误”处理，不泄露更多信息。
    if username.is_empty()
        || username.chars().count() > MAX_USERNAME_CHARS
        || request.password.is_empty()
        || request.password.len() > MAX_PASSWORD_BYTES
    {
        waste_password_check(&request.password);
        return Err(ApiError::Unauthorized("invalid username or password"));
    }

    let row = users::Entity::find()
        .filter(users::Column::Username.eq(username))
        .one(db)
        .await?;
    let Some(row) = row else {
        // 用户不存在也要做一次等价的计算，避免时序差异暴露用户名是否存在。
        waste_password_check(&request.password);
        return Err(ApiError::Unauthorized("invalid username or password"));
    };

    if row.status != 1 {
        return Err(ApiError::Unauthorized("account is not active"));
    }
    let password_hash = row
        .password_hash
        .clone()
        .ok_or(ApiError::Unauthorized("password login is not enabled"))?;
    let parsed = PasswordHash::new(&password_hash).map_err(|error| {
        tracing::error!(error = %error, "stored password hash is invalid");
        ApiError::Internal("failed to read password hash")
    })?;
    Argon2::default()
        .verify_password(request.password.as_bytes(), &parsed)
        .map_err(|_| ApiError::Unauthorized("invalid username or password"))?;

    let token = sign_token(row.id, row.password_hash.as_deref().unwrap_or_default())?;
    Ok(AuthResponse {
        token,
        user: auth_user(row),
    })
}

/// 从 `Authorization: Bearer <token>` 中解析当前用户。
///
/// 任何一步失败都返回 401，让客户端知道需要重新登录。
pub async fn me(
    db: &DatabaseConnection,
    authorization: Option<&str>,
) -> Result<AuthUser, ApiError> {
    let row = current_user(db, authorization).await?;
    Ok(auth_user(row))
}

/// 校验 Bearer 令牌并返回完整的用户行（含密码哈希等内部字段）。
///
/// 个人中心的写接口（改昵称 / 改密码 / 绑邮箱）都需要先确认“你是谁”，
/// 统一走这里，避免每个接口重复实现令牌校验。
async fn current_user(
    db: &DatabaseConnection,
    authorization: Option<&str>,
) -> Result<users::Model, ApiError> {
    let token = authorization
        .and_then(|value| value.strip_prefix("Bearer "))
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or(ApiError::Unauthorized("missing authorization token"))?;
    let (user_id, token_pwd) = verify_token(token)?;
    let row = users::Entity::find_by_id(user_id)
        .one(db)
        .await?
        .ok_or(ApiError::Unauthorized("user not found"))?;
    if row.status != 1 {
        return Err(ApiError::Unauthorized("account is not active"));
    }
    // 密码修改后，旧令牌里的指纹与当前密码哈希不一致，旧令牌立即失效。
    let current_pwd = password_fingerprint(row.password_hash.as_deref().unwrap_or_default());
    if token_pwd != current_pwd {
        return Err(ApiError::Unauthorized(
            "password has been changed, please login again",
        ));
    }
    Ok(row)
}

/// 按用户名或邮箱查找用户。
///
/// 用户名精确匹配；邮箱忽略大小写匹配，与数据库的 `LOWER(email)` 唯一索引一致。
async fn find_user_by_account(
    db: &DatabaseConnection,
    account: &str,
) -> Result<Option<users::Model>, ApiError> {
    let account = account.trim();
    if account.is_empty() || account.chars().count() > MAX_EMAIL_CHARS {
        return Ok(None);
    }
    Ok(users::Entity::find()
        .filter(
            Condition::any()
                .add(users::Column::Username.eq(account))
                .add(Expr::cust_with_values(
                    "LOWER(users.email) = LOWER($1)",
                    [account],
                )),
        )
        .one(db)
        .await?)
}

/// 计算验证码哈希。
///
/// 把用户 ID、验证码和服务端 JWT 密钥一起哈希：
/// 即使数据库泄露，攻击者也无法离线穷举出 6 位验证码。
fn hash_reset_code(user_id: i32, code: &str) -> String {
    let secret = jwt_secret().unwrap_or("");
    let mut hasher = Sha256::new();
    hasher.update(user_id.to_string().as_bytes());
    hasher.update(b":");
    hasher.update(code.as_bytes());
    hasher.update(b":");
    hasher.update(secret.as_bytes());
    format!("{:x}", hasher.finalize())
}

/// 申请找回密码：生成一次性验证码。
///
/// 无论账号是否存在、是否绑定邮箱，都返回同样的提示，避免账号枚举。
/// 开发模式会把验证码放进响应的 `dev_code`，生产环境只保存哈希，
/// 需要通过邮件/短信把验证码发给用户（见 `docs/06-密码找回流程.md`）。
pub async fn request_password_reset(
    db: &DatabaseConnection,
    request: &ForgotPasswordRequest,
) -> Result<ForgotPasswordResponse, ApiError> {
    let message = "如果账号存在且已绑定邮箱，验证码已生成".to_string();
    let generic = ForgotPasswordResponse {
        message,
        dev_code: None,
        dev_hint: None,
    };

    let Some(row) = find_user_by_account(db, &request.account).await? else {
        return Ok(generic);
    };
    if row.status != 1 {
        return Ok(generic);
    }
    let Some(email) = row
        .email
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    else {
        return Ok(generic);
    };

    // 6 位数字验证码：000000 ~ 999999。
    let code = format!("{:06}", OsRng.next_u32() % 1_000_000);
    let expires_at = Utc::now() + Duration::minutes(RESET_CODE_TTL_MINUTES);

    // 先把该用户之前未使用的验证码全部作废，保证同时只有最新一条有效。
    password_reset_code::Entity::update_many()
        .col_expr(password_reset_code::Column::Used, Expr::value(true))
        .filter(password_reset_code::Column::UserId.eq(row.id))
        .filter(password_reset_code::Column::Used.eq(false))
        .exec(db)
        .await?;

    password_reset_code::ActiveModel {
        user_id: Set(row.id),
        code_hash: Set(hash_reset_code(row.id, &code)),
        expires_at: Set(expires_at),
        attempts: Set(0),
        used: Set(false),
        ..Default::default()
    }
    .insert(db)
    .await?;

    if config::password_reset_dev_mode() {
        tracing::warn!(
            user_id = row.id,
            email = %email,
            code = %code,
            "password reset code generated (dev mode)"
        );
        Ok(ForgotPasswordResponse {
            message: generic.message,
            dev_code: Some(code),
            dev_hint: Some("开发模式：验证码直接显示，请勿在生产环境开启".to_string()),
        })
    } else {
        // 生产环境不要打印验证码，避免日志泄露。
        tracing::info!(user_id = row.id, "password reset code generated");
        Ok(generic)
    }
}

/// 使用验证码设置新密码。
///
/// 成功后同一用户的其它验证码全部作废；由于令牌里带有密码指纹，
/// 之前签发的 JWT 会自动失效，其他设备需要重新登录。
pub async fn reset_password(
    db: &DatabaseConnection,
    request: &ResetPasswordRequest,
) -> Result<MessageResponse, ApiError> {
    const INVALID: &str = "验证码无效或已过期，请重新申请";

    validate_new_password(&request.new_password)?;
    let code = request.code.trim();
    if code.len() != 6 || !code.chars().all(|character| character.is_ascii_digit()) {
        return Err(ApiError::BadRequest(INVALID));
    }

    let Some(row) = find_user_by_account(db, &request.account).await? else {
        return Err(ApiError::BadRequest(INVALID));
    };
    if row.status != 1 {
        return Err(ApiError::BadRequest(INVALID));
    }
    let user_id = row.id;

    let txn = db.begin().await?;
    let record = password_reset_code::Entity::find()
        .filter(password_reset_code::Column::UserId.eq(user_id))
        .filter(password_reset_code::Column::Used.eq(false))
        .filter(password_reset_code::Column::ExpiresAt.gt(Utc::now()))
        .order_by_desc(password_reset_code::Column::Id)
        .one(&txn)
        .await?
        .ok_or(ApiError::BadRequest(INVALID))?;

    // 尝试次数超限：直接作废，必须重新申请。
    if record.attempts >= RESET_CODE_MAX_ATTEMPTS {
        let mut active = record.into_active_model();
        active.used = Set(true);
        active.update(&txn).await?;
        txn.commit().await?;
        return Err(ApiError::BadRequest(INVALID));
    }

    // 验证码错误：累加尝试次数，但不消耗验证码。
    if record.code_hash != hash_reset_code(user_id, code) {
        let attempts = record.attempts + 1;
        let mut active = record.into_active_model();
        active.attempts = Set(attempts);
        active.update(&txn).await?;
        txn.commit().await?;
        return Err(ApiError::BadRequest(INVALID));
    }

    let salt = SaltString::generate(&mut OsRng);
    let password_hash = Argon2::default()
        .hash_password(request.new_password.as_bytes(), &salt)
        .map_err(|error| {
            tracing::error!(error = %error, "failed to hash password");
            ApiError::Internal("failed to process password")
        })?
        .to_string();

    let mut active = row.into_active_model();
    active.password_hash = Set(Some(password_hash));
    active.update(&txn).await?;

    // 所有验证码一次性作废，防止旧验证码被重复使用。
    password_reset_code::Entity::update_many()
        .col_expr(password_reset_code::Column::Used, Expr::value(true))
        .filter(password_reset_code::Column::UserId.eq(user_id))
        .exec(&txn)
        .await?;

    txn.commit().await?;
    Ok(MessageResponse {
        message: "密码已重置，请使用新密码登录".to_string(),
    })
}

/// 修改当前用户昵称。
///
/// 提交相同昵称时不写库，直接返回当前用户信息。
pub async fn update_nickname(
    db: &DatabaseConnection,
    authorization: Option<&str>,
    request: UpdateNicknameRequest,
) -> Result<AuthUser, ApiError> {
    let row = current_user(db, authorization).await?;
    let nickname = normalize_nickname(&request.nickname)?;

    // 昵称没有变化时直接返回，避免一次无意义的 UPDATE。
    if nickname == row.nickname.trim() {
        return Ok(auth_user(row));
    }

    let mut active = row.into_active_model();
    active.nickname = Set(nickname);
    let row = active.update(db).await?;
    Ok(auth_user(row))
}

/// 已登录用户修改密码。
///
/// 先用 Argon2 校验旧密码，确认是本人操作后才写入新哈希。
/// 因为 JWT 内含密码指纹，改密后旧令牌立即失效；
/// 这里直接签发新令牌返回，前端替换本地令牌即可保持登录。
pub async fn change_password(
    db: &DatabaseConnection,
    authorization: Option<&str>,
    request: ChangePasswordRequest,
) -> Result<AuthResponse, ApiError> {
    validate_new_password(&request.new_password)?;
    let row = current_user(db, authorization).await?;

    // 没有密码的账号（例如纯第三方登录）无法通过此接口改密。
    let old_hash = row
        .password_hash
        .clone()
        .ok_or(ApiError::BadRequest("password login is not enabled"))?;
    let parsed = PasswordHash::new(&old_hash).map_err(|error| {
        tracing::error!(error = %error, "stored password hash is invalid");
        ApiError::Internal("failed to read password hash")
    })?;
    Argon2::default()
        .verify_password(request.old_password.as_bytes(), &parsed)
        .map_err(|_| ApiError::BadRequest("old password is incorrect"))?;

    let salt = SaltString::generate(&mut OsRng);
    let new_hash = Argon2::default()
        .hash_password(request.new_password.as_bytes(), &salt)
        .map_err(|error| {
            tracing::error!(error = %error, "failed to hash password");
            ApiError::Internal("failed to process password")
        })?
        .to_string();

    let mut active = row.into_active_model();
    active.password_hash = Set(Some(new_hash));
    let row = active.update(db).await?;
    let token = sign_token(row.id, row.password_hash.as_deref().unwrap_or_default())?;
    Ok(AuthResponse {
        token,
        user: auth_user(row),
    })
}

/// 计算邮箱绑定验证码哈希。
///
/// 与找回密码的哈希规则类似，但额外混入目标邮箱：
/// 同一个验证码不能从一个邮箱挪用到另一个邮箱。
fn hash_email_code(user_id: i32, email: &str, code: &str) -> String {
    let secret = jwt_secret().unwrap_or("");
    let mut hasher = Sha256::new();
    hasher.update(user_id.to_string().as_bytes());
    hasher.update(b":");
    hasher.update(email.trim().to_lowercase().as_bytes());
    hasher.update(b":");
    hasher.update(code.as_bytes());
    hasher.update(b":");
    hasher.update(secret.as_bytes());
    format!("{:x}", hasher.finalize())
}

/// 申请邮箱绑定验证码：生成一次性验证码发往目标邮箱。
///
/// 与找回密码不同，这里用户已登录，所以可以明确告诉他“验证码已生成”；
/// 但验证码本身仍然只存哈希，开发模式下才把明文放进响应（`dev_code`）。
pub async fn send_email_code(
    db: &DatabaseConnection,
    authorization: Option<&str>,
    request: SendEmailCodeRequest,
) -> Result<ForgotPasswordResponse, ApiError> {
    let row = current_user(db, authorization).await?;
    let email = normalize_email(Some(request.email))?
        .ok_or(ApiError::BadRequest("email format is invalid"))?;

    // 邮箱不能与其他用户重复；绑定回自己的当前邮箱不算冲突。
    let taken = users::Entity::find()
        .filter(Expr::cust_with_values(
            "LOWER(users.email) = LOWER($1)",
            [email.clone()],
        ))
        .filter(users::Column::Id.ne(row.id))
        .one(db)
        .await?;
    if taken.is_some() {
        return Err(ApiError::BadRequest(
            "email is already used by another account",
        ));
    }

    // 6 位数字验证码：000000 ~ 999999。
    let code = format!("{:06}", OsRng.next_u32() % 1_000_000);
    let expires_at = Utc::now() + Duration::minutes(EMAIL_CODE_TTL_MINUTES);

    // 先把该用户之前未使用的验证码全部作废，保证同时只有最新一条有效。
    email_bind_code::Entity::update_many()
        .col_expr(email_bind_code::Column::Used, Expr::value(true))
        .filter(email_bind_code::Column::UserId.eq(row.id))
        .filter(email_bind_code::Column::Used.eq(false))
        .exec(db)
        .await?;

    email_bind_code::ActiveModel {
        user_id: Set(row.id),
        email: Set(email.clone()),
        code_hash: Set(hash_email_code(row.id, &email, &code)),
        expires_at: Set(expires_at),
        attempts: Set(0),
        used: Set(false),
        ..Default::default()
    }
    .insert(db)
    .await?;

    if config::password_reset_dev_mode() {
        tracing::warn!(
            user_id = row.id,
            email = %email,
            code = %code,
            "email bind code generated (dev mode)"
        );
        Ok(ForgotPasswordResponse {
            message: "验证码已生成".to_string(),
            dev_code: Some(code),
            dev_hint: Some("开发模式：验证码直接显示，请勿在生产环境开启".to_string()),
        })
    } else {
        // 生产环境不要打印验证码，避免日志泄露。
        tracing::info!(user_id = row.id, "email bind code generated");
        Ok(ForgotPasswordResponse {
            message: "验证码已生成，请通过邮件查收".to_string(),
            dev_code: None,
            dev_hint: None,
        })
    }
}

/// 提交验证码完成邮箱绑定。
///
/// 校验通过后把 `users.email` 更新为目标邮箱并置 `email_verified = true`；
/// 验证码规则与找回密码一致：10 分钟有效、最多尝试 5 次、一次性作废。
pub async fn verify_email(
    db: &DatabaseConnection,
    authorization: Option<&str>,
    request: VerifyEmailRequest,
) -> Result<AuthUser, ApiError> {
    const INVALID: &str = "verification code is invalid or expired, please request a new one";

    let row = current_user(db, authorization).await?;
    let user_id = row.id;
    let email = normalize_email(Some(request.email))?
        .ok_or(ApiError::BadRequest("email format is invalid"))?;
    let code = request.code.trim();
    if code.len() != 6 || !code.chars().all(|character| character.is_ascii_digit()) {
        return Err(ApiError::BadRequest(INVALID));
    }

    let txn = db.begin().await?;
    // 只取“这个用户 + 这个邮箱 + 未使用 + 未过期”的最新一条验证码。
    let record = email_bind_code::Entity::find()
        .filter(email_bind_code::Column::UserId.eq(user_id))
        .filter(email_bind_code::Column::Used.eq(false))
        .filter(email_bind_code::Column::ExpiresAt.gt(Utc::now()))
        .filter(Expr::cust_with_values(
            "LOWER(email_bind_codes.email) = LOWER($1)",
            [email.clone()],
        ))
        .order_by_desc(email_bind_code::Column::Id)
        .one(&txn)
        .await?
        .ok_or(ApiError::BadRequest(INVALID))?;

    // 尝试次数超限：直接作废，必须重新申请。
    if record.attempts >= EMAIL_CODE_MAX_ATTEMPTS {
        let mut active = record.into_active_model();
        active.used = Set(true);
        active.update(&txn).await?;
        txn.commit().await?;
        return Err(ApiError::BadRequest(INVALID));
    }

    // 验证码错误：累加尝试次数，但不消耗验证码。
    if record.code_hash != hash_email_code(user_id, &email, code) {
        let attempts = record.attempts + 1;
        let mut active = record.into_active_model();
        active.attempts = Set(attempts);
        active.update(&txn).await?;
        txn.commit().await?;
        return Err(ApiError::BadRequest(INVALID));
    }

    // 校验通过：更新邮箱并标记为已验证。
    let mut active = row.into_active_model();
    active.email = Set(Some(email));
    active.email_verified = Set(true);
    let updated = active.update(&txn).await?;

    // 所有验证码一次性作废，防止旧验证码被重复使用。
    email_bind_code::Entity::update_many()
        .col_expr(email_bind_code::Column::Used, Expr::value(true))
        .filter(email_bind_code::Column::UserId.eq(user_id))
        .exec(&txn)
        .await?;

    txn.commit().await?;
    Ok(auth_user(updated))
}
