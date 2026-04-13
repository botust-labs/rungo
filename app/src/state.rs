use std::sync::Arc;

use auth::store::UserStore;
use database::init::Database;
use utils::email::EmailService;
use utils::sms::SmsService;
use utils::websocket::WsService;
pub use messaging::service::MessagingService;
use videos::service::VideoService;

use crate::constants::RuntimeConstants;

/// Application state — general services shared across all modules
#[derive(Clone)]
pub struct AppState {
    pub email: Arc<EmailService>,
    pub email_from: String,
    pub app_name: String,
    pub sms: Arc<SmsService>,
    pub ws: Arc<WsService>,
    pub db: Arc<dyn Database>,
    pub user_store: Arc<dyn UserStore>,
    pub jwt_secret: String,
    pub jwt_expiry_minutes: i64,
    pub refresh_token_expiry_days: i64,
    pub frontend_url: String,

    /// Video service — handles S3 presigned URLs + video metadata
    pub video_service: Arc<VideoService>,

    /// Messaging service — handles notifications
    pub messaging: Arc<MessagingService>,

    /// Runtime constants loaded from environment
    pub constants: RuntimeConstants,
}

impl AppState {
    pub fn new(
        email: Arc<EmailService>,
        email_from: String,
        app_name: String,
        sms: Arc<SmsService>,
        ws: Arc<WsService>,
        db: Arc<dyn Database>,
        user_store: Arc<dyn UserStore>,
        jwt_secret: String,
        jwt_expiry_minutes: i64,
        refresh_token_expiry_days: i64,
        frontend_url: String,
        video_service: Arc<VideoService>,
        messaging: Arc<MessagingService>,
        constants: RuntimeConstants,
    ) -> Self {
        Self {
            email,
            email_from,
            app_name,
            sms,
            ws,
            db,
            user_store,
            jwt_secret,
            jwt_expiry_minutes,
            refresh_token_expiry_days,
            frontend_url,
            video_service,
            messaging,
            constants,
        }
    }
}
