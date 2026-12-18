pub(crate) mod cluster;

use axum::{
    Json,
    extract::rejection::JsonRejection,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Serialize, ToSchema)]
pub(crate) struct ErrorBody<State> {
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    lifecycle_state: Option<State>,
}

pub(crate) type ApiResult<T, State = String> = Result<T, ApiError<State>>;

#[derive(Debug)]
pub(crate) struct ApiError<State>(StatusCode, ErrorBody<State>);

impl<State> From<JsonRejection> for ApiError<State> {
    fn from(error: JsonRejection) -> Self {
        Self::new(StatusCode::BAD_REQUEST, error.body_text())
    }
}

impl<State> From<loco_rs::Error> for ApiError<State> {
    fn from(_: loco_rs::Error) -> Self {
        Self::internal()
    }
}

impl<State: Serialize> IntoResponse for ApiError<State> {
    fn into_response(self) -> Response {
        (self.0, Json(self.1)).into_response()
    }
}

impl<State> ApiError<State> {
    pub(crate) fn conflict(message: impl Into<String>, state: State) -> Self {
        Self(
            StatusCode::CONFLICT,
            ErrorBody {
                message: message.into(),
                lifecycle_state: Some(state),
            },
        )
    }

    pub(crate) fn internal() -> Self {
        Self::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Request could not be completed.",
        )
    }

    pub(crate) fn new(status: StatusCode, message: impl Into<String>) -> Self {
        Self(
            status,
            ErrorBody {
                message: message.into(),
                lifecycle_state: None,
            },
        )
    }
}
