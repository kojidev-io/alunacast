//! What can go wrong, in business terms. `api/error.rs` turns these into HTTP.

#[derive(Debug)]
pub enum ServiceError {
    // These carry a message code; the frontend translates it (web/src/i18n).
    Invalid(String),
    Unauthorized(String),
    Conflict(String),
    Forbidden(String),
    TooMany(String),
    NotFound,
    OutOfSpace(String),
    /// Details are only logged.
    Internal(anyhow::Error),
}

pub type ServiceResult<T> = Result<T, ServiceError>;

impl ServiceError {
    pub fn invalid(msg: impl Into<String>) -> Self {
        Self::Invalid(msg.into())
    }
    pub fn unauthorized(msg: impl Into<String>) -> Self {
        Self::Unauthorized(msg.into())
    }
    pub fn conflict(msg: impl Into<String>) -> Self {
        Self::Conflict(msg.into())
    }
    pub fn forbidden(msg: impl Into<String>) -> Self {
        Self::Forbidden(msg.into())
    }
    pub fn too_many(msg: impl Into<String>) -> Self {
        Self::TooMany(msg.into())
    }
    pub fn out_of_space(msg: impl Into<String>) -> Self {
        Self::OutOfSpace(msg.into())
    }
}

// Lets `?` work on database, I/O and other unexpected errors.
impl<E: Into<anyhow::Error>> From<E> for ServiceError {
    fn from(e: E) -> Self {
        Self::Internal(e.into())
    }
}
