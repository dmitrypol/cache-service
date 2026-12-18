use std::future::Future;

use async_trait::async_trait;
use cache_service::App;
use loco_rs::{
    Result, TestServer,
    app::{AppContext, Hooks},
    bgworker::Queue,
    boot::{BootResult, StartMode},
    config::{Config, QueueConfig},
    environment::Environment,
    testing::prelude::request,
};
use serde_json::{Value, json};

tokio::task_local! {
    static DATABASE_URL: String;
}

struct TestApp;

#[async_trait]
impl Hooks for TestApp {
    fn app_name() -> &'static str {
        App::app_name()
    }

    async fn load_config(_: &Environment) -> Result<Config> {
        let mut config = App::load_config(&Environment::Development).await?;
        let uri = DATABASE_URL.with(Clone::clone);
        config.database.uri = uri.clone();
        if let Some(QueueConfig::Sqlite(queue)) = &mut config.queue {
            queue.uri = uri;
        }
        config.logger.enable = false;
        Ok(config)
    }

    fn routes(ctx: &AppContext) -> loco_rs::controller::AppRoutes {
        App::routes(ctx)
    }

    async fn connect_workers(ctx: &AppContext, queue: &Queue) -> Result<()> {
        App::connect_workers(ctx, queue).await
    }

    fn register_tasks(tasks: &mut loco_rs::task::Tasks) {
        App::register_tasks(tasks);
    }

    async fn truncate(ctx: &AppContext) -> Result<()> {
        App::truncate(ctx).await
    }

    async fn seed(ctx: &AppContext, path: &std::path::Path) -> Result<()> {
        App::seed(ctx, path).await
    }

    async fn boot(mode: StartMode, env: &Environment, config: Config) -> Result<BootResult> {
        let boot = App::boot(mode, env, config).await?;
        let ctx = &boot.app_context;
        let queue = ctx.queue_provider.as_ref().expect("SQLite queue");
        App::connect_workers(ctx, queue).await?;
        Ok(boot)
    }
}

pub(super) fn create_body() -> Value {
    json!({
        "display_name": "sessions",
        "software_version": "Valkey 8.1",
        "node_memory_in_gbs": 16,
        "cluster_mode": "sharded",
        "node_count": 2,
        "shard_count": 3
    })
}

pub(super) async fn with_test_app<F, Fut>(test: F)
where
    F: FnOnce(TestServer, AppContext) -> Fut,
    Fut: Future<Output = ()>,
{
    let dir = tempfile::tempdir().expect("temporary database directory");
    let path = dir.path().join("demo.sqlite");
    let url = format!("sqlite://{}?mode=rwc", path.display());
    DATABASE_URL
        .scope(url, request::<TestApp, _, _>(test))
        .await;
}

pub(super) async fn run_job(ctx: &AppContext, name: &str, cluster_id: &str) {
    let Some(Queue::Sqlite(pool, registry, _, _)) = ctx.queue_provider.as_deref() else {
        panic!("expected SQLite queue");
    };
    let (id, data): (String, String) = sqlx::query_as(
        "SELECT id, task_data FROM sqlt_loco_queue
         WHERE name = ? AND json_extract(task_data, '$.cluster_id') = ? ORDER BY id DESC LIMIT 1",
    )
    .bind(name)
    .bind(cluster_id)
    .fetch_one(pool)
    .await
    .unwrap();
    let registry = registry.lock().await;
    let handler = registry.handlers().get(name).unwrap();
    handler(id, serde_json::from_str(&data).unwrap())
        .await
        .unwrap();
}
