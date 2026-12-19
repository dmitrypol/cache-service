use axum::{
    Json, Router,
    extract::{Path, State, rejection::JsonRejection},
    routing::{get, post},
};
use loco_rs::app::AppContext;
use serde::Deserialize;
use utoipa::ToSchema;

use super::{ApiResult, get_cluster, list_clusters};
use crate::models::cluster::{self, LifecycleState};
use crate::views::cluster::{Cluster, ClusterSummary};

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct ChangeLifecycleState {
    pub(super) lifecycle_state: LifecycleState,
}

pub(crate) fn routes() -> Router<AppContext> {
    Router::new()
        .route("/clusters", get(list))
        .route("/clusters/{cluster_id}", get(read))
        .route(
            "/clusters/{cluster_id}/actions/changeLifecycleState",
            post(change_state),
        )
}

async fn list(State(ctx): State<AppContext>) -> ApiResult<Json<Vec<ClusterSummary>>> {
    list_clusters(&ctx).await
}

async fn read(State(ctx): State<AppContext>, Path(id): Path<String>) -> ApiResult<Json<Cluster>> {
    get_cluster(&ctx, &id).await
}

async fn change_state(
    State(ctx): State<AppContext>,
    Path(id): Path<String>,
    input: Result<Json<ChangeLifecycleState>, JsonRejection>,
) -> ApiResult<Json<Cluster>> {
    let model = cluster::change_lifecycle_state(&ctx.db, &id, input?.0.lifecycle_state).await?;
    Ok(Json(model.into()))
}
