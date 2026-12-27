//! What kind of material each one is, as the game's bag sorts them: Mora and
//! EXP, gems, boss and weekly boss materials, talent and weapon materials,
//! common and elite enemy drops, local specialties. The Resources page shows
//! them by kind; the planner's "Still needed" too.
//!
//! The game files boss and weekly boss materials as one kind, and common and
//! elite enemy drops as another: the costs that use them tell them apart, as
//! the planner's roles do ([`PlannerData::families`]).

use std::collections::HashSet;

use super::{Material, MaterialId, PlannerData, Role};

/// The kinds, in the order the pages show them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MaterialKind {
    /// Mora, the EXP books and the enhancement ores.
    MoraAndExp,
    Gems,
    BossMaterials,
    WeeklyMaterials,
    /// The talent books, and the Crown of Insight.
    TalentBooks,
    WeaponMaterials,
    CommonDrops,
    EliteDrops,
    LocalSpecialties,
    /// A kind the app doesn't know yet.
    Other,
}

/// What tells a material's kind: the materials the costs use as elite
/// drops, weekly boss and boss materials. Built once for many materials.
pub struct MaterialKinds {
    elite: HashSet<MaterialId>,
    weekly: HashSet<MaterialId>,
    boss: HashSet<MaterialId>,
}

impl MaterialKinds {
    pub fn new(planner: &PlannerData) -> Self {
        let of = |role| planner.families(role).iter().flatten().copied().collect();
        Self {
            elite: of(Role::EliteDrop),
            weekly: of(Role::WeeklyMaterial),
            boss: of(Role::BossMaterial),
        }
    }

    /// `material`'s kind.
    pub fn of(&self, material: &Material) -> MaterialKind {
        let id = material.id;
        if self.elite.contains(&id) {
            return MaterialKind::EliteDrops;
        }
        if self.weekly.contains(&id) {
            return MaterialKind::WeeklyMaterials;
        }
        if self.boss.contains(&id) {
            return MaterialKind::BossMaterials;
        }
        match material.kind.as_str() {
            "Common Currency" | "Character EXP Material" | "Weapon Enhancement Material" => {
                MaterialKind::MoraAndExp
            }
            "Character Ascension Material" => MaterialKind::Gems,
            // One no cost uses yet: a boss's, most likely.
            "Character Level-Up Material" => MaterialKind::BossMaterials,
            "Character Talent Material" => MaterialKind::TalentBooks,
            "Weapon Ascension Material" => MaterialKind::WeaponMaterials,
            "Character and Weapon Enhancement Material" => MaterialKind::CommonDrops,
            kind if kind.starts_with("Local Specialty") => MaterialKind::LocalSpecialties,
            _ => MaterialKind::Other,
        }
    }
}
