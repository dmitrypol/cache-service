use std::sync::Arc;

use axum::{
    Extension, Router,
    extract::{Request, rejection::FormRejection},
    http::{Method, StatusCode, Uri, header},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::get,
};
use loco_rs::app::AppContext;
use serde_json::{Value, json};
use tera::{Context, Tera};

use super::ApiError;

pub(super) type ConsoleResult<T> = Result<T, ConsoleError>;

pub(super) struct ConsoleError {
    status: StatusCode,
    message: String,
}

impl ConsoleError {
    fn new(status: StatusCode, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
        }
    }
}

impl<State> From<ApiError<State>> for ConsoleError {
    fn from(ApiError(status, body): ApiError<State>) -> Self {
        Self::new(status, body.message)
    }
}

impl From<FormRejection> for ConsoleError {
    fn from(error: FormRejection) -> Self {
        Self::new(StatusCode::BAD_REQUEST, error.body_text())
    }
}

impl From<tera::Error> for ConsoleError {
    fn from(_: tera::Error) -> Self {
        ApiError::<()>::internal().into()
    }
}

impl IntoResponse for ConsoleError {
    fn into_response(self) -> Response {
        let data = json!({ "status": self.status.as_u16(), "message": self.message });
        let html =
            render_error_page(data).unwrap_or_else(|_| "Request could not be completed.".into());
        (self.status, Html(html)).into_response()
    }
}

#[derive(Clone, Copy)]
pub(super) enum Console {
    Public,
    Internal,
}

impl Console {
    pub(super) fn path(self, resource: &str) -> String {
        format!("{}{resource}", self.prefix())
    }

    pub(super) fn prefix(self) -> &'static str {
        match self {
            Self::Public => "/console",
            Self::Internal => "/internal-console",
        }
    }
}

pub(super) fn mount(
    public: Router<AppContext>,
    internal: Router<AppContext>,
) -> loco_rs::Result<Router<AppContext>> {
    let templates = Arc::new(Tera::new("assets/views/**/*.html")?);
    Ok(Router::new()
        .nest(
            Console::Public.prefix(),
            mount_pages(public, Console::Public),
        )
        .nest(
            Console::Internal.prefix(),
            mount_pages(internal, Console::Internal),
        )
        .layer(Extension(templates)))
}

pub(super) fn render_page(templates: &Tera, name: &str, data: Value) -> ConsoleResult<Response> {
    let context = Context::from_serialize(data)?;
    let html = templates.render(name, &context)?;
    Ok(Html(html).into_response())
}

fn mount_pages(router: Router<AppContext>, console: Console) -> Router<AppContext> {
    router
        .route("/", get(landing_page))
        .route_layer(middleware::from_fn(check_form_origin))
        .layer(Extension(console))
}

async fn landing_page(
    Extension(console): Extension<Console>,
    Extension(templates): Extension<Arc<Tera>>,
) -> ConsoleResult<Response> {
    let data = json!({
        "console_url": console.prefix(),
        "internal": matches!(console, Console::Internal),
    });
    render_page(&templates, "console_home.html", data)
}

fn render_error_page(data: Value) -> tera::Result<String> {
    let mut templates = Tera::default();
    templates.add_raw_templates([
        (
            "console.html",
            include_str!("../../assets/views/console.html"),
        ),
        (
            "console_error.html",
            include_str!("../../assets/views/console_error.html"),
        ),
    ])?;
    let context = Context::from_serialize(data)?;
    templates.render("console_error.html", &context)
}

async fn check_form_origin(request: Request, next: Next) -> Response {
    if request.method() == Method::POST {
        let headers = request.headers();
        let cross_site = headers
            .get("sec-fetch-site")
            .is_some_and(|site| site != "same-origin");
        let other_origin = headers.get(header::ORIGIN).is_some_and(|origin| {
            let authority = origin
                .to_str()
                .ok()
                .and_then(|origin| origin.parse::<Uri>().ok())
                .and_then(|uri| uri.authority().map(ToString::to_string));
            authority.as_deref()
                != headers
                    .get(header::HOST)
                    .and_then(|host| host.to_str().ok())
                || authority.is_none()
        });
        if cross_site || other_origin {
            return ConsoleError::new(StatusCode::FORBIDDEN, "Submit this form from the console.")
                .into_response();
        }
    }
    next.run(request).await
}
