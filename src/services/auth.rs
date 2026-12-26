//! 用户注册、登录、JWT 签发及当前用户查询。

use argon2::{
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng},
    Argon2,
};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, Set,
};
use serde::{Deserialize, Serialize};

use crate::{
    entities::users,
    error::ApiError,
    models::{AuthResponse, AuthUser, LoginRequest, RegisterRequest},
};

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    sub: i32,
    exp: usize,
}

fn jwt_secret() -> Result<String, ApiError> {
    std::env::var("JWT_SECRET")
        .ok()
        .filter(|value| value.len() >= 32)
        .ok_or(ApiError::BadRequest("JWT_SECRET must be configured with at least 32 characters"))
}

fn sign_token(user_id: i32) -> Result<String, ApiError> {
    let exp = (chrono::Utc::now().timestamp() + 7 * 24 * 60 * 60) as usize;
    encode(
        &Header::default(),
        &Claims { sub: user_id, exp },
        &EncodingKey::from_secret(jwt_secret()?.as_bytes()),
    )
    .map_err(|error| ApiError::Database(sea_orm::DbErr::Custom(error.to_string())))
}

fn verify_token(token: &str) -> Result<i32, ApiError> {
    decode::<Claims>(
        token,
        &DecodingKey::from_secret(jwt_secret()?.as_bytes()),
        &Validation::default(),
    )
    .map(|data| data.claims.sub)
    .map_err(|_| ApiError::BadRequest("invalid or expired token"))
}

fn auth_user(row: users::Model) -> AuthUser {
    AuthUser {
        id: row.id,
        username: row.username,
        nickname: row.nickname,
        email: row.email,
        avatar: row.avatar,
        role: row.role,
        status: row.status,
    }
}

/// 注册新本地用户。
pub async fn register(
    db: &DatabaseConnection,
    request: RegisterRequest,
) -> Result<AuthResponse, ApiError> {
    let username = request.username.trim();
    let nickname = request.nickname.unwrap_or_else(|| username.to_string());
    let nickname = nickname.trim();
    if username.len() < 2 {
        return Err(ApiError::BadRequest("username must contain at least 2 characters"));
    }
    if nickname.is_empty() {
        return Err(ApiError::BadRequest("nickname must not be empty"));
    }
    if request.password.len() < 8 {
        return Err(ApiError::BadRequest("password must contain at least 8 characters"));
    }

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
        .map_err(|error| ApiError::Database(sea_orm::DbErr::Custom(error.to_string())))?
        .to_string();

    let active = users::ActiveModel {
        username: Set(username.to_string()),
        nickname: Set(nickname.to_string()),
        email: Set(request.email.map(|value| value.trim().to_string()).filter(|value| !value.is_empty())),
        password_hash: Set(Some(password_hash)),
        ..Default::default()
    };
    let row = active.insert(db).await?;
    let token = sign_token(row.id)?;
    Ok(AuthResponse { token, user: auth_user(row) })
}

/// 校验用户名和密码并签发登录令牌。
pub async fn login(
    db: &DatabaseConnection,
    request: LoginRequest,
) -> Result<AuthResponse, ApiError> {
    let row = users::Entity::find()
        .filter(users::Column::Username.eq(request.username.trim()))
        .one(db)
        .await?
        .ok_or(ApiError::BadRequest("invalid username or password"))?;
    if row.status != 1 {
        return Err(ApiError::BadRequest("account is not active"));
    }
    let password_hash = row.password_hash.clone()
        .ok_or(ApiError::BadRequest("password login is not enabled"))?;
    let parsed = PasswordHash::new(&password_hash)
        .map_err(|error| ApiError::Database(sea_orm::DbErr::Custom(error.to_string())))?;
    Argon2::default()
        .verify_password(request.password.as_bytes(), &parsed)
        .map_err(|_| ApiError::BadRequest("invalid username or password"))?;
    let token = sign_token(row.id)?;
    Ok(AuthResponse { token, user: auth_user(row) })
}

/// 从 Bearer Token 获取当前用户。
pub async fn me(db: &DatabaseConnection, authorization: Option<&str>) -> Result<AuthUser, ApiError> {
    let token = authorization
        .and_then(|value| value.strip_prefix("Bearer "))
        .ok_or(ApiError::BadRequest("missing authorization token"))?;
    let user_id = verify_token(token)?;
    let row = users::Entity::find_by_id(user_id)
        .one(db)
        .await?
        .ok_or(ApiError::BadRequest("user not found"))?;
    if row.status != 1 {
        return Err(ApiError::BadRequest("account is not active"));
    }
    Ok(auth_user(row))
}
