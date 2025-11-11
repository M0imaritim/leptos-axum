use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use shared::models::UserProfile;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AuthState {
    pub token: Option<String>,
    pub user: Option<UserProfile>,
}

impl Default for AuthState {
    fn default() -> Self {
        Self {
            token: None,
            user: None,
        }
    }
}

// Manual PartialEq implementation (compare by token only)
impl PartialEq for AuthState {
    fn eq(&self, other: &Self) -> bool {
        self.token == other.token
    }
}

#[derive(Clone, Copy)]
pub struct AuthContext {
    pub auth: RwSignal<AuthState>,
}

impl AuthContext {
    pub fn new() -> Self {
        Self {
            auth: RwSignal::new(AuthState::default()),
        }
    }

    pub fn login(&self, token: String, user: UserProfile) {
        self.auth.update(|state| {
            state.token = Some(token);
            state.user = Some(user);
        });
    }

    pub fn logout(&self) {
        self.auth.set(AuthState::default());
    }

    pub fn is_authenticated(&self) -> bool {
        self.auth.get().token.is_some()
    }

    pub fn get_token(&self) -> Option<String> {
        self.auth.get().token
    }

    pub fn get_user(&self) -> Option<UserProfile> {
        self.auth.get().user
    }
}

pub fn provide_auth_context() -> AuthContext {
    let ctx = AuthContext::new();
    provide_context(ctx);
    ctx
}

pub fn use_auth() -> AuthContext {
    use_context::<AuthContext>().expect("AuthContext not provided")
}