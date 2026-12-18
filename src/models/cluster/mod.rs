mod entity;
mod lifecycle;
mod validation;

use chrono::Utc;
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, DatabaseConnection, DbErr, EntityTrait,
    QueryFilter, QueryOrder, TryIntoModel,
};
use uuid::Uuid;
use validator::Validate;

use entity::{ActiveModel, Column, Entity};

pub(crate) use entity::Model;
pub(crate) use lifecycle::{Event, LifecycleState};
pub(crate) use validation::{ClusterMode, CreateCluster, SoftwareVersion, UpdateCluster};

#[derive(Debug)]
pub(crate) enum ClusterError {
    Invalid(String),
    Missing,
    Conflict(LifecycleState),
    Database(DbErr),
}

impl From<DbErr> for ClusterError {
    fn from(error: DbErr) -> Self {
        Self::Database(error)
    }
}

impl From<validator::ValidationErrors> for ClusterError {
    fn from(error: validator::ValidationErrors) -> Self {
        Self::Invalid(error.to_string())
    }
}

pub(crate) async fn list(db: &DatabaseConnection) -> Result<Vec<Model>, ClusterError> {
    Ok(Entity::find()
        .order_by_asc(Column::ClusterId)
        .all(db)
        .await?)
}

pub(crate) async fn get(db: &DatabaseConnection, id: &str) -> Result<Model, ClusterError> {
    Entity::find_by_id(id)
        .one(db)
        .await?
        .ok_or(ClusterError::Missing)
}

pub(crate) async fn create(
    db: &DatabaseConnection,
    input: CreateCluster,
) -> Result<Model, ClusterError> {
    let shard_count = input.resolved_shard_count()?;
    let now = Utc::now().timestamp_millis();
    let model = Model {
        cluster_id: Uuid::new_v4().to_string(),
        display_name: input.display_name,
        software_version: input.software_version,
        cluster_mode: input.cluster_mode,
        node_memory_in_gbs: input.node_memory_in_gbs,
        node_count: input.node_count,
        shard_count,
        lifecycle_state: LifecycleState::Creating,
        lifecycle_details: None,
        time_created: now,
        time_updated: now,
    };
    model.validate()?;
    Ok(ActiveModel::from(model).insert(db).await?)
}

pub(crate) async fn update(
    db: &DatabaseConnection,
    id: &str,
    input: UpdateCluster,
) -> Result<(Model, Option<Model>), ClusterError> {
    let previous_model = get(db, id).await?;
    let next = next_state(&previous_model, &Event::UpdateRequested)?;
    let changes = input.into_changes(&previous_model)?;
    let proposed = changes.clone().try_into_model()?;
    proposed.validate()?;
    if !changes.is_changed() {
        return Ok((previous_model, None));
    }
    let new_model = save_transition(db, &previous_model, next, Some(changes)).await?;
    Ok((new_model, Some(previous_model)))
}

pub(crate) async fn delete(db: &DatabaseConnection, id: &str) -> Result<Model, ClusterError> {
    let previous = get(db, id).await?;
    let next = next_state(&previous, &Event::DeleteRequested)?;
    save_transition(db, &previous, next, None).await
}

pub(crate) async fn change_lifecycle_state(
    db: &DatabaseConnection,
    id: &str,
    target: LifecycleState,
) -> Result<Model, ClusterError> {
    let previous = get(db, id).await?;
    if !previous.lifecycle_state.allows(target) {
        return Err(ClusterError::Conflict(previous.lifecycle_state));
    }
    save_transition(db, &previous, target, None).await
}

pub(crate) async fn complete(
    db: &DatabaseConnection,
    id: &str,
    success: &Event,
) -> Result<(), ClusterError> {
    let previous = match get(db, id).await {
        Ok(model) => model,
        Err(ClusterError::Missing) => return Ok(()),
        Err(error) => return Err(error),
    };
    let Some(next) = previous.lifecycle_state.next(success) else {
        return Ok(());
    };
    match save_transition(db, &previous, next, None).await {
        Ok(_) | Err(ClusterError::Conflict(_) | ClusterError::Missing) => Ok(()),
        Err(error) => Err(error),
    }
}

pub(crate) async fn purge_soft_deleted(
    db: &DatabaseConnection,
    cutoff_ms: i64,
) -> Result<u64, DbErr> {
    let result = Entity::delete_many()
        .filter(Column::LifecycleState.eq(LifecycleState::Deleted))
        .filter(Column::TimeUpdated.lt(cutoff_ms))
        .exec(db)
        .await?;
    Ok(result.rows_affected)
}

async fn save_transition(
    db: &DatabaseConnection,
    previous: &Model,
    next: LifecycleState,
    changes: Option<ActiveModel>,
) -> Result<Model, ClusterError> {
    let change = ActiveModel {
        lifecycle_state: Set(next),
        lifecycle_details: Set(None),
        time_updated: Set(Utc::now().timestamp_millis()),
        ..changes.unwrap_or_default()
    };

    let rows = Entity::update_many()
        .set(change)
        .filter(Column::ClusterId.eq(&previous.cluster_id))
        .filter(Column::LifecycleState.eq(previous.lifecycle_state))
        .exec_with_returning(db)
        .await?;
    if let Some(updated) = rows.into_iter().next() {
        return Ok(updated);
    }
    Err(ClusterError::Conflict(
        get(db, &previous.cluster_id).await?.lifecycle_state,
    ))
}

fn next_state(model: &Model, event: &Event) -> Result<LifecycleState, ClusterError> {
    model
        .lifecycle_state
        .next(event)
        .ok_or(ClusterError::Conflict(model.lifecycle_state))
}
