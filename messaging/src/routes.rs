use actix_web::web;
use middleware::jwt::JwtMiddleware;

pub fn configure(cfg: &mut web::ServiceConfig, jwt_secret: String) {
    cfg.service(
        web::scope("/notifications")
            .wrap(JwtMiddleware::from_secret(jwt_secret))
            .route("", web::get().to(crate::handler::get_notifications))
            .route("/unread-count", web::get().to(crate::handler::get_unread_count))
            .route("/read-all", web::patch().to(crate::handler::mark_all_read))
            .route("/{id}/read", web::patch().to(crate::handler::mark_read))
    );
}
