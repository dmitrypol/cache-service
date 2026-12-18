mod clients;
mod controllers;
mod migration;
mod models;
mod openapi;
mod tasks;
mod ui;
mod views;
mod workers;

use async_trait::async_trait;
use axum::Router;
use loco_rs::{
    Error, Result,
    app::{AppContext, Hooks},
    bgworker::Queue,
    boot::{BootResult, StartMode, create_app},
    config::{Config, WorkerMode},
    controller::AppRoutes,
    environment::Environment,
    task::Tasks,
};

pub use migration::Migrator;
pub use tasks::clean_garbage_at;

pub struct App;

#[async_trait]
impl Hooks for App {
    fn app_name() -> &'static str {
        env!("CARGO_PKG_NAME")
    }

    async fn boot(mode: StartMode, env: &Environment, config: Config) -> Result<BootResult> {
        create_app::<Self, Migrator>(mode, env, config).await
    }

    fn routes(_: &AppContext) -> AppRoutes {
        AppRoutes::empty()
    }

    async fn before_routes(_: &AppContext) -> Result<Router<AppContext>> {
        Ok(Router::new()
            .nest("/api", controllers::cluster::public_routes())
            .nest("/internal-api", controllers::cluster::internal_routes()))
    }

    async fn after_routes(router: Router, ctx: &AppContext) -> Result<Router> {
        ui::mount(router, ctx).await
    }

    async fn after_context(ctx: AppContext) -> Result<AppContext> {
        // Loco 0.16 can return success without enqueueing if the provider is missing.
        if ctx.config.workers.mode == WorkerMode::BackgroundQueue && ctx.queue_provider.is_none() {
            return Err(Error::string(
                "BackgroundQueue requires a Loco queue provider",
            ));
        }
        Ok(ctx)
    }

    async fn connect_workers(ctx: &AppContext, queue: &Queue) -> Result<()> {
        workers::register(ctx, queue).await
    }

    async fn truncate(_: &AppContext) -> Result<()> {
        Err(loco_rs::Error::string("Database truncation is unavailable"))
    }

    async fn seed(_: &AppContext, _: &std::path::Path) -> Result<()> {
        Err(loco_rs::Error::string("Seed data is unavailable"))
    }

    fn register_tasks(registry: &mut Tasks) {
        tasks::register(registry);
    }
}
