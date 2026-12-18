//! Local placeholder for compute operations.

use crate::models::cluster::SoftwareVersion;

pub(crate) fn provision_nodes() {}

pub(crate) fn resize_memory(_node_memory_in_gbs: i32) {}

pub(crate) fn resize_nodes(_node_count: i32) {}

pub(crate) fn resize_shards(_shard_count: i32) {}

pub(crate) fn upgrade_version(_software_version: SoftwareVersion) {}

pub(crate) fn delete_nodes() {}
