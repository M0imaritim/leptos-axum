use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(sqlx::FromRow))]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub phone: String,
    #[serde(skip_serializing)]
    pub password_hash: Option<String>,
    pub full_name: String,
    pub profile_photo_url: Option<String>,
    pub is_runner: bool,
    pub is_verified_runner: bool,
    pub runner_available: bool,
    pub runner_latitude: Option<f64>,
    pub runner_longitude: Option<f64>,
    pub google_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserPublic {
    pub id: Uuid,
    pub email: String,
    pub phone: String,
    pub full_name: String,
    pub profile_photo_url: Option<String>,
    pub is_runner: bool,
    pub is_verified_runner: bool,
    pub runner_available: bool,
    pub created_at: DateTime<Utc>,
}

impl From<User> for UserPublic {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            email: user.email,
            phone: user.phone,
            full_name: user.full_name,
            profile_photo_url: user.profile_photo_url,
            is_runner: user.is_runner,
            is_verified_runner: user.is_verified_runner,
            runner_available: user.runner_available,
            created_at: user.created_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProfile {
    pub id: Uuid,
    pub email: String,
    pub phone: String,
    pub full_name: String,
    pub profile_photo_url: Option<String>,
    pub is_runner: bool,
    pub is_verified_runner: bool,
    pub runner_available: bool,
    pub runner_latitude: Option<f64>,
    pub runner_longitude: Option<f64>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<User> for UserProfile {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            email: user.email,
            phone: user.phone,
            full_name: user.full_name,
            profile_photo_url: user.profile_photo_url,
            is_runner: user.is_runner,
            is_verified_runner: user.is_verified_runner,
            runner_available: user.runner_available,
            runner_latitude: user.runner_latitude,
            runner_longitude: user.runner_longitude,
            created_at: user.created_at,
            updated_at: user.updated_at,
        }
    }
}