//! Curated high-end vehicle roster by category and quick-care `TUNE` cards.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Vehicle,
    Tune,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Silhouette {
    Super,
    Sports,
    Classic,
    Muscle,
    Sedan,
    Suv,
    Bike,
    Heli,
    Plane,
    Boat,
    Wrench,
    Droplet,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TuneAction {
    Repair,
    Wash,
}

#[derive(Clone, Copy, Debug)]
pub struct HighEndVehicle {
    pub model: &'static str,
    pub make: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub key: u64,
    pub silhouette: Silhouette,
}

impl HighEndVehicle {
    pub fn full_name(&self) -> String {
        if self.make.is_empty() {
            self.title.to_string()
        } else {
            format!("{} {}", self.make, self.title)
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct CategoryDef {
    #[cfg_attr(not(test), allow(dead_code))]
    pub id: &'static str,
    pub label: &'static str,
    pub accent_top: [f32; 4],
    pub accent_bottom: [f32; 4],
    pub vehicles: &'static [HighEndVehicle],
}

#[derive(Clone, Copy, Debug)]
pub struct TuneCard {
    pub action: TuneAction,
    pub make: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub accent_top: [f32; 4],
    pub accent_bottom: [f32; 4],
    pub silhouette: Silhouette,
}

pub const TUNE_CARDS: &[TuneCard] = &[
    TuneCard {
        action: TuneAction::Repair,
        make: "SERVICE",
        title: "CAR REPAIR",
        subtitle: "BODY • ENGINE • TANK • TYRES",
        accent_top: [0.96, 0.30, 0.42, 0.92],
        accent_bottom: [0.24, 0.06, 0.14, 0.96],
        silhouette: Silhouette::Wrench,
    },
    TuneCard {
        action: TuneAction::Wash,
        make: "DETAIL",
        title: "CAR WASH",
        subtitle: "FULL EXTERIOR • RESET ALL DIRT",
        accent_top: [0.18, 0.72, 0.92, 0.92],
        accent_bottom: [0.05, 0.18, 0.30, 0.96],
        silhouette: Silhouette::Droplet,
    },
];

const SUPER: &[HighEndVehicle] = &[
    HighEndVehicle { model: "tempesta", make: "PEGASSI", title: "TEMPESTA", subtitle: "SUPERCAR • HIGH DOWNFORCE • MID-ENGINE", key: 0xC5DF_EB18_0225_A12A, silhouette: Silhouette::Super },
    HighEndVehicle { model: "vitello", make: "PEGASSI", title: "VITELLO", subtitle: "SUPERCAR • TRACK FOCUSED • EXOTIC", key: 0xB6D4_DCD1_E5AC_CBE0, silhouette: Silhouette::Super },
    HighEndVehicle { model: "emerus", make: "PROGEN", title: "EMERUS", subtitle: "HYPERCAR • AERO SPEC • MAXIMUM GRIP", key: 0x9132_B1FA_6B15_6C7C, silhouette: Silhouette::Super },
    HighEndVehicle { model: "thrax", make: "TRUFFADE", title: "THRAX", subtitle: "HYPERCAR • AWD • EXTREME TOP SPEED", key: 0x9861_6824_B640_027A, silhouette: Silhouette::Super },
    HighEndVehicle { model: "zorrusso", make: "GRANFORMA", title: "ZORRUSSO", subtitle: "SUPERCAR • COACHBUILT • COLLECTOR", key: 0xE2DB_600C_92AC_9F01, silhouette: Silhouette::Super },
    HighEndVehicle { model: "furia", make: "PICCIA", title: "FURIA", subtitle: "SUPERCAR • SCISSOR DOORS • FLAGSHIP", key: 0x53A3_F4AE_497E_0C3B, silhouette: Silhouette::Super },
];

const SPORTS: &[HighEndVehicle] = &[
    HighEndVehicle { model: "italirsx", make: "GROTTI", title: "ITALI RSX", subtitle: "SPORTS • AWD • SHARP RESPONSE", key: 0xFC18_EF4C_CE88_602D, silhouette: Silhouette::Sports },
    HighEndVehicle { model: "coquette4", make: "INVETERO", title: "COQUETTE D10", subtitle: "SPORTS • MID-ENGINE V8 • MODERN", key: 0x96F7_9E5E_3405_B7E9, silhouette: Silhouette::Sports },
    HighEndVehicle { model: "comet7", make: "PFISTER", title: "COMET S2", subtitle: "SPORTS • REAR-ENGINE • PRECISION", key: 0xF061_C096_18DF_81F2, silhouette: Silhouette::Sports },
    HighEndVehicle { model: "growler", make: "PFISTER", title: "GROWLER", subtitle: "SPORTS • BALANCED COUPE • AGILE", key: 0x45F4_1128_D3E3_CCE2, silhouette: Silhouette::Sports },
    HighEndVehicle { model: "neon", make: "PFISTER", title: "NEON", subtitle: "SPORTS • ELECTRIC AWD • INSTANT TORQUE", key: 0xE37C_F089_BDAF_E9F0, silhouette: Silhouette::Sports },
    HighEndVehicle { model: "carbonizzare", make: "GROTTI", title: "CARBONIZZARE", subtitle: "SPORTS • GT V8 • RETRACTABLE ROOF", key: 0xAB50_F481_7420_4E80, silhouette: Silhouette::Sports },
    HighEndVehicle { model: "jugular", make: "OCELOT", title: "JUGULAR", subtitle: "SPORTS • TWIN-EXHAUST • AWD SEDAN", key: 0x910B_1F81_91B0_BE04, silhouette: Silhouette::Sports },
    HighEndVehicle { model: "banshee", make: "BRAVADO", title: "BANSHEE", subtitle: "SPORTS • V10 ICON • RWD COUPE", key: 0x4892_BE1F_9E76_DE37, silhouette: Silhouette::Sports },
    HighEndVehicle { model: "coquette", make: "INVETERO", title: "COQUETTE", subtitle: "SPORTS • FRONT-ENGINE V8 • CLASSIC GT", key: 0xEAAF_21F3_8026_627D, silhouette: Silhouette::Sports },
];

const CLASSICS: &[HighEndVehicle] = &[
    HighEndVehicle { model: "cheetah2", make: "GROTTI", title: "'95 CHEETAH", subtitle: "SPORTS CLASSIC • ICONIC 90S WEDGE", key: 0xA7F6_AF9F_0637_077C, silhouette: Silhouette::Classic },
    HighEndVehicle { model: "infernus2", make: "PEGASSI", title: "'96 INFERNUS", subtitle: "SPORTS CLASSIC • V12 POSTER CAR", key: 0x5416_13F9_417C_82BA, silhouette: Silhouette::Classic },
    HighEndVehicle { model: "coquette2", make: "INVETERO", title: "'64 COQUETTE", subtitle: "SPORTS CLASSIC • VINTAGE ROADSTER", key: 0xD71B_36A1_BD18_A62C, silhouette: Silhouette::Classic },
    HighEndVehicle { model: "mambagt", make: "DECLASSE", title: "'64 MAMBA GT", subtitle: "SPORTS CLASSIC • LIGHTWEIGHT V8", key: 0x7BC4_9229_355A_3150, silhouette: Silhouette::Classic },
    HighEndVehicle { model: "sungrazer", make: "SIRIUS", title: "'61 SUNGRAZER", subtitle: "SPORTS CLASSIC • HERITAGE GRAND TOURER", key: 0x4491_DD0C_59FF_2889, silhouette: Silhouette::Classic },
];

const MUSCLE: &[HighEndVehicle] = &[
    HighEndVehicle { model: "gauntlet4", make: "BRAVADO", title: "GAUNTLET HELLFIRE", subtitle: "MUSCLE • SUPERCHARGED V8 • DRAG", key: 0x1E4C_5B33_9626_C217, silhouette: Silhouette::Muscle },
    HighEndVehicle { model: "dominator9", make: "VAPID", title: "DOMINATOR GT", subtitle: "MUSCLE • MODERN V8 • OPEN TOP", key: 0x72D7_BF7E_D381_CA0C, silhouette: Silhouette::Muscle },
    HighEndVehicle { model: "gauntlet5", make: "BRAVADO", title: "'69 GAUNTLET", subtitle: "MUSCLE • RESTOMOD CUSTOM • RWD", key: 0x89A0_FB6C_8537_830E, silhouette: Silhouette::Muscle },
    HighEndVehicle { model: "dominator", make: "VAPID", title: "DOMINATOR", subtitle: "MUSCLE • MODERN FASTBACK • V8", key: 0x01A1_AE9A_B238_0F78, silhouette: Silhouette::Muscle },
    HighEndVehicle { model: "dominatorclassic", make: "VAPID", title: "'65 DOMINATOR", subtitle: "MUSCLE • CLASSIC PONY • COLLECTOR", key: 0x5C47_1045_99AA_0B25, silhouette: Silhouette::Muscle },
];

const LUXURY_SEDANS: &[HighEndVehicle] = &[
    HighEndVehicle { model: "jubilee", make: "BUCKINGHAM", title: "JUBILEE", subtitle: "LUXURY • FLAGSHIP SALOON • PRESTIGE", key: 0xDFED_AFE6_AF05_44CA, silhouette: Silhouette::Sedan },
    HighEndVehicle { model: "windsor2", make: "BUCKINGHAM", title: "WINDSOR DROP", subtitle: "LUXURY • GRAND CONVERTIBLE • V12", key: 0xE35F_4C93_2B2E_9C3F, silhouette: Silhouette::Sedan },
    HighEndVehicle { model: "schafter3", make: "BENEFACTOR", title: "SCHAFTER V12", subtitle: "LUXURY • EXECUTIVE SEDAN • V12", key: 0x503D_4B61_78ED_53FF, silhouette: Silhouette::Sedan },
    HighEndVehicle { model: "schafters", make: "BENEFACTOR", title: "SCHAFTER S", subtitle: "LUXURY • SPORT SALOON • EXECUTIVE", key: 0xFC18_BB00_1EEE_AB2F, silhouette: Silhouette::Sedan },
    HighEndVehicle { model: "drafter", make: "OBEY", title: "8F DRAFTER", subtitle: "LUXURY COUPE • AWD • SPORT SPEC", key: 0x23C1_7EE8_ED35_894A, silhouette: Silhouette::Sedan },
    HighEndVehicle { model: "tailgater2", make: "OBEY", title: "TAILGATER S", subtitle: "LUXURY SEDAN • TUNED AWD • SLEEK", key: 0x973E_6181_F0D8_79DD, silhouette: Silhouette::Sedan },
    HighEndVehicle { model: "cypher", make: "UBERMACHT", title: "CYPHER", subtitle: "LUXURY COUPE • PRECISION RWD", key: 0x321B_763D_0586_6BAD, silhouette: Silhouette::Sedan },
    HighEndVehicle { model: "raiden", make: "COIL", title: "RAIDEN", subtitle: "LUXURY EV • SILENT AWD SEDAN", key: 0xF212_6B1F_E8E6_E83C, silhouette: Silhouette::Sedan },
];

const LUXURY_SUVS: &[HighEndVehicle] = &[
    HighEndVehicle { model: "toros", make: "PEGASSI", title: "TOROS", subtitle: "SUPER SUV • AWD • EXOTIC UTILITY", key: 0xA018_97A6_CC17_886A, silhouette: Silhouette::Suv },
    HighEndVehicle { model: "astron", make: "PFISTER", title: "ASTRON", subtitle: "LUXURY SUV • SPORT CHASSIS • AWD", key: 0x2331_29AD_7F00_8CCF, silhouette: Silhouette::Suv },
    HighEndVehicle { model: "reblagts", make: "UBERMACHT", title: "REBLA GTS", subtitle: "LUXURY SUV • PERFORMANCE SPEC", key: 0x98DF_87F7_F6F8_963D, silhouette: Silhouette::Suv },
    HighEndVehicle { model: "baller8", make: "GALLIVANTER", title: "BALLER ST-D", subtitle: "LUXURY SUV • FLAGSHIP TRIM • AWD", key: 0x4099_2EE4_E6B8_203D, silhouette: Silhouette::Suv },
    HighEndVehicle { model: "cavalcade3", make: "ALBANY", title: "CAVALCADE XL", subtitle: "LUXURY SUV • FULL-SIZE VIP", key: 0xE10E_C779_8610_3679, silhouette: Silhouette::Suv },
    HighEndVehicle { model: "dubsta", make: "BENEFACTOR", title: "DUBSTA", subtitle: "LUXURY SUV • ICONIC BOX BODY", key: 0x2E0B_7176_D197_8A5C, silhouette: Silhouette::Suv },
];

const SUPERBIKES: &[HighEndVehicle] = &[
    HighEndVehicle { model: "sfb1000", make: "NAGASAKI", title: "SFB 1000", subtitle: "SUPERBIKE • LITRE CLASS • TRACK", key: 0x074C_429D_DE95_0BC5, silhouette: Silhouette::Bike },
    HighEndVehicle { model: "carbonrs", make: "NAGASAKI", title: "CARBON RS", subtitle: "SUPERBIKE • CARBON FAIRING • AGILE", key: 0x736D_0698_0A83_4213, silhouette: Silhouette::Bike },
    HighEndVehicle { model: "double", make: "DINKA", title: "DOUBLE-T", subtitle: "SUPERBIKE • HIGH-REV SPORTBIKE", key: 0xBBE5_73F0_B7DA_49A8, silhouette: Silhouette::Bike },
    HighEndVehicle { model: "alvinov1", make: "PRINCIPE", title: "ALVINO V1", subtitle: "SUPERBIKE • ITALIAN EXOTIC", key: 0x303F_CE14_BF76_7611, silhouette: Silhouette::Bike },
    HighEndVehicle { model: "fcr", make: "UBERMACHT", title: "FCR 1000", subtitle: "SUPERBIKE • CUSTOM NAKED 1000", key: 0xC7F6_46CD_87F9_A2F4, silhouette: Silhouette::Bike },
];

const HELICOPTERS: &[HighEndVehicle] = &[
    HighEndVehicle { model: "supervolito", make: "BUCKINGHAM", title: "SUPERVOLITO", subtitle: "HELICOPTER • VIP EXECUTIVE TWIN", key: 0x1B71_D290_1009_EB57, silhouette: Silhouette::Heli },
    HighEndVehicle { model: "volatus", make: "BUCKINGHAM", title: "VOLATUS", subtitle: "HELICOPTER • FAST LUXURY ROTORCRAFT", key: 0xD1AC_77F0_E14D_BC67, silhouette: Silhouette::Heli },
    HighEndVehicle { model: "swift", make: "BUCKINGHAM", title: "SWIFT", subtitle: "HELICOPTER • SLEEK RETRACTABLE GEAR", key: 0x82DB_2B6C_2C21_A79A, silhouette: Silhouette::Heli },
    HighEndVehicle { model: "maverick", make: "BUCKINGHAM", title: "MAVERICK", subtitle: "HELICOPTER • LIGHT UTILITY CRUISER", key: 0x7261_F9EA_A39B_720E, silhouette: Silhouette::Heli },
    HighEndVehicle { model: "buzzard", make: "BOTTCHER", title: "BUZZARD", subtitle: "HELICOPTER • AGILE SCOUT", key: 0x964E_35F7_7D2E_6F77, silhouette: Silhouette::Heli },
];

const PLANES: &[HighEndVehicle] = &[
    HighEndVehicle { model: "shamal", make: "BUCKINGHAM", title: "SHAMAL", subtitle: "PRIVATE JET • EXECUTIVE CABIN", key: 0xA12D_0ADF_B58E_0BC1, silhouette: Silhouette::Plane },
    HighEndVehicle { model: "nimbus", make: "LAPWING", title: "NIMBUS", subtitle: "PRIVATE JET • LONG-RANGE LUXURY", key: 0xE083_1068_7813_3705, silhouette: Silhouette::Plane },
    HighEndVehicle { model: "jet", make: "BOTTCHER", title: "020", subtitle: "JET • HIGH-ALTITUDE CRUISE", key: 0x719E_595B_D68E_4625, silhouette: Silhouette::Plane },
    HighEndVehicle { model: "jet2", make: "BOTTCHER", title: "015A", subtitle: "JET • LIGHT CORPORATE SPEC", key: 0xC4B9_3568_5524_5200, silhouette: Silhouette::Plane },
    HighEndVehicle { model: "mallard", make: "LAPWING", title: "MALLARD", subtitle: "STUNT PLANE • AEROBATIC", key: 0xF9C6_1F0E_9075_2BED, silhouette: Silhouette::Plane },
];

const BOATS: &[HighEndVehicle] = &[
    HighEndVehicle { model: "speeder700gt", make: "SPEEDER", title: "700 GT", subtitle: "SPEEDBOAT • LUXURY PERFORMANCE", key: 0xEED9_24E1_31E0_F119, silhouette: Silhouette::Boat },
    HighEndVehicle { model: "squalo", make: "SHITZU", title: "SQUALO", subtitle: "SPEEDBOAT • HIGH-SPEED HULL", key: 0x1894_B0C6_83E7_E218, silhouette: Silhouette::Boat },
    HighEndVehicle { model: "seaenchantress", make: "MARINE", title: "SEA ENCHANTRESS", subtitle: "YACHT • COASTAL FLAGSHIP", key: 0x1D60_7A69_053F_1E1D, silhouette: Silhouette::Boat },
    HighEndVehicle { model: "marquis", make: "CALDER", title: "MARQUIS", subtitle: "SAILBOAT • OPEN-WATER CRUISER", key: 0xBACE_FD45_7E06_5833, silhouette: Silhouette::Boat },
    HighEndVehicle { model: "blade500", make: "BLADE", title: "500", subtitle: "POWERBOAT • OFFSHORE SPEC", key: 0x0AF5_430C_4343_839E, silhouette: Silhouette::Boat },
];

pub const CATEGORIES: &[CategoryDef] = &[
    CategoryDef {
        id: "super",
        label: "SUPER",
        accent_top: [0.95, 0.22, 0.56, 0.92],
        accent_bottom: [0.22, 0.06, 0.16, 0.96],
        vehicles: SUPER,
    },
    CategoryDef {
        id: "sports",
        label: "SPORTS",
        accent_top: [0.16, 0.48, 0.88, 0.92],
        accent_bottom: [0.04, 0.10, 0.24, 0.96],
        vehicles: SPORTS,
    },
    CategoryDef {
        id: "classics",
        label: "SPORTS CLASSICS",
        accent_top: [0.84, 0.24, 0.28, 0.92],
        accent_bottom: [0.20, 0.04, 0.06, 0.96],
        vehicles: CLASSICS,
    },
    CategoryDef {
        id: "muscle",
        label: "MUSCLE",
        accent_top: [0.82, 0.44, 0.16, 0.92],
        accent_bottom: [0.18, 0.08, 0.04, 0.96],
        vehicles: MUSCLE,
    },
    CategoryDef {
        id: "luxury",
        label: "LUXURY",
        accent_top: [0.22, 0.62, 0.72, 0.92],
        accent_bottom: [0.05, 0.14, 0.20, 0.96],
        vehicles: LUXURY_SEDANS,
    },
    CategoryDef {
        id: "suvs",
        label: "SUVS",
        accent_top: [0.28, 0.62, 0.34, 0.92],
        accent_bottom: [0.06, 0.16, 0.08, 0.96],
        vehicles: LUXURY_SUVS,
    },
    CategoryDef {
        id: "bikes",
        label: "SUPERBIKES",
        accent_top: [0.64, 0.26, 0.86, 0.92],
        accent_bottom: [0.14, 0.05, 0.24, 0.96],
        vehicles: SUPERBIKES,
    },
    CategoryDef {
        id: "heli",
        label: "HELICOPTERS",
        accent_top: [0.34, 0.44, 0.56, 0.92],
        accent_bottom: [0.08, 0.11, 0.16, 0.96],
        vehicles: HELICOPTERS,
    },
    CategoryDef {
        id: "planes",
        label: "PLANES",
        accent_top: [0.20, 0.58, 0.82, 0.92],
        accent_bottom: [0.05, 0.12, 0.22, 0.96],
        vehicles: PLANES,
    },
    CategoryDef {
        id: "boats",
        label: "BOATS",
        accent_top: [0.12, 0.66, 0.70, 0.92],
        accent_bottom: [0.04, 0.16, 0.20, 0.96],
        vehicles: BOATS,
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use pengvin_mod::vehicles::{VehicleCategory, vehicle_by_model};
    use std::collections::HashSet;

    #[test]
    fn all_curated_vehicles_match_sdk_catalog_and_are_high_end() {
        assert!(!CATEGORIES.is_empty());
        let mut seen = HashSet::new();
        let mut total = 0usize;
        for cat in CATEGORIES {
            assert!(!cat.vehicles.is_empty(), "empty category {}", cat.id);
            for v in cat.vehicles {
                assert!(seen.insert(v.model), "duplicate model {}", v.model);
                let sdk = vehicle_by_model(v.model)
                    .unwrap_or_else(|| panic!("model {} missing from SDK", v.model));
                assert_eq!(sdk.key, v.key, "hash mismatch for {}", v.model);
                assert!(
                    !matches!(
                        sdk.category,
                        VehicleCategory::IndustrialUtility
                            | VehicleCategory::TrailersTrains
                            | VehicleCategory::VansBuses
                            | VehicleCategory::Bicycles
                            | VehicleCategory::OffRoad
                    ),
                    "non high-end category for {}",
                    v.model
                );
                total += 1;
            }
        }
        assert_eq!(total, 59);
    }

    #[test]
    fn tune_cards_contain_only_repair_and_wash() {
        assert_eq!(TUNE_CARDS.len(), 2);
        assert_eq!(TUNE_CARDS[0].action, TuneAction::Repair);
        assert_eq!(TUNE_CARDS[1].action, TuneAction::Wash);
    }
}
