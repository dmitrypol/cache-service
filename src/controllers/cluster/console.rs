use std::sync::Arc;

use axum::{
    Extension, Form, Json, Router,
    extract::{Path, State, rejection::FormRejection},
    response::{Redirect, Response},
    routing::{get, post},
};
use loco_rs::app::AppContext;
use sea_orm::Iterable;
use serde_json::{Value, json};
use tera::Tera;

use super::{
    ChangeLifecycleState, create_cluster, delete_cluster, get_cluster, list_clusters,
    update_cluster,
};
use crate::controllers::{
    ApiError,
    console::{Console, ConsoleResult, render_page},
};
use crate::models::cluster::{
    self, ClusterMode, CreateCluster, LifecycleState, SoftwareVersion, UpdateCluster,
};

const CLUSTERS_PATH: &str = "/clusters";
const CHANGE_STATE_PATH: &str = "/change-lifecycle-state";

pub(in crate::controllers) fn routes(console: Console) -> Router<AppContext> {
    let reads = Router::new()
        .route(CLUSTERS_PATH, get(list_page))
        .route("/clusters/{cluster_id}", get(cluster_page));
    match console {
        Console::Internal => reads.route(
            "/clusters/{cluster_id}/change-lifecycle-state",
            post(change_state_from_form),
        ),
        Console::Public => reads
            .route(CLUSTERS_PATH, post(create_from_form))
            .route("/clusters/new", get(new_page))
            .route(
                "/clusters/{cluster_id}/edit",
                get(edit_page).post(update_from_form),
            )
            .route("/clusters/{cluster_id}/delete", post(delete_from_form)),
    }
}

async fn list_page(
    State(ctx): State<AppContext>,
    Extension(console): Extension<Console>,
    Extension(templates): Extension<Arc<Tera>>,
) -> ConsoleResult<Response> {
    let Json(clusters) = list_clusters(&ctx).await?;
    let data = json!({
        "clusters": clusters,
        "console_url": console.prefix(),
        "clusters_url": console.path(CLUSTERS_PATH),
        "internal": matches!(console, Console::Internal),
    });
    render_page(&templates, "clusters/list.html", data)
}

async fn cluster_page(
    State(ctx): State<AppContext>,
    Extension(console): Extension<Console>,
    Extension(templates): Extension<Arc<Tera>>,
    Path(id): Path<String>,
) -> ConsoleResult<Response> {
    let Json(cluster) = get_cluster(&ctx, &id).await?;
    let internal = matches!(console, Console::Internal);
    let mut data = json!({
        "cluster": cluster,
        "console_url": console.prefix(),
        "clusters_url": console.path(CLUSTERS_PATH),
        "internal": internal,
    });
    if internal {
        let current = cluster.lifecycle_state();
        let targets: Vec<_> = LifecycleState::iter()
            .filter(|&target| current.allows(target))
            .collect();
        data["lifecycle_targets"] = json!(targets);
        data["change_state_url"] =
            json!(console.path(&format!("{CLUSTERS_PATH}/{id}{CHANGE_STATE_PATH}")));
    }
    render_page(&templates, "clusters/detail.html", data)
}

async fn new_page(Extension(templates): Extension<Arc<Tera>>) -> ConsoleResult<Response> {
    let defaults = json!({ "display_name": "", "node_memory_in_gbs": 16, "node_count": 1,
        "shard_count": 0, "cluster_mode": ClusterMode::NonSharded,
        "software_version": SoftwareVersion::Valkey92 });
    cluster_form(&templates, defaults, false)
}

async fn create_from_form(
    State(ctx): State<AppContext>,
    input: Result<Form<CreateCluster>, FormRejection>,
) -> ConsoleResult<Redirect> {
    let model = create_cluster(&ctx, input?.0).await?;
    Ok(cluster_redirect(&model.cluster_id))
}

async fn edit_page(
    State(ctx): State<AppContext>,
    Extension(templates): Extension<Arc<Tera>>,
    Path(id): Path<String>,
) -> ConsoleResult<Response> {
    let Json(cluster) = get_cluster(&ctx, &id).await?;
    let values = serde_json::to_value(cluster).map_err(|_| ApiError::<()>::internal())?;
    cluster_form(&templates, values, true)
}

async fn update_from_form(
    State(ctx): State<AppContext>,
    Path(id): Path<String>,
    input: Result<Form<UpdateCluster>, FormRejection>,
) -> ConsoleResult<Redirect> {
    let model = update_cluster(&ctx, &id, input?.0).await?;
    Ok(cluster_redirect(&model.cluster_id))
}

async fn delete_from_form(
    State(ctx): State<AppContext>,
    Path(id): Path<String>,
) -> ConsoleResult<Redirect> {
    delete_cluster(&ctx, &id).await?;
    Ok(Redirect::to(&Console::Public.path(CLUSTERS_PATH)))
}

async fn change_state_from_form(
    State(ctx): State<AppContext>,
    Path(id): Path<String>,
    input: Result<Form<ChangeLifecycleState>, FormRejection>,
) -> ConsoleResult<Redirect> {
    cluster::change_lifecycle_state(&ctx.db, &id, input?.0.lifecycle_state)
        .await
        .map_err(ApiError::from)?;
    Ok(Redirect::to(
        &Console::Internal.path(&format!("{CLUSTERS_PATH}/{id}")),
    ))
}

fn cluster_form(templates: &Tera, values: Value, editing: bool) -> ConsoleResult<Response> {
    let versions: Vec<_> = SoftwareVersion::iter().collect();
    let modes: Vec<_> = ClusterMode::iter().collect();
    let data = json!({
        "cluster": values,
        "editing": editing,
        "clusters_url": Console::Public.path(CLUSTERS_PATH),
        "versions": versions,
        "modes": modes,
    });
    render_page(templates, "clusters/form.html", data)
}

fn cluster_redirect(id: &str) -> Redirect {
    Redirect::to(&Console::Public.path(&format!("{CLUSTERS_PATH}/{id}")))
}
