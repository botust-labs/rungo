use actix_web::web;
use std::sync::Arc;

use crate::state::AppState;
use auth::routes::configure       as auth_configure;
use auth::routes::init            as auth_init;
use agencies::routes::configure   as agencies_configure;
use agencies::routes::init        as agencies_init;
use listings::routes::configure   as listings_configure;
use listings::routes::init        as listings_init;
use videos::http::{VideoAppState, configure as videos_configure};
use contact_us::routes::configure as contact_us_configure;
use contact_us::routes::init      as contact_us_init;
use profile::routes::configure    as profile_configure;
use profile::init::init           as profile_init;
use messaging::routes::configure  as messaging_configure;
use crate::ws::handler::ws_index;

/// Initialize all routes.
/// Accepts MongoDB database instance (from `MongoConnection.database()`).
pub fn init_routes(
    cfg:       &mut web::ServiceConfig,
    state:     &AppState,
    mongo_db:  &mongodb::sync::Database,
) {
    // Initialize feature-specific AppStates
    let profile_state = profile_init(mongo_db);
    
    let auth_state = auth_init(
        mongo_db,
        state.user_store.clone(),
        state.jwt_secret.clone(),
        state.jwt_expiry_minutes,
        state.refresh_token_expiry_days,
        state.email.clone(),
        state.email_from.clone(),
        state.app_name.clone(),
        state.frontend_url.clone(),
    );

    let agencies_state = agencies_init(
        mongo_db, 
        state.user_store.clone(),
        profile_state.actions.clone(),
        state.messaging.clone(),
    );
    
    let listings_state = listings_init(
        mongo_db,
        state.user_store.clone(),
        agencies_state.agencies.clone(),
        state.video_service.clone(),
        profile_state.actions.clone(),
        state.messaging.clone(),
    );

    let video_state = VideoAppState::new(Arc::clone(&state.video_service));
    let contact_us_state = contact_us_init(mongo_db);

    // Register AppStates
    cfg.app_data(web::Data::new(auth_state.clone()));
    cfg.app_data(web::Data::new(agencies_state.clone()));
    cfg.app_data(web::Data::new(listings_state.clone()));
    cfg.app_data(web::Data::new(video_state));
    cfg.app_data(web::Data::new(contact_us_state.clone()));
    cfg.app_data(web::Data::new(profile_state.clone()));
    cfg.app_data(web::Data::new(state.messaging.clone()));

    // Configure Routes under /api/v1 scope
    cfg.service(
        web::scope("/api/v1")
            .configure(|c| auth_configure(c, auth_state.jwt_secret.clone()))
            .configure(|c| agencies_configure(c, state.jwt_secret.clone()))
            .configure(|c| listings_configure(c, state.jwt_secret.clone()))
            .configure(|c| videos_configure(c, state.jwt_secret.clone()))
            .configure(|c| profile_configure(c, state.jwt_secret.clone()))
            .configure(|c| messaging_configure(c, state.jwt_secret.clone()))
            .configure(contact_us_configure)
    );

    // WebSocket - Separate from /api/v1 because it's not a REST endpoint
    cfg.route("/ws", web::get().to(ws_index));
}
