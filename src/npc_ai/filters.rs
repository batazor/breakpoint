use crate::npcs::NpcKind;

pub(super) fn is_combat_kind(kind: NpcKind) -> bool {
    matches!(
        kind,
        NpcKind::Archer
            | NpcKind::Lancer
            | NpcKind::Warrior
            | NpcKind::Barrel
            | NpcKind::Torch
            | NpcKind::Tnt
    )
}

pub(super) fn is_worker_kind(kind: NpcKind) -> bool {
    matches!(kind, NpcKind::Settler | NpcKind::Goblin)
}

pub(super) fn uses_civilian_needs_profile(kind: NpcKind) -> bool {
    matches!(kind, NpcKind::Settler | NpcKind::Monk)
}

pub(super) fn uses_shared_rest_profile(kind: NpcKind) -> bool {
    uses_civilian_needs_profile(kind) || is_combat_kind(kind)
}

pub(super) fn uses_shared_food_profile(kind: NpcKind) -> bool {
    uses_civilian_needs_profile(kind) || is_combat_kind(kind)
}
