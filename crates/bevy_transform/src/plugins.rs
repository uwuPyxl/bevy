use crate::{
    prelude::GlobalTransform,
    systems::{propagate_transforms, sync_simple_transforms, StaticTransformOptimizations},
};
use bevy_app::{App, Plugin, PostStartup, PostUpdate, ValidateParentHasComponentPlugin};
use bevy_ecs::{
    hierarchy::ChildOf,
    relationship::Relationship,
    schedule::{IntoScheduleConfigs, SystemSet},
};

/// Set enum for the systems relating to transform propagation
#[derive(Debug, Hash, PartialEq, Eq, Clone, SystemSet)]
pub enum TransformSystems {
    /// Propagates changes in transform to children's [`GlobalTransform`]
    Propagate,
}

/// The base plugin for handling [`Transform`](crate::components::Transform) components.
/// `R` is the Relationship over which Transforms are inherited.
pub struct TransformPlugin<R = ChildOf>(std::marker::PhantomData<R>);

impl<R: Relationship> Default for TransformPlugin<R> {
    fn default() -> Self {
        Self(Default::default())
    }
}

impl<R: Relationship> Plugin for TransformPlugin<R> {
    fn build(&self, app: &mut App) {
        app.add_plugins(ValidateParentHasComponentPlugin::<GlobalTransform>::default())
            .init_resource::<StaticTransformOptimizations>()
            // add transform systems to startup so the first update is "correct"
            .add_systems(
                PostStartup,
                (propagate_transforms::<R>, sync_simple_transforms::<R>)
                    .chain()
                    .in_set(TransformSystems::Propagate),
            )
            .add_systems(
                PostUpdate,
                (
                    propagate_transforms::<R>,
                    // TODO: Adjust the internal parallel queries to make this system more efficiently share and fill CPU time.
                    sync_simple_transforms::<R>,
                )
                    .chain()
                    .in_set(TransformSystems::Propagate),
            );
    }
}
