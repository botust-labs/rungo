use actix_web::{App, HttpServer, web};
use std::sync::Arc;

use app::config::AppConfig;
use app::constants::RuntimeConstants;
use app::routes::init_routes;
use app::state::AppState;

// Utils - Multi-Library Logger with daily rotation
use middleware::init_multi_library_logging;
use middleware::tracing::info;

// Database
use database::init::{DatabaseConfig, init_database};

// Services
use utils::email::{EmailService, SmtpConfig};
use utils::sms::{SmsService, TwilioConfig};
use utils::websocket::{WsServerConfig, WsService};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // ── Multi-Library Logging with Daily Rotation ─────────────────────────────
    // Separate log files for each library: auth, listings, payments, database, etc.
    let debug_mode = cfg!(debug_assertions);
    let _guards = init_multi_library_logging(debug_mode);
    
    info!("Starting Rungo API...");
    info!("Debug Mode: {}", debug_mode);

    // ── Config ────────────────────────────────────────────────────────────────
    let config = AppConfig::from_env();
    info!("Configuration loaded");

    // ── MongoDB (sync, for actix-web handlers) ────────────────────────────────
    let db_config = DatabaseConfig::new(&config.db_uri, &config.db_name);
    let db  = Arc::new(init_database(db_config).expect("Failed to initialize database"));
    info!("MongoDB connected");

    // ── VideoService (sync MongoDB, S3-backed) ────────────────────────────────────────
    let s3_config    = config.s3_config();
    let mongo_db     = db.database();
    let video_service = videos::build_service(s3_config, mongo_db.clone())
        .await
        .expect("Failed to initialize VideoService");
    let video_service = Arc::new(video_service);
    info!("VideoService initialized (Contabo S3: {:?})", config.s3_endpoint_url);

    // ── Email ─────────────────────────────────────────────────────────────────
    let email = match config.email_provider.as_str() {
        "smtp" => {
            let smtp_config = SmtpConfig::new("smtp.example.com", 587, "user", "pass");
            Arc::new(EmailService::smtp(smtp_config))
        }
        _ => Arc::new(EmailService::sendgrid(&config.email_api_key, &config.email_from)),
    };

    // ── SMS ───────────────────────────────────────────────────────────────────
    let sms = Arc::new(SmsService::twilio(TwilioConfig::new(
        &config.sms_account_sid,
        &config.sms_auth_token,
        &config.sms_from_number,
    )));

    // ── WebSocket ─────────────────────────────────────────────────────────────
    let ws_config = WsServerConfig::new(
        &config.ws_url.replace("wss://", "").replace("ws://", ""),
        9944,
    );
    let ws = Arc::new(WsService::new(ws_config));

    // ── User Store ────────────────────────────────────────────────────────────
    let user_collection = mongo_db.collection::<auth::models::user::User>("users");
    let user_store   = Arc::new(auth::store::database::MongoUserStore::new(user_collection));

    // ── Messaging Service ─────────────────────────────────────────────────────
    let notification_collection = mongo_db.collection::<messaging::models::Notification>("notifications");
    let notification_store = Arc::new(messaging::store::mongo::MongoNotificationStore::new(notification_collection));
    let messaging = Arc::new(messaging::service::MessagingService::new(notification_store, ws.clone()));

    // ── Runtime Constants ─────────────────────────────────────────────────────
    let constants = RuntimeConstants::from_env();

    // ── App State ─────────────────────────────────────────────────────────────
    let state = AppState::new(
        email,
        config.email_from.clone(),
        config.app_name.clone(),
        sms,
        ws,
        db.clone(),
        user_store,
        config.jwt_secret.clone(),
        config.jwt_expiry_minutes,
        config.refresh_token_expiry_days,
        config.frontend_url.clone(),
        video_service,
        messaging,
        constants,
    );

    info!("Starting HTTP server on {}:{}", config.server_ip, config.server_port);

    // ── HTTP Server ───────────────────────────────────────────────────────────
    HttpServer::new(move || {
        let state_for_routes = state.clone();
        let routes_mongo_db  = mongo_db.clone();
        
        // Build CORS middleware from configuration
        let mut cors = actix_cors::Cors::default();
        for origin in &config.allowed_origins {
            cors = cors.allowed_origin(origin);
        }
        
        App::new()
            .wrap(actix_web::middleware::Logger::default())
            .wrap(middleware::TracingMiddleware)
            .wrap(
                cors
                    .allowed_methods(vec!["GET", "POST", "PUT", "DELETE", "PATCH"])
                    .allowed_headers(vec![
                        actix_web::http::header::AUTHORIZATION,
                        actix_web::http::header::CONTENT_TYPE,
                        actix_web::http::header::ACCEPT,
                        actix_web::http::header::RANGE,
                    ])
                    .expose_headers(vec![
                        actix_web::http::header::CONTENT_RANGE,
                        actix_web::http::header::CONTENT_LENGTH,
                        actix_web::http::header::ACCEPT_RANGES,
                    ])
                    .max_age(3600)
                    .supports_credentials(),
            )
            .wrap(middleware::security::SecurityHeaders)
            .app_data(web::Data::new(state.clone()))
            .app_data(web::JsonConfig::default().limit(10_485_760)) // 10MB limit to prevent large payload DoS
            .configure(move |cfg| init_routes(cfg, &state_for_routes, &routes_mongo_db))
            .service(health_check)
    })
    .bind((config.server_ip.as_str(), config.server_port))?
    .run()
    .await
}

#[actix_web::get("/health")]
async fn health_check() -> impl actix_web::Responder {
    actix_web::HttpResponse::Ok().json(serde_json::json!({
        "status": "healthy",
        "service": "Rungo-api"
    }))
}
