use rust_fsm::{StateMachineImpl, state_machine};
use sea_orm::prelude::StringLen;
use sea_orm::{DeriveActiveEnum, EnumIter, Iterable};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, PartialEq, Eq, EnumIter)]
pub enum Event {
    CreateSucceeded,
    CreateFailed,
    UpdateRequested,
    UpdateSucceeded,
    UpdateFailed,
    DeleteRequested,
    DeleteSucceeded,
    DeleteFailed,
    SetActive,
}

state_machine! {
    #[state_machine(state(super::LifecycleState), input(super::Event))]
    #[derive(Debug, PartialEq, Eq)]
    machine(Creating)

    Creating(CreateSucceeded) => Active,
    Creating(CreateFailed) => Failed,
    Active(UpdateRequested) => Updating,
    Updating(UpdateSucceeded) => Active,
    Updating(UpdateFailed) => Failed,
    Active(DeleteRequested) => Deleting,
    Deleting(DeleteSucceeded) => Deleted,
    Deleting(DeleteFailed) => Failed,
    Failed(SetActive) => Active
}

#[derive(
    Clone, Copy, Debug, Eq, PartialEq, EnumIter, DeriveActiveEnum, Deserialize, Serialize, ToSchema,
)]
#[sea_orm(
    rs_type = "String",
    db_type = "String(StringLen::None)",
    rename_all = "UPPERCASE"
)]
#[serde(rename_all = "UPPERCASE")]
pub enum LifecycleState {
    Creating,
    Active,
    Updating,
    Deleting,
    Deleted,
    Failed,
}

impl LifecycleState {
    pub(crate) fn next(self, event: &Event) -> Option<Self> {
        machine::Impl::transition(&self, event)
    }

    pub(super) fn allows(self, target: Self) -> bool {
        Event::iter().any(|event| self.next(&event) == Some(target))
    }
}
