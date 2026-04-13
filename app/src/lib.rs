//! # Rungo API - Main Application Crate
//!
//! This is the root crate that orchestrates all microservices and manages the HTTP server.
//!
//! ## Architecture
//!
//! The application is built on a modular microservice architecture:
//!
//! - **auth**: User authentication, JWT tokens, password management
//! - **listings**: Property listings and viewing functionality
//! - **agencies**: Agency management and team members
//! - **videos**: Video upload and storage management
//! - **payments**: Payment processing and billing
//! - **contact-us**: Contact form submissions
//! - **profile**: User profile management
//! - **messaging**: Notifications and messaging
//! - **analytics**: Data analytics and reporting
//! - **advertisement**: Ad management
//! - **middleware**: Shared cross-cutting concerns
//! - **database**: MongoDB connection and configuration
//! - **utils**: Shared utilities (email, SMS, validation, hashing, encryption)
//!
//! ## Configuration
//!
//! Configuration is loaded from environment variables. Required variables:
//!
//! ```txt
//! # Database
//! DB_URI=mongodb://localhost:27017
//! DB_NAME=Rungo
//!
//! # Server
//! SERVER_IP=0.0.0.0
//! SERVER_PORT=8000
//!
//! # JWT (must be ≥ 32 bytes for HS256 security)
//! JWT_SECRET=<your-32-byte-secret>  # Generate with: openssl rand -base64 32
//! JWT_EXPIRY_MINUTES=60
//! REFRESH_TOKEN_EXPIRY_DAYS=7
//!
//! # CORS
//! FRONTEND_URL=https://example.com
//! ALLOWED_ORIGINS=https://example.com,https://app.example.com
//!
//! # Email
//! EMAIL_PROVIDER=sendgrid
//! EMAIL_API_KEY=<sendgrid-api-key>
//! EMAIL_FROM=noreply@example.com
//! EMAIL_FROM_NAME=Rungo
//!
//! # SMS
//! SMS_ACCOUNT_SID=<twilio-sid>
//! SMS_AUTH_TOKEN=<twilio-token>
//! SMS_FROM_NUMBER=+1234567890
//!
//! # S3/Object Storage
//! S3_ENDPOINT_URL=https://eu2.contabostorage.com
//! S3_ACCESS_KEY=<access-key>
//! S3_SECRET_KEY=<secret-key>
//! S3_BUCKET=Rungo-media
//! S3_REGION=eu2
//! ```
//!
//! ## Security Features
//!
//! - **JWT Authentication**: Secure token-based API authentication
//! - **Password Hashing**: Argon2 password hashing with bcrypt fallback
//! - **Rate Limiting**: Built-in rate limiting on sensitive endpoints
//! - **Security Headers**: HSTS, CSP, X-Frame-Options, X-Content-Type-Options
//! - **CORS Protection**: Configurable origin-based CORS
//! - **Input Validation**: Comprehensive input validation and sanitization
//! - **Error Handling**: Secure error messages without sensitive information leaks
//! - **Session Management**: Token revocation and session expiry
//!
//! ## Running the Server
//!
//! ```bash
//! cargo run --release
//! ```
//!
//! The API will be available at `http://localhost:8000`
//!
//! ## API Endpoints
//!
//! - **Health Check**: `GET /health`
//! - **Auth**: `/auth/signup`, `/auth/signin`, `/auth/refresh-token`
//! - **Listings**: `/listings/create`, `/listings/list`, `/listings/:id`
//! - **Agencies**: `/agencies/create`, `/agencies/list`, `/agencies/:id`
//! - **Videos**: `/videos/upload`, `/videos/:id`
//! - **Profile**: `/profile/me`, `/profile/update`
//! - **Messaging**: `/messaging/notifications`
//!
//! ## Production Deployment
//!
//! Before deploying to production:
//!
//! 1. **Enable HTTPS**: Configure reverse proxy (nginx/caddy) with TLS certificates
//! 2. **Set Strong JWT Secret**: Use `openssl rand -base64 32` to generate
//! 3. **Configure Rate Limiting**: Adjust limits in code for your scale
//! 4. **Enable Logging**: Configure structured logging collection (ELK, loki, etc.)
//! 5. **Set Up Monitoring**: Configure metrics collection and alerting
//! 6. **Database Backups**: Enable MongoDB backup and replication
//! 7. **API Documentation**: Generate OpenAPI Swagger documentation
//! 8. **Security Scanning**: Run `cargo audit` and OWASP testing
//! 9. **Load Testing**: Verify performance under expected load
//! 10. **Incident Response**: Set up monitoring and alerting

pub mod config;
pub mod constants;
pub mod routes;
pub mod state;
pub mod ws;
