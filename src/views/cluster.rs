use chrono::{DateTime, SecondsFormat};
use serde::Serialize;
use utoipa::ToSchema;

use crate::models::cluster::{ClusterMode, LifecycleState, Model, SoftwareVersion};

#[derive(Debug, Serialize, ToSchema)]
pub(crate) struct ClusterSummary {
    cluster_id: String,
    display_name: String,
    lifecycle_state: LifecycleState,
    software_version: SoftwareVersion,
    cluster_mode: ClusterMode,
    node_count: i32,
    shard_count: i32,
    node_memory_in_gbs: i32,
}

impl From<&Model> for ClusterSummary {
    fn from(model: &Model) -> Self {
        Self {
            cluster_id: model.cluster_id.clone(),
            display_name: model.display_name.clone(),
            lifecycle_state: model.lifecycle_state,
            software_version: model.software_version,
            cluster_mode: model.cluster_mode,
            node_count: model.node_count,
            shard_count: model.shard_count,
            node_memory_in_gbs: model.node_memory_in_gbs,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub(crate) struct Cluster {
    #[serde(flatten)]
    summary: ClusterSummary,
    #[serde(skip_serializing_if = "Option::is_none")]
    lifecycle_details: Option<String>,
    #[schema(value_type = String, format = DateTime)]
    time_created: String,
    #[schema(value_type = String, format = DateTime)]
    time_updated: String,
}

impl Cluster {
    pub(crate) fn lifecycle_state(&self) -> LifecycleState {
        self.summary.lifecycle_state
    }
}

impl From<Model> for Cluster {
    fn from(model: Model) -> Self {
        Self {
            summary: ClusterSummary::from(&model),
            lifecycle_details: model.lifecycle_details,
            time_created: timestamp(model.time_created),
            time_updated: timestamp(model.time_updated),
        }
    }
}

fn timestamp(milliseconds: i64) -> String {
    DateTime::from_timestamp_millis(milliseconds)
        .expect("stored timestamp must be representable")
        .to_rfc3339_opts(SecondsFormat::Millis, true)
}
