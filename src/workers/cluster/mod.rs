mod create;
mod delete;
mod update;

use loco_rs::Error;
use serde::{Deserialize, Serialize};

use crate::models::cluster::{ClusterError, Model, SoftwareVersion};

pub(crate) use create::CreateCluster;
pub(crate) use delete::DeleteCluster;
pub(crate) use update::UpdateCluster;

#[derive(Deserialize, Serialize)]
pub(crate) struct ClusterJobArgs {
    cluster_id: String,
    software_version: Option<SoftwareVersion>,
    node_memory_in_gbs: Option<i32>,
    node_count: Option<i32>,
    shard_count: Option<i32>,
}

impl From<&Model> for ClusterJobArgs {
    fn from(model: &Model) -> Self {
        Self {
            cluster_id: model.cluster_id.clone(),
            software_version: Some(model.software_version),
            node_memory_in_gbs: Some(model.node_memory_in_gbs),
            node_count: Some(model.node_count),
            shard_count: Some(model.shard_count),
        }
    }
}

fn job_error(error: ClusterError) -> Error {
    Error::string(&format!("Cluster job failed: {error:?}"))
}
