//! Compose the public and internal OpenAPI documents from resource descriptions.

mod cluster;

use utoipa::{OpenApi, openapi};

pub(crate) fn public_spec() -> openapi::OpenApi {
    cluster::PublicCluster::openapi()
}

pub(crate) fn internal_spec() -> openapi::OpenApi {
    cluster::InternalCluster::openapi()
}
