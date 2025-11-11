use axum::{
    extract::State,
    routing::{get, post},
    Json, Router,
};
use shared::types::auth::{LoginRequest, LoginResponse, RegisterRequest, UpdateProfileRequest};
use validator::Validate;

use crate::{
    app::AppState,
    error::ApiError,
    extractors::AuthUser,
    handlers::auth as auth_handlers,
};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/me", get(me))
        .route("/profile", get(get_profile).patch(update_profile))
}

async fn register(
    State(state): State<AppState>,
    Json(req): Json<RegisterRequest>,
) -> Result<Json<LoginResponse>, ApiError> {
    // Validate request
    req.validate()
        .map_err(|e| ApiError::from(shared::types::errors::AppError::ValidationError(e.to_string())))?;

    let response = auth_handlers::register_user(&state.pool, &state.jwt_manager, req)
        .await
        .map_err(ApiError::from)?;

    Ok(Json(response))
}

async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, ApiError> {
    // Validate request
    req.validate()
        .map_err(|e| ApiError::from(shared::types::errors::AppError::ValidationError(e.to_string())))?;

    let response = auth_handlers::login_user(&state.pool, &state.jwt_manager, req)
        .await
        .map_err(ApiError::from)?;

    Ok(Json(response))
}

async fn me(
    AuthUser(user): AuthUser,
) -> Result<Json<shared::models::UserProfile>, ApiError> {
    Ok(Json(shared::models::UserProfile::from(user)))
}

async fn get_profile(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<Json<shared::models::UserProfile>, ApiError> {
    let profile = auth_handlers::get_user_profile(&state.pool, user.id)
        .await
        .map_err(ApiError::from)?;
    Ok(Json(profile))
}

async fn update_profile(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(req): Json<UpdateProfileRequest>,
) -> Result<Json<shared::models::UserProfile>, ApiError> {
    // Validate request
    req.validate()
        .map_err(|e| ApiError::from(shared::types::errors::AppError::ValidationError(e.to_string())))?;

    let profile = auth_handlers::update_user_profile(
        &state.pool,
        user.id,
        req.full_name,
        req.phone,
        req.profile_photo_url,
        req.runner_latitude,
        req.runner_longitude,
    )
    .await
    .map_err(ApiError::from)?;

    Ok(Json(profile))
}