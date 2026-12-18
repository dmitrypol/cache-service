use async_trait::async_trait;
use loco_rs::{Result, app::AppContext, bgworker::BackgroundWorker};

use crate::clients::{compute, monitoring, network};
use crate::models::cluster::{self, Event};

use super::{ClusterJobArgs, job_error};

pub(crate) struct DeleteCluster(AppContext);

#[async_trait]
impl BackgroundWorker<ClusterJobArgs> for DeleteCluster {
    fn build(ctx: &AppContext) -> Self {
        Self(ctx.clone())
    }

    async fn perform(&self, args: ClusterJobArgs) -> Result<()> {
        Self::remove_monitoring();
        Self::delete_nodes();
        Self::delete_nsg();
        cluster::complete(&self.0.db, &args.cluster_id, &Event::DeleteSucceeded)
            .await
            .map_err(job_error)
    }
}

impl DeleteCluster {
    fn remove_monitoring() {
        monitoring::remove_monitoring();
    }

    fn delete_nodes() {
        compute::delete_nodes();
    }

    fn delete_nsg() {
        network::delete_nsg();
    }
}
