use axum::{
    Json, Router,
    extract::{Path, State, rejection::JsonRejection},
    http::StatusCode,
    routing::get,
};
use loco_rs::app::AppContext;

use super::{
    ApiResult, create_cluster, delete_cluster, get_cluster, list_clusters, update_cluster,
};
use crate::models::cluster::{CreateCluster, UpdateCluster};
use crate::views::cluster::{Cluster, ClusterSummary};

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
    let model = create_cluster(&ctx, input?.0).await?;
    Ok((StatusCode::CREATED, Json(model.into())))
}

async fn update(
    State(ctx): State<AppContext>,
    Path(id): Path<String>,
    input: Result<Json<UpdateCluster>, JsonRejection>,
) -> ApiResult<Json<Cluster>> {
    let new_model = update_cluster(&ctx, &id, input?.0).await?;
    Ok(Json(new_model.into()))
}

async fn delete(State(ctx): State<AppContext>, Path(id): Path<String>) -> ApiResult<StatusCode> {
    delete_cluster(&ctx, &id).await?;
    Ok(StatusCode::NO_CONTENT)
}
