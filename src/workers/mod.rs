pub(crate) mod cluster;

use loco_rs::{
    Result,
    app::AppContext,
    bgworker::{BackgroundWorker, Queue},
};

use cluster::{CreateCluster, DeleteCluster, UpdateCluster};

pub(crate) async fn register(ctx: &AppContext, queue: &Queue) -> Result<()> {
    queue.register(CreateCluster::build(ctx)).await?;
    queue.register(UpdateCluster::build(ctx)).await?;
    queue.register(DeleteCluster::build(ctx)).await
}
