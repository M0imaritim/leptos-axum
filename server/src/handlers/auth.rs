use anyhow::{Context, Result};
use shared::{
    models::{User, UserProfile},
    types::auth::{LoginRequest, LoginResponse, RegisterRequest},
    types::errors::AppError,
};
use sqlx::PgPool;
use uuid::Uuid;

use crate::utils::{hash_password, verify_password, JwtManager};

use regex::Regex;
use once_cell::sync::Lazy;

static PHONE_REGEX: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"^(\+254|0)[17]\d{8}$").unwrap()
});

fn validate_kenyan_phone(phone: &str) -> bool {
    PHONE_REGEX.is_match(phone)
}

pub async fn register_user(
    pool: &PgPool,
    jwt_manager: &JwtManager,
    req: RegisterRequest,
) -> Result<LoginResponse, AppError> {
    if !validate_kenyan_phone(&req.phone) {
        return Err(AppError::ValidationError(
            "Invalid phone number format. Use 07XXXXXXXX or +2547XXXXXXXX".to_string()
        ));
    }

    // Check if email already exists
    let existing_user = sqlx::query_as::<_, User>(
        "SELECT * FROM users WHERE email = $1"
    )
    .bind(&req.email)
    .fetch_optional(pool)
    .await?;

    if existing_user.is_some() {
        return Err(AppError::ValidationError("Email already registered".to_string()));
    }

    // Check if phone already exists
    let existing_phone = sqlx::query_as::<_, User>(
        "SELECT * FROM users WHERE phone = $1"
    )
    .bind(&req.phone)
    .fetch_optional(pool)
    .await?;

    if existing_phone.is_some() {
        return Err(AppError::ValidationError("Phone number already registered".to_string()));
    }

    // Hash password
    let password_hash = hash_password(&req.password)
        .map_err(|_| AppError::InternalError)?;

    // Create user
    let user = sqlx::query_as::<_, User>(
        r#"
        INSERT INTO users (email, phone, password_hash, full_name, is_runner)
        VALUES ($1, $2, $3, $4, $5)
        RETURNING *
        "#
    )
    .bind(&req.email)
    .bind(&req.phone)
    .bind(&password_hash)
    .bind(&req.full_name)
    .bind(req.is_runner.unwrap_or(false))
    .fetch_one(pool)
    .await?;

    // Generate JWT
    let token = jwt_manager
        .generate_token(user.id, user.email.clone())
        .map_err(|_| AppError::InternalError)?;

    Ok(LoginResponse {
        token,
        user: UserProfile::from(user),
    })
}

pub async fn login_user(
    pool: &PgPool,
    jwt_manager: &JwtManager,
    req: LoginRequest,
) -> Result<LoginResponse, AppError> {
    // Find user by email
    let user = sqlx::query_as::<_, User>(
        "SELECT * FROM users WHERE email = $1"
    )
    .bind(&req.email)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::AuthError("Invalid credentials".to_string()))?;

    // Check if user has password (not OAuth-only)
    let password_hash = user.password_hash
        .as_ref()
        .ok_or_else(|| AppError::AuthError("Please use Google Sign-In".to_string()))?;

    // Verify password
    let is_valid = verify_password(&req.password, password_hash)
        .map_err(|_| AppError::InternalError)?;

    if !is_valid {
        return Err(AppError::AuthError("Invalid credentials".to_string()));
    }

    // Generate JWT
    let token = jwt_manager
        .generate_token(user.id, user.email.clone())
        .map_err(|_| AppError::InternalError)?;

    Ok(LoginResponse {
        token,
        user: UserProfile::from(user),
    })
}

pub async fn get_user_profile(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<UserProfile, AppError> {
    let user = sqlx::query_as::<_, User>(
        "SELECT * FROM users WHERE id = $1"
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

    Ok(UserProfile::from(user))
}

pub async fn update_user_profile(
    pool: &PgPool,
    user_id: Uuid,
    full_name: Option<String>,
    phone: Option<String>,
    profile_photo_url: Option<String>,
    runner_latitude: Option<f64>,
    runner_longitude: Option<f64>,
) -> Result<UserProfile, AppError> {
    // Check if phone is being updated and if it's already taken
    if let Some(ref new_phone) = phone {
        let existing = sqlx::query_as::<_, User>(
            "SELECT * FROM users WHERE phone = $1 AND id != $2"
        )
        .bind(new_phone)
        .bind(user_id)
        .fetch_optional(pool)
        .await?;

        if existing.is_some() {
            return Err(AppError::ValidationError("Phone number already in use".to_string()));
        }
    }

    // Build dynamic update query
    let mut query = String::from("UPDATE users SET updated_at = NOW()");
    let mut param_count = 1;
    
    if full_name.is_some() {
        param_count += 1;
        query.push_str(&format!(", full_name = ${}", param_count));
    }
    if phone.is_some() {
        param_count += 1;
        query.push_str(&format!(", phone = ${}", param_count));
    }
    if profile_photo_url.is_some() {
        param_count += 1;
        query.push_str(&format!(", profile_photo_url = ${}", param_count));
    }
    if runner_latitude.is_some() {
        param_count += 1;
        query.push_str(&format!(", runner_latitude = ${}", param_count));
    }
    if runner_longitude.is_some() {
        param_count += 1;
        query.push_str(&format!(", runner_longitude = ${}", param_count));
    }

    query.push_str(&format!(" WHERE id = $1 RETURNING *"));

    let mut q = sqlx::query_as::<_, User>(&query).bind(user_id);

    if let Some(name) = full_name {
        q = q.bind(name);
    }
    if let Some(p) = phone {
        q = q.bind(p);
    }
    if let Some(photo) = profile_photo_url {
        q = q.bind(photo);
    }
    if let Some(lat) = runner_latitude {
        q = q.bind(lat);
    }
    if let Some(lon) = runner_longitude {
        q = q.bind(lon);
    }

    let user = q.fetch_one(pool).await?;

    Ok(UserProfile::from(user))
}
