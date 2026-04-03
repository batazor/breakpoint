//! Общая глубина по Y для 2D (карта, NPC, овцы и т.д.).

use bevy_ecs::prelude::*;
use bevy_transform::prelude::Transform;

#[derive(Component, Clone, Copy, Debug)]
pub struct YSort {
    pub base_z: f32,
}

/// Редкий режим: пересчитывать Z каждый кадр даже без изменения `Transform` в смысле ECS.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct YSortUpdateEachFrame;

pub const Y_SORT_SCALE: f32 = 0.0001;

#[inline]
pub fn apply_y_sort_from_translation(sort: &YSort, tf: &mut Transform) {
    tf.translation.z = sort.base_z - tf.translation.y * Y_SORT_SCALE;
}
