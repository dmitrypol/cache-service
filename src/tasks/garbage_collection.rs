//! Scheduled cleanup of soft-deleted resources.

use async_trait::async_trait;
use chrono::{DateTime, TimeDelta, Utc};
use loco_rs::{
    Error, Result,
    app::AppContext,
    task::{Task, TaskInfo, Vars},
};
use serde::Deserialize;

use crate::models::cluster;

pub(super) struct GarbageCollection;

#[async_trait]
impl Task for GarbageCollection {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "garbage_collection".into(),
            detail: "Purge expired resources".into(),
        }
    }

    async fn run(&self, ctx: &AppContext, _: &Vars) -> Result<()> {
        clean_garbage_at(ctx, Utc::now()).await?;
        Ok(())
    }
}

#[derive(Deserialize)]
struct Retention {
    retention_seconds: i64,
}

#[derive(Deserialize)]
struct Settings {
    garbage_collection: Retention,
}

pub async fn clean_garbage_at(ctx: &AppContext, now: DateTime<Utc>) -> Result<u64> {
    let config = ctx
        .config
        .settings
        .clone()
        .ok_or_else(|| Error::string("Missing settings"))?;
    let settings: Settings =
        serde_json::from_value(config).map_err(|error| Error::string(&error.to_string()))?;
    let seconds = settings.garbage_collection.retention_seconds;
    if seconds < 0 {
        return Err(Error::string("retention_seconds must be nonnegative"));
    }
    let cutoff = TimeDelta::try_seconds(seconds)
        .and_then(|retention| now.checked_sub_signed(retention))
        .ok_or_else(|| Error::string("retention_seconds is out of range"))?;
    Ok(cluster::purge_soft_deleted(&ctx.db, cutoff.timestamp_millis()).await?)
}
