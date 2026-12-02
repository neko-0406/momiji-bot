use std::{
    error::Error,
    fmt::{self},
};

#[derive(Debug)]
pub enum DiscordAPIError {
    // gateway reqwest時のエラー
    GatewayRequestError(reqwest::Error),
    // リクエストで受け取ったパース失敗時のエラー
    JsonParseError(reqwest::Error),
}

impl fmt::Display for DiscordAPIError {
    fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DiscordAPIError::GatewayRequestError(err) => {
                write!(fmt, "GatewayRequestError: {}", err)
            }
            DiscordAPIError::JsonParseError(err) => {
                write!(fmt, "JsonParseError: {}", err)
            }
        }
    }
}

impl Error for DiscordAPIError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            DiscordAPIError::GatewayRequestError(err) => Some(err),
            DiscordAPIError::JsonParseError(err) => Some(err),
        }
    }
}
