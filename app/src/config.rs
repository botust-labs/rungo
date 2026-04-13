use dotenvy::from_filename;
use std::env;

/// Configuration error for detailed error reporting
#[derive(Debug)]
pub struct ConfigError {
    pub message: String,
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Configuration Error: {}", self.message)
    }
}

impl std::error::Error for ConfigError {}

pub type ConfigResult<T> = Result<T, ConfigError>;

#[derive(Debug, Clone)]
pub struct AppConfig {
    // Database
    pub db_uri: String,
    pub db_name: String,

    // Server
    pub server_ip: String,
    pub server_port: u16,

    // JWT
    pub jwt_secret: String,
    pub jwt_expiry_minutes: i64,
    pub refresh_token_expiry_days: i64,

    // WebSocket
    pub ws_url: String,

    // Frontend URL (for password reset links, etc.)
    pub frontend_url: String,

    // Email (SendGrid)
    pub email_provider: String,
    pub email_api_key: String,
    pub email_from: String,
    pub email_from_name: String,
    pub app_name: String,

    // SMS (Twilio)
    pub sms_provider: String,
    pub sms_account_sid: String,
    pub sms_auth_token: String,
    pub sms_from_number: String,

    // S3 / Contabo Object Storage (for video, image, thumbnail uploads)
    pub s3_bucket: String,
    pub s3_region: String,
    pub s3_endpoint_url: Option<String>,
    pub s3_access_key: Option<String>,
    pub s3_secret_key: Option<String>,
    pub s3_force_path_style: bool,
    pub s3_presign_ttl_secs: u64,

    // CORS
    pub allowed_origins: Vec<String>,
}

impl AppConfig {
    /// Load configuration from environment variables
    ///
    /// # Panics
    /// Panics if any required configuration is missing or invalid
    pub fn from_env() -> Self {
        // Load default .env from CWD or any parent directory
        let search_result = dotenvy::dotenv();
        if let Ok(path) = search_result {
            println!("Successfully loaded environment via dotenv() search from: {:?}", path);
        }

        // Also try specific production file paths
        let env_paths = ["app/.env.prod", ".env.prod", "backend/app/.env.prod"];
        for path in env_paths {
            if from_filename(path).is_ok() {
                println!("Successfully loaded specific environment file: {}", path);
                break;
            }
        }

        println!("Current Working Directory: {:?}", std::env::current_dir().unwrap_or_default());
        
        // Validate in strict mode to ensure all configs are present
        match Self::try_from_env() {
            Ok(config) => config,
            Err(e) => {
                eprintln!("Configuration Error Detail: {}", e);
                panic!("Failed to load configuration: {}", e);
            }
        }
    }


    /// Try to load configuration with detailed error handling
    ///
    /// # Returns
    /// - `Ok(AppConfig)` if all required variables are present and valid
    /// - `Err(ConfigError)` with detailed error message if validation fails
    pub fn try_from_env() -> ConfigResult<Self> {
        // Database
        let db_uri = env::var("DB_URI")
            .map_err(|_| ConfigError { message: "DB_URI not set".to_string() })?;
        
        let db_name = env::var("DB_NAME")
            .map_err(|_| ConfigError { message: "DB_NAME not set".to_string() })?;

        // Server
        let server_ip = env::var("SERVER_IP")
            .unwrap_or_else(|_| "127.0.0.1".to_string());
        
        let server_port = env::var("SERVER_PORT")
            .unwrap_or_else(|_| "8000".to_string())
            .parse::<u16>()
            .map_err(|_| ConfigError {
                message: "SERVER_PORT must be a valid port number (0-65535)".to_string(),
            })?;

        // JWT (CRITICAL: Must be ≥ 32 bytes for HS256)
        let jwt_secret = env::var("JWT_SECRET")
            .map_err(|_| ConfigError {
                message: "JWT_SECRET not set. Required for authentication.".to_string(),
            })?;

        // Validate JWT secret strength
        if jwt_secret.len() < 32 {
            return Err(ConfigError {
                message: format!(
                    "JWT_SECRET must be at least 32 bytes long for HS256 security (current: {} bytes). \
                    Weak secrets are vulnerable to brute-force attacks. Generate with: \
                    `openssl rand -base64 32`",
                    jwt_secret.len()
                ),
            });
        }

        let jwt_expiry_minutes = env::var("JWT_EXPIRY_MINUTES")
            .unwrap_or_else(|_| "60".to_string())
            .parse::<i64>()
            .map_err(|_| ConfigError {
                message: "JWT_EXPIRY_MINUTES must be a valid number".to_string(),
            })?;

        // Validate JWT expiry is reasonable
        if jwt_expiry_minutes < 1 || jwt_expiry_minutes > 1440 {
            return Err(ConfigError {
                message: "JWT_EXPIRY_MINUTES should be between 1 and 1440 minutes (24 hours)".to_string(),
            });
        }

        let refresh_token_expiry_days = env::var("REFRESH_TOKEN_EXPIRY_DAYS")
            .unwrap_or_else(|_| "7".to_string())
            .parse::<i64>()
            .map_err(|_| ConfigError {
                message: "REFRESH_TOKEN_EXPIRY_DAYS must be a valid number".to_string(),
            })?;

        // Validate refresh token expiry
        if refresh_token_expiry_days < 1 || refresh_token_expiry_days > 365 {
            return Err(ConfigError {
                message: "REFRESH_TOKEN_EXPIRY_DAYS should be between 1 and 365 days".to_string(),
            });
        }

        // WebSocket
        let ws_url = env::var("WS_URL")
            .map_err(|_| ConfigError { message: "WS_URL not set".to_string() })?;

        // Frontend URL
        let frontend_url = env::var("FRONTEND_URL")
            .map_err(|_| ConfigError { message: "FRONTEND_URL not set".to_string() })?;

        // Email
        let email_provider = env::var("EMAIL_PROVIDER")
            .unwrap_or_else(|_| "sendgrid".to_string());
        
        let email_api_key = env::var("EMAIL_API_KEY")
            .map_err(|_| ConfigError { message: "EMAIL_API_KEY not set".to_string() })?;
        
        let email_from = env::var("EMAIL_FROM")
            .map_err(|_| ConfigError { message: "EMAIL_FROM not set".to_string() })?;

        let email_from_name = env::var("EMAIL_FROM_NAME")
            .unwrap_or_else(|_| "Rungo".to_string());

        let app_name = env::var("APP_NAME")
            .unwrap_or_else(|_| "Rungo".to_string());

        // SMS
        let sms_provider = env::var("SMS_PROVIDER")
            .unwrap_or_else(|_| "twilio".to_string());
        
        let sms_account_sid = env::var("SMS_ACCOUNT_SID")
            .map_err(|_| ConfigError { message: "SMS_ACCOUNT_SID not set".to_string() })?;
        
        let sms_auth_token = env::var("SMS_AUTH_TOKEN")
            .map_err(|_| ConfigError { message: "SMS_AUTH_TOKEN not set".to_string() })?;
        
        let sms_from_number = env::var("SMS_FROM_NUMBER")
            .map_err(|_| ConfigError { message: "SMS_FROM_NUMBER not set".to_string() })?;

        // S3 / Contabo
        let s3_bucket = env::var("S3_BUCKET")
            .unwrap_or_else(|_| "Rungo-media".to_string());
        
        let s3_region = env::var("S3_REGION")
            .unwrap_or_else(|_| "eu2".to_string());
        
        let s3_endpoint_url = env::var("S3_ENDPOINT_URL").ok();
        let s3_access_key = env::var("S3_ACCESS_KEY").ok();
        let s3_secret_key = env::var("S3_SECRET_KEY").ok();

        let s3_force_path_style = env::var("S3_FORCE_PATH_STYLE")
            .map(|v| v == "true" || v == "1")
            .unwrap_or(true);

        let s3_presign_ttl_secs = env::var("S3_PRESIGN_TTL_SECS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(3600);

        // Diagnostic logging (safely)
        println!("S3 Configuration Loaded:");
        println!("  Bucket:   {}", s3_bucket);
        println!("  Region:   {}", s3_region);
        println!("  Endpoint: {:?}", s3_endpoint_url);
        println!("  Access Key: {}", if s3_access_key.as_ref().map(|s| !s.is_empty()).unwrap_or(false) { "PRESENT" } else { "MISSING" });
        println!("  Secret Key: {}", if s3_secret_key.as_ref().map(|s| !s.is_empty()).unwrap_or(false) { "PRESENT" } else { "MISSING" });
        println!("  Force Path Style: {}", s3_force_path_style);

        // List all matching env vars for debugging
        println!("Found environment variables starting with S3_:");
        for (key, _) in std::env::vars() {
            if key.starts_with("S3_") {
                print!("  {}; ", key);
            }
        }
        println!();

        // CORS: Parse allowed origins from comma-separated list
        // Remove hardcoded localhost entries - must come from environment
        let allowed_origins_str = env::var("ALLOWED_ORIGINS")
            .unwrap_or_else(|_| std::env::var("FRONTEND_URL").unwrap_or_default());

        let allowed_origins: Vec<String> = allowed_origins_str
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        if allowed_origins.is_empty() {
            return Err(ConfigError {
                message: "ALLOWED_ORIGINS must not be empty. Set ALLOWED_ORIGINS or FRONTEND_URL".to_string(),
            });
        }

        Ok(Self {
            db_uri,
            db_name,
            server_ip,
            server_port,
            jwt_secret,
            jwt_expiry_minutes,
            refresh_token_expiry_days,
            ws_url,
            frontend_url,
            email_provider,
            email_api_key,
            email_from,
            email_from_name,
            app_name,
            sms_provider,
            sms_account_sid,
            sms_auth_token,
            sms_from_number,
            s3_bucket,
            s3_region,
            s3_endpoint_url,
            s3_access_key,
            s3_secret_key,
            s3_force_path_style,
            s3_presign_ttl_secs,
            allowed_origins,
        })
    }

    /// Build an `S3Config` from the loaded app config
    pub fn s3_config(&self) -> videos::config::S3Config {
        videos::config::S3Config {
            bucket:           self.s3_bucket.clone(),
            region:           self.s3_region.clone(),
            endpoint_url:     self.s3_endpoint_url.clone(),
            force_path_style: self.s3_force_path_style,
            access_key:       self.s3_access_key.clone(),
            secret_key:       self.s3_secret_key.clone(),
            presign_ttl_secs: self.s3_presign_ttl_secs,
        }
    }
}