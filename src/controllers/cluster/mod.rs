mod console;
mod internal;
mod public;

use axum::{Json, http::StatusCode};
use loco_rs::{app::AppContext, bgworker::BackgroundWorker};

use crate::controllers::{ApiError, ApiResult as ControllerResult};
use crate::models::cluster::{
    self, ClusterError, CreateCluster, LifecycleState, Model, UpdateCluster,
};
use crate::views::cluster::{Cluster, ClusterSummary};

use crate::workers::cluster::{
    ClusterJobArgs, CreateCluster as CreateClusterJob, DeleteCluster as DeleteClusterJob,
    UpdateCluster as UpdateClusterJob,
};

pub(super) use console::routes as console_routes;
pub(crate) use internal::{ChangeLifecycleState, routes as internal_routes};
pub(crate) use public::routes as public_routes;

type ApiResult<T> = ControllerResult<T, LifecycleState>;

impl From<ClusterError> for ApiError<LifecycleState> {
    fn from(error: ClusterError) -> Self {
        match error {
            ClusterError::Invalid(message) => Self::new(StatusCode::BAD_REQUEST, message),
            ClusterError::Missing => Self::new(StatusCode::NOT_FOUND, "Cluster not found."),
            ClusterError::Conflict(state) => Self::conflict(
                "Operation is not allowed in the current lifecycle state.",
                state,
            ),
            ClusterError::Database(error) => {
                eprintln!("Cluster persistence failed: {error}");
                Self::internal()
            }
        }
    }
}

async fn list_clusters(ctx: &AppContext) -> ApiResult<Json<Vec<ClusterSummary>>> {
    let models = cluster::list(&ctx.db).await?;
    Ok(Json(models.iter().map(ClusterSummary::from).collect()))
}

async fn get_cluster(ctx: &AppContext, id: &str) -> ApiResult<Json<Cluster>> {
    let model = cluster::get(&ctx.db, id).await?;
    Ok(Json(model.into()))
}

async fn create_cluster(ctx: &AppContext, input: CreateCluster) -> ApiResult<Model> {
    let model = cluster::create(&ctx.db, input).await?;
    CreateClusterJob::perform_later(ctx, ClusterJobArgs::from(&model)).await?;
    Ok(model)
}

async fn update_cluster(ctx: &AppContext, id: &str, input: UpdateCluster) -> ApiResult<Model> {
    let (new_model, previous_model) = cluster::update(&ctx.db, id, input).await?;
    if let Some(previous_model) = previous_model {
        UpdateClusterJob::perform_later(ctx, ClusterJobArgs::from(&previous_model)).await?;
    }
    Ok(new_model)
}

async fn delete_cluster(ctx: &AppContext, id: &str) -> ApiResult<()> {
    let model = cluster::delete(&ctx.db, id).await?;
    DeleteClusterJob::perform_later(ctx, ClusterJobArgs::from(&model)).await?;
    Ok(())
}
