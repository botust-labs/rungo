//! Profile Web Handlers

use actix_web::{web, HttpResponse, Error};
use middleware::jwt::Claims;
use crate::store::profile_store::{ProfileError};
use crate::models::profile::UpdateProfileInput;
use crate::state::ProfileAppState;
use database::utils::parse_id;

/// Get current user profile
pub async fn get_my_profile(
    state: web::Data<ProfileAppState>,
    claims: Claims,
) -> Result<HttpResponse, Error> {
    let store = &state.profiles;
    crate::info!("Action: Fetch profile - User: {}", claims.sub);
    let user_id = parse_id(&claims.sub)
        .map_err(|_| actix_web::error::ErrorBadRequest("Invalid user ID"))?;

    match store.find_by_user_id(&user_id) {
        Ok(Some(profile)) => {
            let resp = utils::response::ApiResponse::success_data("Profile fetched", profile);
            Ok(HttpResponse::Ok().json(resp))
        },
        Ok(None) => {
            // Auto-create if missing (e.g. migration from old system)
            let new_profile = store.create(&user_id)
                .map_err(|e| actix_web::error::ErrorInternalServerError(format!("{:?}", e)))?;
            let resp = utils::response::ApiResponse::success_data("Profile created", new_profile);
            Ok(HttpResponse::Created().json(resp))
        },
        Err(e) => {
            let resp: utils::response::ApiResponse<()> = utils::response::ApiResponse::error(format!("{:?}", e), None);
            Ok(HttpResponse::InternalServerError().json(resp))
        },
    }
}

/// Update user profile
pub async fn update_my_profile(
    state: web::Data<ProfileAppState>,
    claims: Claims,
    input: web::Json<UpdateProfileInput>,
) -> Result<HttpResponse, Error> {
    let store = &state.profiles;
    crate::info!("Action: Update profile - User: {}", claims.sub);
    let user_id = parse_id(&claims.sub)
        .map_err(|_| actix_web::error::ErrorBadRequest("Invalid user ID"))?;

    match store.update(&user_id, input.0.clone()) {
        Ok(profile) => {
            let resp = utils::response::ApiResponse::success_data("Profile updated", profile);
            Ok(HttpResponse::Ok().json(resp))
        },
        Err(ProfileError::NotFound) => {
            // Auto-create if missing
            store.create(&user_id)
                .map_err(|e| actix_web::error::ErrorInternalServerError(format!("{:?}", e)))?;
            
            // Retry update
            let profile = store.update(&user_id, input.0.clone())
                .map_err(|e| actix_web::error::ErrorInternalServerError(format!("{:?}", e)))?;
            
            let resp = utils::response::ApiResponse::success_data("Profile created and updated", profile);
            Ok(HttpResponse::Created().json(resp))
        },
        Err(e) => {
            let resp: utils::response::ApiResponse<()> = utils::response::ApiResponse::error(format!("{:?}", e), None);
            Ok(HttpResponse::InternalServerError().json(resp))
        },
    }
}
