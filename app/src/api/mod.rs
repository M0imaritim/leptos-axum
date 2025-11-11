pub mod auth;

pub use auth::*;

#[cfg(not(feature = "ssr"))]
pub const API_BASE_URL: &str = "http://localhost:8080/api";

#[cfg(feature = "ssr")]
pub const API_BASE_URL: &str = "http://localhost:8080/api";