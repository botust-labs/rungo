//! Profile Routes Configuration

use actix_web::web;
use crate::handler::profile::{get_my_profile, update_my_profile};
use middleware::jwt::JwtMiddleware;

pub fn configure(cfg: &mut web::ServiceConfig, jwt_secret: String) {
    cfg.service(
        web::scope("/profile")
            .wrap(JwtMiddleware::from_secret(jwt_secret))
            .route("/me", web::get().to(get_my_profile))
            .route("/me", web::put().to(update_my_profile))
    );
}
