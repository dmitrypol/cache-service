use async_trait::async_trait;
use loco_rs::{Result, app::AppContext, bgworker::BackgroundWorker};

use crate::clients::compute;
use crate::models::cluster::{self, ClusterError, Event, LifecycleState};

use super::{ClusterJobArgs, job_error};

pub(crate) struct UpdateCluster(AppContext);

#[async_trait]
impl BackgroundWorker<ClusterJobArgs> for UpdateCluster {
    fn build(ctx: &AppContext) -> Self {
        Self(ctx.clone())
    }

    async fn perform(&self, args: ClusterJobArgs) -> Result<()> {
        let new_model = match cluster::get(&self.0.db, &args.cluster_id).await {
            Ok(model) => model,
            Err(ClusterError::Missing) => return Ok(()),
            Err(error) => return Err(job_error(error)),
        };
        if new_model.lifecycle_state != LifecycleState::Updating {
            return Ok(());
        }
        if args
            .node_memory_in_gbs
            .is_some_and(|previous| previous != new_model.node_memory_in_gbs)
        {
            compute::resize_memory(new_model.node_memory_in_gbs);
        }
        if args
            .node_count
            .is_some_and(|previous| previous != new_model.node_count)
        {
            compute::resize_nodes(new_model.node_count);
        }
        if args
            .shard_count
            .is_some_and(|previous| previous != new_model.shard_count)
        {
            compute::resize_shards(new_model.shard_count);
        }
        if args
            .software_version
            .is_some_and(|previous| previous != new_model.software_version)
        {
            compute::upgrade_version(new_model.software_version);
        }
        cluster::complete(&self.0.db, &args.cluster_id, &Event::UpdateSucceeded)
            .await
            .map_err(job_error)
    }
}
