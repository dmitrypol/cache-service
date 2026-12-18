use async_trait::async_trait;
use loco_rs::{Result, app::AppContext, bgworker::BackgroundWorker};

use crate::clients::{cache, compute, monitoring, network};
use crate::models::cluster::{self, Event};

use super::{ClusterJobArgs, job_error};

pub(crate) struct CreateCluster(AppContext);

#[async_trait]
impl BackgroundWorker<ClusterJobArgs> for CreateCluster {
    fn build(ctx: &AppContext) -> Self {
        Self(ctx.clone())
    }

    async fn perform(&self, args: ClusterJobArgs) -> Result<()> {
        Self::provision_nsg();
        Self::provision_nodes();
        Self::configure_cache();
        Self::setup_replication();
        Self::setup_monitoring();
        Self::verify_cluster();
        cluster::complete(&self.0.db, &args.cluster_id, &Event::CreateSucceeded)
            .await
            .map_err(job_error)
    }
}

impl CreateCluster {
    fn provision_nsg() {
        network::provision_nsg();
    }

    fn provision_nodes() {
        compute::provision_nodes();
    }

    fn configure_cache() {
        cache::configure_cache();
    }

    fn setup_replication() {
        cache::setup_replication();
    }

    fn setup_monitoring() {
        monitoring::setup_monitoring();
    }

    fn verify_cluster() {
        cache::verify_cluster();
    }
}
