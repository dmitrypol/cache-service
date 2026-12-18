use sea_orm::prelude::StringLen;
use sea_orm::{ActiveValue, DeriveActiveEnum, EnumIter, Value};
use serde::{Deserialize, Deserializer};
use utoipa::ToSchema;
use validator::ValidationError;

use super::ClusterError;
use super::entity::{ActiveModel, Model};

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct CreateCluster {
    pub display_name: String,
    pub software_version: SoftwareVersion,
    pub node_memory_in_gbs: i32,
    pub cluster_mode: ClusterMode,
    pub node_count: i32,
    #[serde(default, deserialize_with = "present")]
    pub shard_count: Option<i32>,
}

impl CreateCluster {
    pub(super) fn resolved_shard_count(&self) -> Result<i32, ClusterError> {
        match (self.cluster_mode, self.shard_count) {
            (_, Some(count)) => Ok(count),
            (ClusterMode::NonSharded, None) => Ok(0),
            (ClusterMode::Sharded, None) => Err(ClusterError::Invalid(
                "shard_count is required when cluster_mode is \"sharded\".".into(),
            )),
        }
    }
}

#[derive(Default, Deserialize, ToSchema)]
#[serde(deny_unknown_fields, default)]
pub(crate) struct UpdateCluster {
    #[serde(deserialize_with = "present")]
    pub display_name: Option<String>,
    #[serde(deserialize_with = "present")]
    pub software_version: Option<SoftwareVersion>,
    #[serde(deserialize_with = "present")]
    pub node_memory_in_gbs: Option<i32>,
    #[serde(deserialize_with = "present")]
    pub cluster_mode: Option<ClusterMode>,
    #[serde(deserialize_with = "present")]
    pub node_count: Option<i32>,
    #[serde(deserialize_with = "present")]
    pub shard_count: Option<i32>,
}

impl UpdateCluster {
    pub(super) fn into_changes(self, model: &Model) -> Result<ActiveModel, ClusterError> {
        if self
            .cluster_mode
            .is_some_and(|mode| mode != model.cluster_mode)
        {
            return Err(ClusterError::Invalid(
                "cluster_mode cannot be changed after creation.".into(),
            ));
        }

        let mut changes = ActiveModel::from(model.clone());
        set_if_supplied(&mut changes.display_name, self.display_name);
        set_if_supplied(&mut changes.software_version, self.software_version);
        set_if_supplied(&mut changes.node_memory_in_gbs, self.node_memory_in_gbs);
        set_if_supplied(&mut changes.node_count, self.node_count);
        set_if_supplied(&mut changes.shard_count, self.shard_count);
        Ok(changes)
    }
}

#[derive(
    Clone,
    Copy,
    Debug,
    Eq,
    PartialEq,
    EnumIter,
    DeriveActiveEnum,
    Deserialize,
    serde::Serialize,
    ToSchema,
)]
#[sea_orm(rs_type = "String", db_type = "String(StringLen::None)")]
pub(crate) enum SoftwareVersion {
    #[sea_orm(string_value = "Redis 7.0")]
    #[serde(rename = "Redis 7.0")]
    Redis70,
    #[sea_orm(string_value = "Valkey 7.2")]
    #[serde(rename = "Valkey 7.2")]
    Valkey72,
    #[sea_orm(string_value = "Valkey 8.1")]
    #[serde(rename = "Valkey 8.1")]
    Valkey81,
    #[sea_orm(string_value = "Valkey 9.2")]
    #[serde(rename = "Valkey 9.2")]
    Valkey92,
}

#[derive(
    Clone,
    Copy,
    Debug,
    Eq,
    PartialEq,
    EnumIter,
    DeriveActiveEnum,
    Deserialize,
    serde::Serialize,
    ToSchema,
)]
#[sea_orm(
    rs_type = "String",
    db_type = "String(StringLen::None)",
    rename_all = "lowercase"
)]
#[serde(rename_all = "lowercase")]
pub(crate) enum ClusterMode {
    Sharded,
    NonSharded,
}

fn set_if_supplied<T: Into<Value> + PartialEq>(field: &mut ActiveValue<T>, value: Option<T>) {
    if let Some(value) = value {
        field.set_if_not_equals(value);
    }
}

fn present<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    T::deserialize(deserializer).map(Some)
}

pub(super) fn validate_name(name: &str) -> Result<(), ValidationError> {
    if name.trim().is_empty() {
        return Err(ValidationError::new("nonblank_display_name"));
    }
    Ok(())
}

pub(super) fn validate_shards(model: &Model) -> Result<(), ValidationError> {
    let count = model.shard_count;
    let valid = match model.cluster_mode {
        ClusterMode::NonSharded => count == 0,
        ClusterMode::Sharded => (3..=25).contains(&count) && count % 2 == 1,
    };
    if !valid {
        return Err(ValidationError::new("invalid_shard_count_for_mode"));
    }
    Ok(())
}
