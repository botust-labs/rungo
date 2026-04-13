//! Users handler

use actix_web::{Error, HttpResponse, web};

pub async fn get_me(
    state: web::Data<crate::routes::AppState>,
    claims: middleware::jwt::Claims,
) -> Result<HttpResponse, actix_web::Error> {
    let user_id = database::utils::parse_id(&claims.sub)
        .map_err(|_| actix_web::error::ErrorBadRequest("Invalid user ID in token"))?;

    let user = state.users.find_by_id(&user_id)
        .map_err(|_| actix_web::error::ErrorInternalServerError("Database error"))?
        .ok_or_else(|| actix_web::error::ErrorNotFound("User not found"))?;

    let response = utils::response::ApiResponse::success_data(
        "User profile retrieved",
        crate::models::user::UserResponse::from(user)
    );

    Ok(HttpResponse::Ok().json(response))
}

pub async fn get_user(
    _state: web::Data<crate::routes::AppState>,
    _user_id: web::Path<String>,
) -> Result<HttpResponse, Error> {
    Ok(HttpResponse::Ok().json(serde_json::json!({ "message": "Get user" })))
}

pub async fn update_user(
    state: web::Data<crate::routes::AppState>,
    path: web::Path<String>,
    claims: middleware::jwt::Claims,
    update_req: web::Json<crate::models::user::UpdateUserInput>,
) -> Result<HttpResponse, Error> {
    let path_id = path.into_inner();
    let token_user_id = claims.sub.clone();

    // Ensure the user is updating their own profile
    if path_id != token_user_id {
         return Ok(HttpResponse::Forbidden().json(
            utils::response::ApiResponse::<()>::error("You can only update your own profile", None)
        ));
    }

    let user_id = database::utils::parse_id(&path_id)
        .map_err(|_| actix_web::error::ErrorBadRequest("Invalid user ID"))?;

    let updated_user = state.users.update(&user_id, update_req.into_inner())
        .map_err(|e| actix_web::error::ErrorInternalServerError(format!("Database error: {}", e)))?;

    Ok(HttpResponse::Ok().json(
        utils::response::ApiResponse::success_data(
            "User updated successfully", 
            crate::models::user::UserResponse::from(updated_user)
        )
    ))
}

pub async fn delete_user(
    _state: web::Data<crate::routes::AppState>,
    _user_id: web::Path<String>,
) -> Result<HttpResponse, Error> {
    Ok(HttpResponse::Ok().json(serde_json::json!({ "message": "Delete user" })))
}

pub async fn list_users(
    _state: web::Data<crate::routes::AppState>,
    _query: web::Query<serde_json::Value>,
) -> Result<HttpResponse, Error> {
    Ok(HttpResponse::Ok().json(serde_json::json!({ "message": "List users" })))
}

pub async fn deactivate_user(
    _state: web::Data<crate::routes::AppState>,
    _user_id: web::Path<String>,
) -> Result<HttpResponse, Error> {
    Ok(HttpResponse::Ok().json(serde_json::json!({ "message": "Deactivate user" })))
}

pub async fn activate_user(
    _state: web::Data<crate::routes::AppState>,
    _user_id: web::Path<String>,
) -> Result<HttpResponse, Error> {
    Ok(HttpResponse::Ok().json(serde_json::json!({ "message": "Activate user" })))
}
