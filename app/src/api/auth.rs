use gloo_net::http::Request;
use serde::{Deserialize, Serialize};
use shared::types::auth::{LoginRequest, LoginResponse, RegisterRequest};
use shared::models::UserProfile;

use super::API_BASE_URL;

// Register user
pub async fn register_user(
    full_name: String,
    email: String,
    phone: String,
    password: String,
    is_runner: bool,
) -> Result<LoginResponse, String> {
    let req = RegisterRequest {
        full_name,
        email,
        phone,
        password,
        is_runner: Some(is_runner),
    };

    let response = Request::post(&format!("{}/auth/register", API_BASE_URL))
        .json(&req)
        .map_err(|e| format!("Failed to serialize request: {}", e))?
        .send()
        .await
        .map_err(|e| format!("Network error: {}", e))?;

    if response.ok() {
        response
            .json::<LoginResponse>()
            .await
            .map_err(|e| format!("Failed to parse response: {}", e))
    } else {
        let error = response
            .json::<ErrorResponse>()
            .await
            .map_err(|_| "Failed to parse error response".to_string())?;
        Err(error.message)
    }
}

// Login user
pub async fn login_user(email: String, password: String) -> Result<LoginResponse, String> {
    let req = LoginRequest { email, password };

    let response = Request::post(&format!("{}/auth/login", API_BASE_URL))
        .json(&req)
        .map_err(|e| format!("Failed to serialize request: {}", e))?
        .send()
        .await
        .map_err(|e| format!("Network error: {}", e))?;

    if response.ok() {
        response
            .json::<LoginResponse>()
            .await
            .map_err(|e| format!("Failed to parse response: {}", e))
    } else {
        let error = response
            .json::<ErrorResponse>()
            .await
            .map_err(|_| "Failed to parse error response".to_string())?;
        Err(error.message)
    }
}

// Get current user
pub async fn get_current_user(token: String) -> Result<UserProfile, String> {
    let response = Request::get(&format!("{}/auth/me", API_BASE_URL))
        .header("Authorization", &format!("Bearer {}", token))
        .send()
        .await
        .map_err(|e| format!("Network error: {}", e))?;

    if response.ok() {
        response
            .json::<UserProfile>()
            .await
            .map_err(|e| format!("Failed to parse response: {}", e))
    } else {
        Err("Unauthorized".to_string())
    }
}

// Update profile
pub async fn update_profile(
    token: String,
    full_name: Option<String>,
    phone: Option<String>,
    runner_latitude: Option<f64>,
    runner_longitude: Option<f64>,
) -> Result<UserProfile, String> {
    use shared::types::auth::UpdateProfileRequest;

    let req = UpdateProfileRequest {
        full_name,
        phone,
        profile_photo_url: None,
        runner_latitude,
        runner_longitude,
    };

    let response = Request::patch(&format!("{}/auth/profile", API_BASE_URL))
        .header("Authorization", &format!("Bearer {}", token))
        .json(&req)
        .map_err(|e| format!("Failed to serialize request: {}", e))?
        .send()
        .await
        .map_err(|e| format!("Network error: {}", e))?;

    if response.ok() {
        response
            .json::<UserProfile>()
            .await
            .map_err(|e| format!("Failed to parse response: {}", e))
    } else {
        let error = response
            .json::<ErrorResponse>()
            .await
            .map_err(|_| "Failed to parse error response".to_string())?;
        Err(error.message)
    }
}

#[derive(Debug, Deserialize, Serialize)]
struct ErrorResponse {
    pub error: String,
    pub message: String,
}