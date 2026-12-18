mod garbage_collection;

use loco_rs::task::Tasks;

pub use garbage_collection::clean_garbage_at;

pub(crate) fn register(registry: &mut Tasks) {
    registry.register(garbage_collection::GarbageCollection);
}
