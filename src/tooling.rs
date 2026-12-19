//! Route setup for Swagger and the SQLite viewer.

use std::{net::SocketAddr, str::FromStr};

use axum::{
    Router,
    extract::{ConnectInfo, Request},
    http::StatusCode,
    middleware::{self, Next},
    response::{IntoResponse, Response},
};
use axum_sql_viewer::SqlViewerLayer;
use loco_rs::{Error, Result, app::AppContext, environment::Environment};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use utoipa_swagger_ui::SwaggerUi;

use crate::openapi::{internal_spec, public_spec};

pub(crate) async fn mount(router: Router, ctx: &AppContext) -> Result<Router> {
    let router = router
        .merge(SwaggerUi::new("/swagger").url("/api-docs/openapi.json", public_spec()))
        .merge(
            SwaggerUi::new("/internal-swagger")
                .url("/api-docs/internal-openapi.json", internal_spec()),
        );

    if ctx.environment != Environment::Development || !local_binding(&ctx.config.server.binding) {
        return Ok(router);
    }
    let options = SqliteConnectOptions::from_str(&ctx.config.database.uri)
        .map_err(|e| Error::string(&e.to_string()))?
        .create_if_missing(false)
        .read_only(true);
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
        .map_err(|e| Error::string(&e.to_string()))?;
    let viewer = SqlViewerLayer::sqlite("/sql-viewer", pool)
        .into_router()
        .layer(middleware::from_fn(require_loopback));
    Ok(router.merge(viewer))
}

fn local_binding(binding: &str) -> bool {
    binding == "localhost"
        || binding
            .parse::<std::net::IpAddr>()
            .is_ok_and(|ip| ip.is_loopback())
}

async fn require_loopback(request: Request, next: Next) -> Response {
    let peer = request.extensions().get::<ConnectInfo<SocketAddr>>();
    if !peer.is_some_and(|info| info.0.ip().is_loopback()) {
        return StatusCode::FORBIDDEN.into_response();
    }
    next.run(request).await
}
