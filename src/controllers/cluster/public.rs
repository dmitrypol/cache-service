use axum::{
    Json, Router,
    extract::{Path, State, rejection::JsonRejection},
    http::StatusCode,
    routing::get,
};
use loco_rs::{app::AppContext, bgworker::BackgroundWorker};

use super::{ApiResult, get_cluster, list_clusters};
use crate::models::cluster::{self, CreateCluster, UpdateCluster};
use crate::views::cluster::{Cluster, ClusterSummary};
use crate::workers::cluster::{
    ClusterJobArgs, CreateCluster as CreateClusterJob, DeleteCluster as DeleteClusterJob,
    UpdateCluster as UpdateClusterJob,
};

pub(crate) fn routes() -> Router<AppContext> {
    Router::new()
        .route("/clusters", get(list).post(create))
        .route(
            "/clusters/{cluster_id}",
            get(read).patch(update).delete(delete),
        )
}

async fn list(State(ctx): State<AppContext>) -> ApiResult<Json<Vec<ClusterSummary>>> {
    list_clusters(&ctx).await
}

async fn read(State(ctx): State<AppContext>, Path(id): Path<String>) -> ApiResult<Json<Cluster>> {
    get_cluster(&ctx, &id).await
}

async fn create(
    State(ctx): State<AppContext>,
    input: Result<Json<CreateCluster>, JsonRejection>,
) -> ApiResult<(StatusCode, Json<Cluster>)> {
    let model = cluster::create(&ctx.db, input?.0).await?;
    CreateClusterJob::perform_later(&ctx, ClusterJobArgs::from(&model)).await?;
    Ok((StatusCode::CREATED, Json(model.into())))
}

async fn update(
    State(ctx): State<AppContext>,
    Path(id): Path<String>,
    input: Result<Json<UpdateCluster>, JsonRejection>,
) -> ApiResult<Json<Cluster>> {
    let (new_model, previous_model) = cluster::update(&ctx.db, &id, input?.0).await?;
    if let Some(previous_model) = previous_model {
        UpdateClusterJob::perform_later(&ctx, ClusterJobArgs::from(&previous_model)).await?;
    }
    Ok(Json(new_model.into()))
}

async fn delete(State(ctx): State<AppContext>, Path(id): Path<String>) -> ApiResult<StatusCode> {
    let model = cluster::delete(&ctx.db, &id).await?;
    DeleteClusterJob::perform_later(&ctx, ClusterJobArgs::from(&model)).await?;
    Ok(StatusCode::NO_CONTENT)
}
