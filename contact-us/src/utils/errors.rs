use serde::{Deserialize, Serialize};

pub type ContactResult<T> = Result<T, ContactError>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContactError {
    pub code: ContactErrorCode,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ContactErrorCode {
    InternalError,
    InvalidRequest,
}

impl ContactError {
    pub fn new(code: ContactErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    pub fn internal_error(msg: &str) -> Self {
        Self::new(ContactErrorCode::InternalError, msg)
    }

    pub fn invalid_request(msg: &str) -> Self {
        Self::new(ContactErrorCode::InvalidRequest, msg)
    }

    pub fn to_response<T>(&self) -> utils::response::ApiResponse<T> {
        let api_error = utils::response::ApiError {
            code: format!("{:?}", self.code).to_uppercase(),
            details: None,
        };

        utils::response::ApiResponse::error(&self.message, Some(api_error))
    }
}

impl std::fmt::Display for ContactError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}: {}", self.code, self.message)
    }
}

impl std::error::Error for ContactError {}

impl actix_web::ResponseError for ContactError {
    fn error_response(&self) -> actix_web::HttpResponse {
        actix_web::HttpResponse::build(self.status_code()).json(self.to_response::<()>())
    }

    fn status_code(&self) -> actix_web::http::StatusCode {
        match self.code {
            ContactErrorCode::InternalError => actix_web::http::StatusCode::INTERNAL_SERVER_ERROR,
            ContactErrorCode::InvalidRequest => actix_web::http::StatusCode::BAD_REQUEST,
        }
    }
}
