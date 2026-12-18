//! OpenAPI descriptions for the public and internal Cluster routes.

use utoipa::OpenApi;

use crate::models::cluster::LifecycleState;

type ErrorBody = crate::controllers::ErrorBody<LifecycleState>;

#[derive(OpenApi)]
#[openapi(paths(
    cluster::create,
    cluster::list,
    cluster::read,
    cluster::update,
    cluster::delete
))]
pub(super) struct PublicCluster;

#[derive(OpenApi)]
#[openapi(paths(
    internal_cluster::list,
    internal_cluster::read,
    internal_cluster::change_state
))]
pub(super) struct InternalCluster;

mod cluster {
    use super::ErrorBody;
    use crate::models::cluster::{CreateCluster, UpdateCluster};
    use crate::views::cluster::{Cluster, ClusterSummary};

    #[allow(dead_code)]
    #[utoipa::path(post, path = "/api/clusters", request_body(
        content = CreateCluster,
        example = json!({"display_name":"cluster1","software_version":"Valkey 8.1",
            "node_memory_in_gbs":16,"cluster_mode":"sharded","node_count":2,"shard_count":3})
    ), responses(
        (status = 201, body = Cluster, description = "Cluster saved and creation queued",
            example = json!(cluster_example())),
        (status = 400, body = ErrorBody, description = "Invalid cluster settings")
    ))]
    fn create() {}

    #[allow(dead_code)]
    #[utoipa::path(get, path = "/api/clusters", responses(
        (status = 200, body = [ClusterSummary], example = json!([]))
    ))]
    fn list() {}

    #[allow(dead_code)]
    #[utoipa::path(get, path = "/api/clusters/{cluster_id}", params(("cluster_id" = String, Path)),
    responses((status = 200, body = Cluster, example = json!(cluster_example())),
        (status = 404, body = ErrorBody)))]
    fn read() {}

    #[allow(dead_code)]
    #[utoipa::path(patch, path = "/api/clusters/{cluster_id}",
    params(("cluster_id" = String, Path)),
    request_body(content = UpdateCluster, example = json!({"display_name":"cluster1-v2"})),
    responses((status = 200, body = Cluster), (status = 400, body = ErrorBody),
        (status = 404, body = ErrorBody), (status = 409, body = ErrorBody)))]
    fn update() {}

    #[allow(dead_code)]
    #[utoipa::path(delete, path = "/api/clusters/{cluster_id}",
    params(("cluster_id" = String, Path)),
    responses((status = 204, description = "Deletion queued"),
        (status = 404, body = ErrorBody), (status = 409, body = ErrorBody)))]
    fn delete() {}

    fn cluster_example() -> serde_json::Value {
        serde_json::json!({
            "cluster_id":"cl_42", "display_name":"cluster1", "software_version":"Valkey 8.1",
            "cluster_mode":"sharded", "node_memory_in_gbs":16, "node_count":2, "shard_count":3,
            "lifecycle_state":"CREATING",
            "time_created":"2026-12-18T14:30:00Z", "time_updated":"2026-12-18T14:30:00Z"
        })
    }
}

mod internal_cluster {
    use super::ErrorBody;
    use crate::controllers::cluster::ChangeLifecycleState;
    use crate::views::cluster::{Cluster, ClusterSummary};

    #[allow(dead_code)]
    #[utoipa::path(get, path = "/internal-api/clusters", responses(
        (status = 200, body = [ClusterSummary], example = json!([]))
    ))]
    fn list() {}

    #[allow(dead_code)]
    #[utoipa::path(get, path = "/internal-api/clusters/{cluster_id}",
    params(("cluster_id" = String, Path)),
    responses((status = 200, body = Cluster), (status = 404, body = ErrorBody)))]
    fn read() {}

    #[allow(dead_code)]
    #[utoipa::path(post, path = "/internal-api/clusters/{cluster_id}/actions/changeLifecycleState",
    params(("cluster_id" = String, Path)),
    request_body(content = ChangeLifecycleState, example = json!({"lifecycle_state":"ACTIVE"})),
    responses((status = 200, body = Cluster), (status = 400, body = ErrorBody),
        (status = 404, body = ErrorBody), (status = 409, body = ErrorBody)))]
    fn change_state() {}
}
