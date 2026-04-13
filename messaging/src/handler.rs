use actix_web::{web, HttpResponse, Responder};
use crate::service::MessagingService;
use database::utils::DbId;
use middleware::jwt::Claims;
use std::sync::Arc;
use utils::response::ApiResponse;

pub async fn get_notifications(
    service: web::Data<Arc<MessagingService>>,
    claims: Claims,
    query: web::Query<PaginationQuery>,
) -> impl Responder {
    let user_id = match DbId::from_str(&claims.sub) {
        Ok(id) => id,
        Err(_) => return HttpResponse::BadRequest().json(ApiResponse::<()>::error("Invalid user ID", None)),
    };

    let limit = query.limit.unwrap_or(20);
    let skip = query.skip.unwrap_or(0);

    match service.get_user_notifications(&user_id, limit as i64, skip as i64) {
        Ok(notifications) => HttpResponse::Ok().json(ApiResponse::success_data("Notifications retrieved", notifications)),
        Err(e) => HttpResponse::InternalServerError().json(ApiResponse::<()>::error(&e.to_string(), None)),
    }
}

pub async fn get_unread_count(
    service: web::Data<Arc<MessagingService>>,
    claims: Claims,
) -> impl Responder {
    let user_id = match DbId::from_str(&claims.sub) {
        Ok(id) => id,
        Err(_) => return HttpResponse::BadRequest().json(ApiResponse::<()>::error("Invalid user ID", None)),
    };

    match service.get_unread_count(&user_id) {
        Ok(count) => HttpResponse::Ok().json(ApiResponse::success_data("Unread count retrieved", count)),
        Err(e) => HttpResponse::InternalServerError().json(ApiResponse::<()>::error(&e.to_string(), None)),
    }
}

pub async fn mark_read(
    service: web::Data<Arc<MessagingService>>,
    id: web::Path<String>,
) -> impl Responder {
    let notif_id = match DbId::from_str(&id) {
        Ok(id) => id,
        Err(_) => return HttpResponse::BadRequest().json(ApiResponse::<()>::error("Invalid notification ID", None)),
    };

    match service.mark_as_read(&notif_id) {
        Ok(_) => HttpResponse::Ok().json(ApiResponse::<()>::ok("Notification marked as read")),
        Err(e) => HttpResponse::InternalServerError().json(ApiResponse::<()>::error(&e.to_string(), None)),
    }
}

pub async fn mark_all_read(
    service: web::Data<Arc<MessagingService>>,
    claims: Claims,
) -> impl Responder {
    let user_id = match DbId::from_str(&claims.sub) {
        Ok(id) => id,
        Err(_) => return HttpResponse::BadRequest().json(ApiResponse::<()>::error("Invalid user ID", None)),
    };

    match service.mark_all_as_read(&user_id) {
        Ok(_) => HttpResponse::Ok().json(ApiResponse::<()>::ok("All notifications marked as read")),
        Err(e) => HttpResponse::InternalServerError().json(ApiResponse::<()>::error(&e.to_string(), None)),
    }
}

#[derive(serde::Deserialize)]
pub struct PaginationQuery {
    pub limit: Option<u32>,
    pub skip: Option<u32>,
}
