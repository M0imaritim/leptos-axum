use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::env;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub database_url: String,
    pub redis_url: String,
    pub port: u16,
    pub jwt_secret: String,
    pub jwt_expiry_hours: i64,
    pub mpesa: MpesaConfig,
    pub cloudinary: CloudinaryConfig,
    pub google_oauth: GoogleOAuthConfig,
    pub vapid: VapidConfig,
    pub platform_fee_percentage: f64,
    pub cancellation_penalty_percentage: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MpesaConfig {
    pub consumer_key: String,
    pub consumer_secret: String,
    pub shortcode: String,
    pub passkey: String,
    pub environment: String,
    pub callback_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloudinaryConfig {
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoogleOAuthConfig {
    pub client_id: String,
    pub client_secret: String,
    pub redirect_uri: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VapidConfig {
    pub public_key: String,
    pub private_key: String,
    pub subject: String,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        Ok(Config {
            database_url: env::var("DATABASE_URL")
                .context("DATABASE_URL must be set")?,
            redis_url: env::var("REDIS_URL")
                .unwrap_or_else(|_| "redis://localhost:6379".to_string()),
            port: env::var("PORT")
                .unwrap_or_else(|_| "8080".to_string())
                .parse()
                .context("PORT must be a valid number")?,
            jwt_secret: env::var("JWT_SECRET")
                .context("JWT_SECRET must be set")?,
            jwt_expiry_hours: env::var("JWT_EXPIRY_HOURS")
                .unwrap_or_else(|_| "168".to_string())
                .parse()
                .context("JWT_EXPIRY_HOURS must be a valid number")?,
            mpesa: MpesaConfig {
                consumer_key: env::var("MPESA_CONSUMER_KEY")
                    .unwrap_or_default(),
                consumer_secret: env::var("MPESA_CONSUMER_SECRET")
                    .unwrap_or_default(),
                shortcode: env::var("MPESA_SHORTCODE")
                    .unwrap_or_default(),
                passkey: env::var("MPESA_PASSKEY")
                    .unwrap_or_default(),
                environment: env::var("MPESA_ENVIRONMENT")
                    .unwrap_or_else(|_| "sandbox".to_string()),
                callback_url: env::var("MPESA_CALLBACK_URL")
                    .unwrap_or_default(),
            },
            cloudinary: CloudinaryConfig {
                url: env::var("CLOUDINARY_URL")
                    .unwrap_or_default(),
            },
            google_oauth: GoogleOAuthConfig {
                client_id: env::var("GOOGLE_CLIENT_ID")
                    .unwrap_or_default(),
                client_secret: env::var("GOOGLE_CLIENT_SECRET")
                    .unwrap_or_default(),
                redirect_uri: env::var("GOOGLE_REDIRECT_URI")
                    .unwrap_or_default(),
            },
            vapid: VapidConfig {
                public_key: env::var("VAPID_PUBLIC_KEY")
                    .unwrap_or_default(),
                private_key: env::var("VAPID_PRIVATE_KEY")
                    .unwrap_or_default(),
                subject: env::var("VAPID_SUBJECT")
                    .unwrap_or_default(),
            },
            platform_fee_percentage: env::var("PLATFORM_FEE_PERCENTAGE")
                .unwrap_or_else(|_| "9".to_string())
                .parse()
                .context("PLATFORM_FEE_PERCENTAGE must be a valid number")?,
            cancellation_penalty_percentage: env::var("CANCELLATION_PENALTY_PERCENTAGE")
                .unwrap_or_else(|_| "12".to_string())
                .parse()
                .context("CANCELLATION_PENALTY_PERCENTAGE must be a valid number")?,
        })
    }
}