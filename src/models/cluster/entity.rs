use sea_orm::entity::prelude::*;
use validator::Validate;

use super::lifecycle::LifecycleState;
use super::validation::{ClusterMode, SoftwareVersion, validate_name, validate_shards};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Validate)]
#[sea_orm(table_name = "clusters")]
#[validate(schema(function = "validate_shards"))]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub cluster_id: String,
    #[validate(custom(function = "validate_name"))]
    pub display_name: String,
    pub software_version: SoftwareVersion,
    pub cluster_mode: ClusterMode,
    #[validate(range(min = 2, max = 500))]
    pub node_memory_in_gbs: i32,
    #[validate(range(min = 1, max = 5))]
    pub node_count: i32,
    pub shard_count: i32,
    pub lifecycle_state: LifecycleState,
    pub lifecycle_details: Option<String>,
    pub time_created: i64,
    pub time_updated: i64,
}

#[derive(Clone, Copy, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
