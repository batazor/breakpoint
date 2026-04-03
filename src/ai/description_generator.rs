#![cfg_attr(not(test), allow(dead_code))]

use crate::buildings::BuildingKind;

/// Generates programmatic descriptions for buildings
pub struct ProgrammaticDescriptionGenerator;

impl ProgrammaticDescriptionGenerator {
    /// Generate a short flavor description for a building
    pub fn generate_building_description(kind: BuildingKind) -> String {
        match kind {
            BuildingKind::Castle => {
                "The heart of your settlement. This fortified stronghold serves as the main base of operations, housing your stockpile and commanding center."
            }
            BuildingKind::House => {
                "A sturdy dwelling for your settlers. Provides comfortable housing, sleep regeneration, and light HP recovery."
            }
            BuildingKind::Tent => {
                "A lightweight shelter suitable for temporary settlements. Provides basic housing with lower regeneration than permanent structures."
            }
            BuildingKind::Bed => {
                "A simple sleeping arrangement for up to 2 residents. Compact and efficient, though less comfortable than dedicated housing."
            }
            BuildingKind::Campfire => {
                "A warm gathering place that provides light and supports cooking activities. Essential for morale and food preparation."
            }
            BuildingKind::Garden => {
                "A cultivated plot of land with 16 planting slots. NPCs can transplant sprouts, harvest mature crops, and maintain food production."
            }
            BuildingKind::Archery => {
                "A training ground for archers. Produces skilled archer units and enhances ranged combat capabilities."
            }
            BuildingKind::Barracks => {
                "A military training facility. Trains melee soldiers and forms the backbone of ground forces."
            }
            BuildingKind::Tower => {
                "A tall observation post with defensive capabilities. Enhances vision range and can garrison units for tactical advantage."
            }
            BuildingKind::OrcTower => {
                "An orcish fortification with ruined destruction mechanics. Similar to towers but more volatile."
            }
            BuildingKind::OrcHouse => {
                "An orcish dwelling. Provides housing like normal houses but leaves ruins when destroyed."
            }
            BuildingKind::Monastery => {
                "A spiritual center reserved for future monk training. Currently serves as an expensive tier-1 spiritual facility."
            }
        }.to_string()
    }

    /// Generate upgrade benefits description
    pub fn generate_upgrade_benefits(kind: BuildingKind) -> String {
        match kind {
            BuildingKind::Castle => {
                "Upgrades increase storage capacity per resource and unlock higher building level caps."
            }
            BuildingKind::House => {
                "Upgrades expand resident capacity and improve sleep regeneration efficiency."
            }
            BuildingKind::Tent => {
                "Upgrades enhance resident comfort and regeneration rates."
            }
            BuildingKind::Bed => {
                "Upgrades slightly improve rest quality, though capacity remains at 2 residents."
            }
            BuildingKind::Archery => {
                "Upgrades increase archer production speed and training cap."
            }
            BuildingKind::Barracks => {
                "Upgrades increase soldier production speed and melee combat training cap."
            }
            BuildingKind::Campfire => {
                "Upgrades expand light radius and heat efficiency."
            }
            BuildingKind::Garden => {
                "Upgrades enhance crop yield and harvesting efficiency."
            }
            BuildingKind::Tower => {
                "Upgrades increase building durability and vision range multiplier."
            }
            BuildingKind::OrcTower => {
                "Upgrades increase durability and orcish combat bonuses."
            }
            BuildingKind::OrcHouse => {
                "Upgrades expand capacity and improve living conditions."
            }
            BuildingKind::Monastery => {
                "Future monk-related benefits will unlock with upgrades."
            }
        }.to_string()
    }

    /// Generate strategic role description
    pub fn generate_strategic_role(kind: BuildingKind) -> String {
        match kind {
            BuildingKind::Castle => {
                "Core: Protect at all costs. This is your command center and primary defense point."
            }
            BuildingKind::House | BuildingKind::Bed => {
                "Support: Essential for population growth. Prioritize building these early."
            }
            BuildingKind::Tent => {
                "Support: Quick housing solution for rapid expansion. Less durable than houses."
            }
            BuildingKind::Campfire => {
                "Support: Improves settlement morale. Should be among early constructions."
            }
            BuildingKind::Garden => {
                "Economic: Maintains food production. Critical for long-term survival."
            }
            BuildingKind::Archery | BuildingKind::Barracks => {
                "Military: Forms your combat forces. Build according to your strategic needs."
            }
            BuildingKind::Tower | BuildingKind::OrcTower => {
                "Defensive: Extends vision and provides garrison positions. Strategic placement is crucial."
            }
            BuildingKind::OrcHouse => {
                "Support: Hybrid unit/housing. Careful placement recommended."
            }
            BuildingKind::Monastery => {
                "Rare: Expensive spiritual facility. Plan ahead for its construction."
            }
        }.to_string()
    }

    /// Generate construction cost rationale
    pub fn generate_cost_rationale(kind: BuildingKind, level: u8) -> String {
        let level_str = if level > 1 {
            format!(" Level {} is more expensive due to enhanced features.", level)
        } else {
            String::new()
        };

        match kind {
            BuildingKind::Castle => {
                format!(
                    "High cost reflects its importance as the settlement's core infrastructure.{}",
                    level_str
                )
            }
            BuildingKind::House => {
                "Moderate cost for a permanent residential structure with good amenities.".to_string()
            }
            BuildingKind::Tent => {
                "Low cost for quick, temporary shelter solutions.".to_string()
            }
            BuildingKind::Bed => {
                "Low cost for minimal sleeping quarters.".to_string()
            }
            BuildingKind::Campfire => {
                "Minimal cost for a basic gathering place and light source.".to_string()
            }
            BuildingKind::Garden => {
                "Moderate cost for improved food production infrastructure.".to_string()
            }
            BuildingKind::Archery => {
                "High cost for military training infrastructure and equipment.".to_string()
            }
            BuildingKind::Barracks => {
                "High cost for melee combat training and military preparation.".to_string()
            }
            BuildingKind::Tower => {
                "Significant cost for defensive infrastructure and vision enhancement.".to_string()
            }
            BuildingKind::OrcTower => {
                "High cost for orcish fortification technology.".to_string()
            }
            BuildingKind::OrcHouse => {
                "Moderate cost for orcish residential structures.".to_string()
            }
            BuildingKind::Monastery => {
                "Very high cost for rare spiritual facilities.".to_string()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_building_descriptions_not_empty() {
        for kind in [
            BuildingKind::Castle,
            BuildingKind::House,
            BuildingKind::Tent,
            BuildingKind::Bed,
            BuildingKind::Campfire,
            BuildingKind::Garden,
            BuildingKind::Archery,
            BuildingKind::Barracks,
            BuildingKind::Tower,
            BuildingKind::OrcTower,
            BuildingKind::OrcHouse,
            BuildingKind::Monastery,
        ] {
            let desc = ProgrammaticDescriptionGenerator::generate_building_description(kind);
            assert!(
                !desc.is_empty(),
                "Building {:?} should have a description",
                kind
            );
            assert!(
                desc.len() > 20,
                "Building {:?} description should be meaningful (> 20 chars)",
                kind
            );
        }
    }

    #[test]
    fn test_upgrade_benefits_not_empty() {
        for kind in [
            BuildingKind::Castle,
            BuildingKind::House,
            BuildingKind::Archery,
            BuildingKind::Garden,
        ] {
            let benefits =
                ProgrammaticDescriptionGenerator::generate_upgrade_benefits(kind);
            assert!(
                !benefits.is_empty(),
                "Building {:?} should have upgrade benefits",
                kind
            );
        }
    }

    #[test]
    fn test_strategic_role_not_empty() {
        for kind in [
            BuildingKind::Castle,
            BuildingKind::House,
            BuildingKind::Barracks,
            BuildingKind::Tower,
        ] {
            let role =
                ProgrammaticDescriptionGenerator::generate_strategic_role(kind);
            assert!(
                !role.is_empty(),
                "Building {:?} should have a strategic role",
                kind
            );
            assert!(
                role.len() > 10,
                "Building {:?} strategic role should be informative",
                kind
            );
        }
    }

    #[test]
    fn test_cost_rationale_varies_by_level() {
        let level_1 = ProgrammaticDescriptionGenerator::generate_cost_rationale(
            BuildingKind::Castle,
            1,
        );
        let level_3 = ProgrammaticDescriptionGenerator::generate_cost_rationale(
            BuildingKind::Castle,
            3,
        );

        assert_ne!(
            level_1, level_3,
            "Cost rationale should vary by building level"
        );
        assert!(
            level_3.contains("Level 3"),
            "Level 3 rationale should mention level"
        );
    }

    #[test]
    fn test_castle_description_mentions_stockpile() {
        let desc =
            ProgrammaticDescriptionGenerator::generate_building_description(BuildingKind::Castle);
        assert!(
            desc.to_lowercase().contains("stockpile"),
            "Castle description should mention stockpile"
        );
    }

    #[test]
    fn test_garden_description_mentions_slots() {
        let desc =
            ProgrammaticDescriptionGenerator::generate_building_description(BuildingKind::Garden);
        assert!(
            desc.to_lowercase().contains("planting") || desc.to_lowercase().contains("16"),
            "Garden description should mention planting or slot count"
        );
    }

    #[test]
    fn test_archery_description_mentions_archers() {
        let desc = ProgrammaticDescriptionGenerator::generate_building_description(
            BuildingKind::Archery,
        );
        assert!(
            desc.to_lowercase().contains("archer"),
            "Archery description should mention archers"
        );
    }
}
