//! Every vehicle in the game, in its own category, plus quick-care
//! `TUNE` cards.
//!
//! The roster is the title's full vehicle list (327 models, title
//! 1.0.2.1, via the vendored SDK catalog) — not just the Progress-page
//! or unlocked subset: hidden, emergency, industrial, trailer and
//! bicycle models are all here, each in its respective category,
//! including SUVs & Pickups. A test below pins this file to the SDK
//! catalog so the two cannot drift apart.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Vehicle,
    Tune,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TuneAction {
    Repair,
    Wash,
}

#[derive(Clone, Copy, Debug)]
pub struct VehicleEntry {
    pub model: &'static str,
    pub make: &'static str,
    pub title: &'static str,
    pub key: u64,
}

impl VehicleEntry {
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
    pub vehicles: &'static [VehicleEntry],
}

#[derive(Clone, Copy, Debug)]
pub struct TuneCard {
    pub action: TuneAction,
    pub make: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub accent_top: [f32; 4],
    pub accent_bottom: [f32; 4],
}

pub const TUNE_CARDS: &[TuneCard] = &[
    TuneCard {
        action: TuneAction::Repair,
        make: "SERVICE",
        title: "CAR REPAIR",
        subtitle: "BODY • ENGINE • TANK • TYRES",
        accent_top: [0.96, 0.30, 0.42, 0.92],
        accent_bottom: [0.24, 0.06, 0.14, 0.96],
    },
    TuneCard {
        action: TuneAction::Wash,
        make: "DETAIL",
        title: "CAR WASH",
        subtitle: "FULL EXTERIOR • RESET ALL DIRT",
        accent_top: [0.18, 0.72, 0.92, 0.92],
        accent_bottom: [0.05, 0.18, 0.30, 0.96],
    },
];


const CAT_SUPER: &[VehicleEntry] = &[
    VehicleEntry { model: "zorrusso", make: "GRANFORMA", title: "ZORRUSSO", key: 0xE2DB_600C_92AC_9F01 },
    VehicleEntry { model: "tempesta", make: "PEGASSI", title: "TEMPESTA", key: 0xC5DF_EB18_0225_A12A },
    VehicleEntry { model: "vitello", make: "PEGASSI", title: "VITELLO", key: 0xB6D4_DCD1_E5AC_CBE0 },
    VehicleEntry { model: "furia", make: "PICCIA", title: "FURIA", key: 0x53A3_F4AE_497E_0C3B },
    VehicleEntry { model: "emerus", make: "PROGEN", title: "EMERUS", key: 0x9132_B1FA_6B15_6C7C },
    VehicleEntry { model: "thrax", make: "TRUFFADE", title: "THRAX", key: 0x9861_6824_B640_027A },
];

const CAT_SPORTS: &[VehicleEntry] = &[
    VehicleEntry { model: "elegy", make: "'90 ANNIS", title: "ELEGY", key: 0xD3A1_9CEC_E719_C563 },
    VehicleEntry { model: "banshee", make: "BRAVADO", title: "BANSHEE", key: 0x4892_BE1F_9E76_DE37 },
    VehicleEntry { model: "carbonizzare", make: "GROTTI", title: "CARBONIZZARE", key: 0xAB50_F481_7420_4E80 },
    VehicleEntry { model: "italirsx", make: "GROTTI", title: "ITALI RSX", key: 0xFC18_EF4C_CE88_602D },
    VehicleEntry { model: "coquette", make: "INVETERO", title: "COQUETTE", key: 0xEAAF_21F3_8026_627D },
    VehicleEntry { model: "coquette4", make: "INVETERO", title: "COQUETTE D10", key: 0x96F7_9E5E_3405_B7E9 },
    VehicleEntry { model: "jugular", make: "OCELOT", title: "JUGULAR", key: 0x910B_1F81_91B0_BE04 },
    VehicleEntry { model: "cometretro", make: "'88 PFISTER", title: "COMET", key: 0xD13C_8787_9EDB_AE35 },
    VehicleEntry { model: "comet7", make: "PFISTER", title: "COMET S2", key: 0xF061_C096_18DF_81F2 },
    VehicleEntry { model: "growler", make: "PFISTER", title: "GROWLER", key: 0x45F4_1128_D3E3_CCE2 },
    VehicleEntry { model: "neon", make: "PFISTER", title: "NEON", key: 0xE37C_F089_BDAF_E9F0 },
];

const CAT_CLASSICS: &[VehicleEntry] = &[
    VehicleEntry { model: "devanity", make: "'59 ALBANY", title: "DEVANITY", key: 0xE0E7_4980_BEB4_5423 },
    VehicleEntry { model: "manana", make: "'77 ALBANY", title: "MANANA", key: 0x3FF9_6578_A9E9_4CCE },
    VehicleEntry { model: "impaler6", make: "'80 DECLASSE", title: "IMPALER", key: 0x263B_ED25_BE0A_4AFA },
    VehicleEntry { model: "mambagt", make: "'64 DECLASSE", title: "MAMBA GT", key: 0x7BC4_9229_355A_3150 },
    VehicleEntry { model: "parkland", make: "'71 DECLASSE", title: "PARKLAND", key: 0xB0BE_6E84_D970_FC62 },
    VehicleEntry { model: "cheetah2", make: "'95 GROTTI", title: "CHEETAH", key: 0xA7F6_AF9F_0637_077C },
    VehicleEntry { model: "coquette2", make: "'64 INVETERO", title: "COQUETTE", key: 0xD71B_36A1_BD18_A62C },
    VehicleEntry { model: "infernus2", make: "'96 PEGASSI", title: "INFERNUS", key: 0x5416_13F9_417C_82BA },
    VehicleEntry { model: "wymankitcar", make: "REYNOLDS", title: "KIT CAR", key: 0x4D7D_198C_1208_432D },
    VehicleEntry { model: "woodland", make: "'85 SCHYSTER", title: "WOODLAND", key: 0x78BD_E005_5076_A5DE },
    VehicleEntry { model: "sungrazer", make: "'61 SIRIUS", title: "SUNGRAZER", key: 0x4491_DD0C_59FF_2889 },
    VehicleEntry { model: "sentinelclassic2", make: "'85 UBERMACHT", title: "SENTINEL", key: 0x4956_E53A_FB9A_E09A },
    VehicleEntry { model: "stanier55", make: "'55 VAPID", title: "STANIER", key: 0xE573_5C41_2901_4981 },
    VehicleEntry { model: "lasso", make: "'90 WILLARD", title: "LASSO", key: 0xEBFC_1000_21CE_01E2 },
];

const CAT_MUSCLE: &[VehicleEntry] = &[
    VehicleEntry { model: "buccaneer", make: "'65 ALBANY", title: "BUCCANEER", key: 0x5E9E_7A5F_19DC_7A1A },
    VehicleEntry { model: "gauntlet5", make: "'69 BRAVADO", title: "GAUNTLET CUSTOM", key: 0x89A0_FB6C_8537_830E },
    VehicleEntry { model: "gauntlet4", make: "BRAVADO", title: "GAUNTLET HELLFIRE", key: 0x1E4C_5B33_9626_C217 },
    VehicleEntry { model: "stallion", make: "'68 CLASSIQUE", title: "STALLION", key: 0x48AE_8B3A_D2BC_F538 },
    VehicleEntry { model: "tulip", make: "'72 DECLASSE", title: "TULIP", key: 0x3D45_E1E6_9EC0_9232 },
    VehicleEntry { model: "tulip2", make: "'78 DECLASSE", title: "TULIP M-100", key: 0x606B_3275_2096_2239 },
    VehicleEntry { model: "vamos", make: "'74 DECLASSE", title: "VAMOS", key: 0x4D2A_4F54_6914_F0A4 },
    VehicleEntry { model: "chino", make: "'65 DUNDREARY", title: "CHINO", key: 0x6B51_DDE7_9631_8472 },
    VehicleEntry { model: "phoenix", make: "'77 IMPONTE", title: "PHOENIX", key: 0x7D40_9A35_DAD5_745B },
    VehicleEntry { model: "ruiner", make: "'82 IMPONTE", title: "RUINER", key: 0xFD75_43F3_1248_CA3A },
    VehicleEntry { model: "deviant", make: "'72 SCHYSTER", title: "DEVIANT", key: 0xA647_6A75_8597_B199 },
    VehicleEntry { model: "transgressor", make: "'67", title: "TRANSGRESSOR", key: 0x7243_9F02_BA1A_9AC3 },
    VehicleEntry { model: "dominator", make: "VAPID", title: "DOMINATOR", key: 0x01A1_AE9A_B238_0F78 },
    VehicleEntry { model: "dominatorclassic", make: "'65 VAPID", title: "DOMINATOR", key: 0x5C47_1045_99AA_0B25 },
    VehicleEntry { model: "dominator9", make: "VAPID", title: "DOMINATOR GT", key: 0x72D7_BF7E_D381_CA0C },
];

const CAT_COUPES_SEDANS: &[VehicleEntry] = &[
    VehicleEntry { model: "emperor", make: "'85 ALBANY", title: "EMPEROR", key: 0x8DB3_B5E2_06EA_CA67 },
    VehicleEntry { model: "hermes", make: "'50 ALBANY", title: "HERMES", key: 0xD15B_07BA_93B8_16BD },
    VehicleEntry { model: "primo", make: "ALBANY", title: "PRIMO", key: 0x334A_71C4_C0F2_E29E },
    VehicleEntry { model: "vstr", make: "ALBANY", title: "V-STR", key: 0xFD47_A5EC_186F_2E11 },
    VehicleEntry { model: "paragon", make: "ASCOT", title: "PARAGON", key: 0xD97C_B42A_0C5C_C67D },
    VehicleEntry { model: "schafters", make: "BENEFACTOR", title: "SCHAFTER S", key: 0xFC18_BB00_1EEE_AB2F },
    VehicleEntry { model: "schafter3", make: "BENEFACTOR", title: "SCHAFTER V12", key: 0x503D_4B61_78ED_53FF },
    VehicleEntry { model: "schutzen", make: "BENEFACTOR", title: "SCHUTZEN", key: 0x2334_AD44_ED97_1FF4 },
    VehicleEntry { model: "greta", make: "BF", title: "GRETA", key: 0x1A57_DBC3_7E9F_7092 },
    VehicleEntry { model: "bogan", make: "BRAVADO", title: "BOGAN", key: 0xF2AE_22B4_FF88_4488 },
    VehicleEntry { model: "buffalo", make: "'07 BRAVADO", title: "BUFFALO", key: 0x4A10_7770_FE63_D53A },
    VehicleEntry { model: "buffalo6", make: "'19 BRAVADO", title: "BUFFALO", key: 0x006F_B871_5D52_8CAE },
    VehicleEntry { model: "jubilee", make: "BUCKINGHAM", title: "JUBILEE", key: 0xDFED_AFE6_AF05_44CA },
    VehicleEntry { model: "windsor2", make: "BUCKINGHAM", title: "WINDSOR DROP", key: 0xE35F_4C93_2B2E_9C3F },
    VehicleEntry { model: "raiden", make: "COIL", title: "RAIDEN", key: 0xF212_6B1F_E8E6_E83C },
    VehicleEntry { model: "akane", make: "DECLASSE", title: "AKANE", key: 0x81C1_7FD1_616D_25F4 },
    VehicleEntry { model: "meritlx", make: "'20 DECLASSE", title: "IMPALER", key: 0xD955_DFF6_2D34_D472 },
    VehicleEntry { model: "impaler5", make: "'95 DECLASSE", title: "IMPALER SZ", key: 0xA8F6_8CE7_E46E_0D83 },
    VehicleEntry { model: "vigero3", make: "DECLASSE", title: "VIGERO ZX CONVERTIBLE", key: 0x3003_4415_462A_23E1 },
    VehicleEntry { model: "blista2", make: "'85 DINKA", title: "BLISTA", key: 0x2C2A_ED8C_DC20_8C27 },
    VehicleEntry { model: "chavosxs", make: "DINKA", title: "CHAVOS XS", key: 0x08B5_2B6B_0C6D_8F2C },
    VehicleEntry { model: "sugoi", make: "DINKA", title: "SUGOI", key: 0x370B_E17E_0B6B_7ED5 },
    VehicleEntry { model: "arcturus", make: "'93 DUNDREARY", title: "ARCTURUS", key: 0x6CA9_6923_A869_BA29 },
    VehicleEntry { model: "sultan", make: "EMPEROR", title: "SULTAN", key: 0x17E4_7FD6_41C9_4862 },
    VehicleEntry { model: "vectre", make: "EMPEROR", title: "VECTRE", key: 0xCAD6_2DB3_5E82_D608 },
    VehicleEntry { model: "fr36", make: "FATHOM", title: "FR36", key: 0xD8AD_81C9_4214_C243 },
    VehicleEntry { model: "asterope2", make: "KARIN", title: "ASTEROPE GZ", key: 0x3E06_C578_06FD_ECD2 },
    VehicleEntry { model: "feroci", make: "'98 KARIN", title: "FEROCI", key: 0x0964_12BE_222F_408B },
    VehicleEntry { model: "futo", make: "'85 KARIN", title: "FUTO", key: 0x4C40_15FE_B328_AF2C },
    VehicleEntry { model: "intruder", make: "KARIN", title: "INTRUDER", key: 0xF859_BABF_BA96_80C7 },
    VehicleEntry { model: "penumbra", make: "MAIBATSU", title: "PENUMBRA", key: 0xF213_540D_1A44_A7F7 },
    VehicleEntry { model: "penumbraff", make: "'97 MAIBATSU", title: "PENUMBRA FF", key: 0xAB82_B7E1_69E2_278E },
    VehicleEntry { model: "drafter", make: "OBEY", title: "8F DRAFTER", key: 0x23C1_7EE8_ED35_894A },
    VehicleEntry { model: "animus", make: "OBEY", title: "ANIMUS", key: 0xDA58_F0E6_EFC4_0711 },
    VehicleEntry { model: "tailgater2", make: "OBEY", title: "TAILGATER S", key: 0x973E_6181_F0D8_79DD },
    VehicleEntry { model: "pmp700", make: "SCHYSTER", title: "PMP 700", key: 0x3907_B800_D618_0FB1 },
    VehicleEntry { model: "willard", make: "", title: "TRANSIENT", key: 0xB30F_87FE_30CA_5AC0 },
    VehicleEntry { model: "zion2", make: "UBERMACHT", title: "APOC", key: 0x460A_E9E4_BC79_92D1 },
    VehicleEntry { model: "cypher", make: "UBERMACHT", title: "CYPHER", key: 0x321B_763D_0586_6BAD },
    VehicleEntry { model: "dominator7", make: "VAPID", title: "DOMINATOR ASP", key: 0xC9B1_8CF6_B7CC_F553 },
    VehicleEntry { model: "hustler", make: "'32 VAPID", title: "HUSTLER", key: 0x2F81_C06C_C0A6_06B0 },
    VehicleEntry { model: "lowline", make: "VAPID", title: "LOWLINE", key: 0xE72C_8698_3FEF_4C16 },
    VehicleEntry { model: "slamvan", make: "'56 VAPID", title: "SLAMVAN", key: 0xC510_1D81_7A67_6095 },
    VehicleEntry { model: "stanier", make: "'98 VAPID", title: "STANIER", key: 0x7237_3068_D9E0_599E },
    VehicleEntry { model: "stanierg2", make: "VAPID", title: "STANIER G2", key: 0xBF0A_70C5_2349_C98F },
    VehicleEntry { model: "grouse", make: "'92 WILLARD", title: "GROUSE", key: 0xD9B8_ECE0_77B5_5D68 },
];

const CAT_SUVS_PICKUPS: &[VehicleEntry] = &[
    VehicleEntry { model: "cavalcade3", make: "ALBANY", title: "CAVALCADE XL", key: 0xE10E_C779_8610_3679 },
    VehicleEntry { model: "hellion", make: "'95 ANNIS", title: "HELLION", key: 0xFDF0_D712_CD97_F52C },
    VehicleEntry { model: "dubsta", make: "BENEFACTOR", title: "DUBSTA", key: 0x2E0B_7176_D197_8A5C },
    VehicleEntry { model: "xls", make: "BENEFACTOR", title: "XLS", key: 0x4BAA_0F62_2BBA_B2AD },
    VehicleEntry { model: "bison", make: "BRAVADO", title: "BISON", key: 0x81BD_C927_EE9C_8D03 },
    VehicleEntry { model: "bison1800", make: "BRAVADO", title: "BISON 1800", key: 0x0900_32E0_9079_F6FE },
    VehicleEntry { model: "bison3800", make: "BRAVADO", title: "BISON 3800", key: 0x8F3A_F4A6_D609_6AE5 },
    VehicleEntry { model: "bison900", make: "'95 BRAVADO", title: "BISON 900", key: 0x9F29_DF31_FB88_898F },
    VehicleEntry { model: "dorado", make: "BRAVADO", title: "DORADO", key: 0x109C_2715_0483_CB0F },
    VehicleEntry { model: "gresleyxt", make: "BRAVADO", title: "GRESLEY XT", key: 0x879E_06EC_BD25_69E2 },
    VehicleEntry { model: "crawler", make: "'82 CANIS", title: "CRAWLER", key: 0xAEBB_E86D_FF3F_AC68 },
    VehicleEntry { model: "kamacho", make: "CANIS", title: "KAMACHO", key: 0x42DC_813E_B4C3_3611 },
    VehicleEntry { model: "declasse500", make: "'55 DECLASSE", title: "BOBCAT 500", key: 0xB9B9_435D_F4F3_2CE5 },
    VehicleEntry { model: "bobcatxl", make: "'84 DECLASSE", title: "BOBCAT XL", key: 0x5003_005B_5D44_2414 },
    VehicleEntry { model: "granger", make: "DECLASSE", title: "GRANGER", key: 0x1226_EFAF_EE3C_CE80 },
    VehicleEntry { model: "granger3600lx", make: "DECLASSE", title: "GRANGER 3600LX", key: 0xEAA6_3C6E_490A_96D5 },
    VehicleEntry { model: "picador", make: "'72 DECLASSE", title: "PICADOR", key: 0x0BF6_0E40_7434_5147 },
    VehicleEntry { model: "rancher", make: "'86 DECLASSE", title: "RANCHER", key: 0xFDC2_3847_0353_3C75 },
    VehicleEntry { model: "walton", make: "'81 DECLASSE", title: "WALTON", key: 0xB74B_3DC9_EF39_491E },
    VehicleEntry { model: "yosemite", make: "'67 DECLASSE", title: "YOSEMITE", key: 0x3A3B_70BC_9FAE_DEE9 },
    VehicleEntry { model: "yosemite1500", make: "DECLASSE", title: "YOSEMITE 1500", key: 0x896C_98E9_E590_C2EB },
    VehicleEntry { model: "landstalker2", make: "DUNDREARY", title: "LANDSTALKER XL", key: 0x0969_E976_D376_E60B },
    VehicleEntry { model: "baller2", make: "GALLIVANTER", title: "BALLER", key: 0xAC66_DA55_BED1_EB5F },
    VehicleEntry { model: "baller8", make: "GALLIVANTER", title: "BALLER ST-D", key: 0x4099_2EE4_E6B8_203D },
    VehicleEntry { model: "allander", make: "KARIN", title: "ALLANDER", key: 0xF6A2_671D_B763_F034 },
    VehicleEntry { model: "contender", make: "KARIN", title: "CONTENDER", key: 0xDEAC_7974_8CD8_CB2C },
    VehicleEntry { model: "rebel", make: "'84 KARIN", title: "REBEL", key: 0xE6D0_23B8_48F1_A02C },
    VehicleEntry { model: "toros", make: "PEGASSI", title: "TOROS", key: 0xA018_97A6_CC17_886A },
    VehicleEntry { model: "astron", make: "PFISTER", title: "ASTRON", key: 0x2331_29AD_7F00_8CCF },
    VehicleEntry { model: "reblagts", make: "UBERMACHT", title: "REBLA GTS", key: 0x98DF_87F7_F6F8_963D },
    VehicleEntry { model: "aleutian", make: "VAPID", title: "ALEUTIAN", key: 0x96CE_D66C_2114_14ED },
    VehicleEntry { model: "caracara4x4", make: "VAPID", title: "CARACARA 4X4", key: 0x72FF_33CB_56CB_AFCB },
    VehicleEntry { model: "ganado", make: "'70 VAPID", title: "GANADO", key: 0x65A4_6D35_B8A9_CFAD },
    VehicleEntry { model: "montagne", make: "VAPID", title: "MONTAGNE", key: 0xAB8A_9425_D879_B1C4 },
    VehicleEntry { model: "montagnepu", make: "VAPID", title: "MONTAGNE PICKUP", key: 0xF872_5D4D_916C_3935 },
    VehicleEntry { model: "montagnexl", make: "VAPID", title: "MONTAGNE XL", key: 0xA50F_1E01_37DD_851F },
    VehicleEntry { model: "reclaimer", make: "VAPID", title: "RECLAIMER", key: 0x2C53_994D_504C_B073 },
    VehicleEntry { model: "reclaimerclassic", make: "'70 VAPID", title: "RECLAIMER", key: 0x272C_FEA2_B47C_0A26 },
    VehicleEntry { model: "riata", make: "VAPID", title: "RIATA", key: 0x1798_B68C_10F9_C5D6 },
    VehicleEntry { model: "riataclassic", make: "'70 VAPID", title: "RIATA", key: 0xFD9F_B602_2CD2_E727 },
    VehicleEntry { model: "sandking_4dr", make: "VAPID", title: "SANDKING XL", key: 0x5414_B212_485D_F7C9 },
    VehicleEntry { model: "sandkingxt", make: "VAPID", title: "SANDKING XT", key: 0x0BC3_14DB_3E5F_F14F },
];

const CAT_OFF_ROAD: &[VehicleEntry] = &[
    VehicleEntry { model: "bandito", make: "'77 BF", title: "BANDITO", key: 0xAE4C_6DB4_025A_B2FE },
    VehicleEntry { model: "bison4", make: "'95 BRAVADO", title: "BISON", key: 0x6034_E585_C058_FD02 },
    VehicleEntry { model: "swamp", make: "BRAVADO", title: "SWAMP BLASTER", key: 0x1064_EA86_4C37_F874 },
    VehicleEntry { model: "mesa", make: "CANIS", title: "MESA", key: 0xBFB1_B6CF_400D_352A },
    VehicleEntry { model: "verus", make: "DINKA", title: "VERUS", key: 0x4B82_320C_C529_3143 },
    VehicleEntry { model: "dominatorbuggy", make: "'67 DOMINATOR", title: "BUGGY", key: 0x10B5_62DE_C1E1_38AA },
    VehicleEntry { model: "wastelander", make: "HVY", title: "WASTELANDER", key: 0x37BB_C466_9497_0469 },
    VehicleEntry { model: "bfinjection4", make: "'73", title: "INJECTION", key: 0xE154_8070_616D_0EAA },
    VehicleEntry { model: "blast", make: "MER-CAN", title: "BLAST", key: 0xFDA9_BEA1_D416_F987 },
    VehicleEntry { model: "outlaw", make: "MER-CAN", title: "OUTLAW", key: 0x047F_7E80_7B40_7545 },
    VehicleEntry { model: "blazer4", make: "NAGASAKI", title: "STREET BLAZER", key: 0xF72D_3397_7C9E_3BBB },
    VehicleEntry { model: "marshall", make: "VAPID", title: "MARSHALL", key: 0x218E_D659_6DF2_B209 },
];

const CAT_VANS_BUSES: &[VehicleEntry] = &[
    VehicleEntry { model: "spritz", make: "BENEFACTOR", title: "SPRITZ", key: 0xCECE_28CC_3ED6_1D3E },
    VehicleEntry { model: "minivan", make: "BRAVADO", title: "SOJOURN", key: 0xAFB9_906D_03F7_6A66 },
    VehicleEntry { model: "youga2", make: "'74 BRAVADO", title: "YOUGA", key: 0x9694_FFEC_7633_9500 },
    VehicleEntry { model: "yougaxl", make: "'79 BRAVADO", title: "YOUGA XL", key: 0x96E1_80FB_D726_5F71 },
    VehicleEntry { model: "boxville", make: "BRUTE", title: "BOXVILLE", key: 0xEFBD_E46D_13A6_E565 },
    VehicleEntry { model: "rentalbus", make: "BRUTE", title: "RENTAL BUS", key: 0x8FDC_F2BD_589C_7CA0 },
    VehicleEntry { model: "taco", make: "BRUTE", title: "TACO VAN", key: 0x17CB_D268_6317_A450 },
    VehicleEntry { model: "bus2_dmg", make: "BUS", title: "(DAMAGED)", key: 0x0418_3F18_C5BB_63B7 },
    VehicleEntry { model: "bus2_frag", make: "BUS", title: "(WRECKED)", key: 0x8B94_5862_63CA_99C1 },
    VehicleEntry { model: "burrito", make: "'98 DECLASSE", title: "BURRITO", key: 0x6D2E_53BD_C086_7BE1 },
    VehicleEntry { model: "vivanite", make: "KARIN", title: "VIVANITE", key: 0xBCAF_15C8_4573_7BDD },
    VehicleEntry { model: "journey", make: "'78 OSPREY", title: "JOURNEY", key: 0x21D5_0613_07A2_8EDC },
    VehicleEntry { model: "rumpo", make: "VAPID", title: "RUMPO", key: 0xF1F7_FF01_F23F_E089 },
    VehicleEntry { model: "shifter", make: "VAPID", title: "SHIFTER", key: 0x72B5_1224_1F9B_B986 },
    VehicleEntry { model: "shuttle", make: "VAPID", title: "SHUTTLE", key: 0xC387_02A7_8B32_861B },
    VehicleEntry { model: "speedo", make: "VAPID", title: "SPEEDO", key: 0xFBE6_4412_FD71_2CE6 },
    VehicleEntry { model: "voyager", make: "", title: "VOYAGER", key: 0x2D3A_D15F_D56B_CBC0 },
    VehicleEntry { model: "airbus", make: "WHIFFLER", title: "AIRPORT BUS", key: 0xEEBA_E6AD_3830_E800 },
    VehicleEntry { model: "bus2", make: "WHIFFLER", title: "BUS", key: 0x684A_6B97_B6B0_AC27 },
    VehicleEntry { model: "coach", make: "WHIFFLER", title: "DASHOUND", key: 0x49BC_B0CD_2D5C_EE43 },
    VehicleEntry { model: "moocher", make: "'83 WILLARD", title: "MOOCHER", key: 0x071F_190F_26C0_24CC },
    VehicleEntry { model: "trotter", make: "'95 WILLARD", title: "TROTTER", key: 0x2559_BA9E_0E35_B891 },
];

const CAT_MOTORCYCLES: &[VehicleEntry] = &[
    VehicleEntry { model: "aphid", make: "BRAVADO", title: "APHID", key: 0x64C0_0B97_DCD6_5192 },
    VehicleEntry { model: "double", make: "DINKA", title: "DOUBLE-T", key: 0xBBE5_73F0_B7DA_49A8 },
    VehicleEntry { model: "enduro", make: "'72 DINKA", title: "ENDURO", key: 0xC638_8101_2176_A9D4 },
    VehicleEntry { model: "avarus", make: "LCC", title: "AVARUS", key: 0x94A0_AD09_2C47_0C9D },
    VehicleEntry { model: "manchez", make: "MAIBATSU", title: "MANCHEZ", key: 0x5021_84DC_CEAD_EC47 },
    VehicleEntry { model: "sanchez", make: "MAIBATSU", title: "SANCHEZ", key: 0x10D3_23D5_55AC_74DB },
    VehicleEntry { model: "carbonrs", make: "NAGASAKI", title: "CARBON RS", key: 0x736D_0698_0A83_4213 },
    VehicleEntry { model: "nimbe", make: "NAGASAKI", title: "NIMBE", key: 0xA4E8_29B7_E368_EF47 },
    VehicleEntry { model: "sfb1000", make: "NAGASAKI", title: "SFB 1000", key: 0x074C_429D_DE95_0BC5 },
    VehicleEntry { model: "alvinov1", make: "PRINCIPE", title: "ALVINO V1", key: 0x303F_CE14_BF76_7611 },
    VehicleEntry { model: "esskey", make: "PRINCIPE", title: "ESSKEY", key: 0x87B6_C9B7_09DD_0B2F },
    VehicleEntry { model: "lectro", make: "PRINCIPE", title: "LECTRO", key: 0x3E6C_5CF4_7EB6_609D },
    VehicleEntry { model: "pulsebike", make: "", title: "PULSEBIKE", key: 0x036F_E6FD_0A39_59A0 },
    VehicleEntry { model: "ragno", make: "TACI", title: "RAGNO", key: 0x5CC6_2112_F58B_4E42 },
    VehicleEntry { model: "fcr", make: "UBERMACHT", title: "FCR 1000", key: 0xC7F6_46CD_87F9_A2F4 },
    VehicleEntry { model: "cliffhanger", make: "'72 WESTERN", title: "CLIFFHANGER", key: 0x0664_E3EC_EF20_12C2 },
    VehicleEntry { model: "nightblade2", make: "WESTERN", title: "NIGHTBLADE", key: 0xA31E_FFE4_28B7_274C },
    VehicleEntry { model: "sovereign107", make: "WESTERN", title: "SOVEREIGN 107", key: 0x9E72_6DFF_C8D2_2DEC },
    VehicleEntry { model: "zombieb", make: "WESTERN", title: "ZOMBIE BOBBER", key: 0xABC6_A0AF_403D_7B74 },
];

const CAT_BICYCLES: &[VehicleEntry] = &[
    VehicleEntry { model: "mobilityscooter", make: "", title: "BOOMAZOOM", key: 0x3CBD_42C5_0F14_6E14 },
    VehicleEntry { model: "erode", make: "DEL", title: "PERRO ERODE", key: 0x80E3_E11F_E143_AFD4 },
    VehicleEntry { model: "scorcher", make: "DEL", title: "PERRO SCORCHER", key: 0xB8A9_409B_D69C_586C },
    VehicleEntry { model: "tribike", make: "ENDUREX", title: "AEROBIKE", key: 0xC688_6898_E7AA_E4AF },
    VehicleEntry { model: "eboost", make: "SHIFT-E", title: "FAN-E", key: 0x8EA8_FC10_3C51_3F9A },
    VehicleEntry { model: "bmx", make: "TUFF", title: "BMX", key: 0x70D5_4E4D_4361_6BCB },
    VehicleEntry { model: "cruiser", make: "WALTER", title: "CRUISER", key: 0xC90B_5928_E300_DA7F },
    VehicleEntry { model: "crusher", make: "WALTER", title: "CRUSHER", key: 0x4750_05FA_8339_4E3E },
    VehicleEntry { model: "lombike", make: "WALTER", title: "LOMBIKE", key: 0x51FE_2129_8AB0_8763 },
    VehicleEntry { model: "wheelchair", make: "", title: "WHEELCHAIR", key: 0x7F65_8022_2551_992E },
];

const CAT_BOATS: &[VehicleEntry] = &[
    VehicleEntry { model: "airgator", make: "AIRGATOR", title: "AIRBOAT 09", key: 0x1088_0FEC_5B24_5C35 },
    VehicleEntry { model: "blade500", make: "BLADE", title: "500", key: 0x0AF5_430C_4343_839E },
    VehicleEntry { model: "bombora", make: "BOMBORA", title: "S23 CCS", key: 0xC82C_4ABA_AC78_97A2 },
    VehicleEntry { model: "calder", make: "CALDER", title: "CB69", key: 0x7929_BE79_8B1D_0469 },
    VehicleEntry { model: "dibnah", make: "CALDER", title: "DIBNAH", key: 0x253F_4593_66E7_DC59 },
    VehicleEntry { model: "marquis", make: "CALDER", title: "MARQUIS", key: 0xBACE_FD45_7E06_5833 },
    VehicleEntry { model: "shasa", make: "CALDER", title: "SHASA", key: 0x5942_8F74_A4FF_74E6 },
    VehicleEntry { model: "torlan", make: "CALDER", title: "TORLAN", key: 0x132A_A45A_E110_FEDB },
    VehicleEntry { model: "yakuruna", make: "CALDER", title: "YAKURUNA", key: 0x13BE_53D0_08CE_965F },
    VehicleEntry { model: "clarion", make: "", title: "CLARION", key: 0xE8C6_6FF6_F335_D9C2 },
    VehicleEntry { model: "kayak", make: "CREST", title: "KAYAK", key: 0x5904_17B3_0B28_3C70 },
    VehicleEntry { model: "dinghy", make: "DINGUS", title: "COMO", key: 0xCA0D_7CD2_9165_7C2A },
    VehicleEntry { model: "nepa", make: "DINGUS", title: "NEPA", key: 0x32C2_9D59_D28A_CF7A },
    VehicleEntry { model: "flatdeck", make: "HULLS", title: "FLATDECK", key: 0xC5BD_5234_49A9_3C6F },
    VehicleEntry { model: "pontoon", make: "HULLS", title: "PONTOON", key: 0x7864_97C0_8FD0_81F8 },
    VehicleEntry { model: "seacab", make: "HULLS", title: "SEACAB", key: 0x0040_8EAD_CA42_BEF4 },
    VehicleEntry { model: "seashark", make: "", title: "HYDROBLAST", key: 0x22E9_AE3C_D4DC_5EFF },
    VehicleEntry { model: "inflatableflamingo", make: "INFLATABLE", title: "FLAMINGO", key: 0x3B2B_1267_72B9_9471 },
    VehicleEntry { model: "inflatabletowring", make: "INFLATABLE", title: "TOWRING", key: 0xB65A_13C5_89DA_A389 },
    VehicleEntry { model: "lurepredator", make: "", title: "L35P", key: 0x4788_466D_317A_C90C },
    VehicleEntry { model: "skivvy", make: "LURE", title: "PREDATOR L20S", key: 0xAF87_F685_2466_0D3C },
    VehicleEntry { model: "tao", make: "NAGASAKI", title: "TAO", key: 0xFA7E_8F53_2979_07DC },
    VehicleEntry { model: "cretacean", make: "RUGGER", title: "CRETACEAN", key: 0xEB82_3EA1_DAEE_0460 },
    VehicleEntry { model: "fortune", make: "RUGGER", title: "FORTUNE", key: 0x14B8_68D4_1CBF_2B96 },
    VehicleEntry { model: "hemming", make: "RUGGER", title: "HEMMING", key: 0x743D_62FA_BE07_D567 },
    VehicleEntry { model: "rhode", make: "RUGGER", title: "RHODE", key: 0x9B5F_FA9D_722E_F2D7 },
    VehicleEntry { model: "seaenchantress", make: "SEA", title: "ENCHANTRESS", key: 0x1D60_7A69_053F_1E1D },
    VehicleEntry { model: "azure", make: "SEASHARK", title: "AZURE", key: 0x56A1_339A_B42C_C155 },
    VehicleEntry { model: "sedna", make: "SEASHARK", title: "SEDNA", key: 0x5C11_A6E0_1395_A464 },
    VehicleEntry { model: "squalo", make: "SHITZU", title: "SQUALO", key: 0x1894_B0C6_83E7_E218 },
    VehicleEntry { model: "speeder700gt", make: "SPEEDER", title: "700 GT", key: 0xEED9_24E1_31E0_F119 },
];

const CAT_HELICOPTERS: &[VehicleEntry] = &[
    VehicleEntry { model: "buzzard", make: "BOTTCHER", title: "BUZZARD", key: 0x964E_35F7_7D2E_6F77 },
    VehicleEntry { model: "maverick", make: "BUCKINGHAM", title: "MAVERICK", key: 0x7261_F9EA_A39B_720E },
    VehicleEntry { model: "swift", make: "BUCKINGHAM", title: "SWIFT", key: 0x82DB_2B6C_2C21_A79A },
    VehicleEntry { model: "volatus", make: "BUCKINGHAM", title: "VOLATUS", key: 0xD1AC_77F0_E14D_BC67 },
    VehicleEntry { model: "seasparrow", make: "NAGASAKI", title: "SEA SPARROW", key: 0xA71A_14DE_62AB_C578 },
    VehicleEntry { model: "supervolito", make: "", title: "SUPERVOLITO", key: 0x1B71_D290_1009_EB57 },
];

const CAT_PLANES: &[VehicleEntry] = &[
    VehicleEntry { model: "jet2", make: "BOTTCHER", title: "015A", key: 0xC4B9_3568_5524_5200 },
    VehicleEntry { model: "jet", make: "BOTTCHER", title: "020", key: 0x719E_595B_D68E_4625 },
    VehicleEntry { model: "duster", make: "BOTTCHER", title: "DUSTER", key: 0xA445_99A2_25B9_44EE },
    VehicleEntry { model: "shamal", make: "BUCKINGHAM", title: "SHAMAL", key: 0xA12D_0ADF_B58E_0BC1 },
    VehicleEntry { model: "dzy200", make: "DZY", title: "200", key: 0xA63B_AA8E_11CB_BCFF },
    VehicleEntry { model: "dzy80", make: "DZY", title: "80", key: 0x8262_6DC5_93D0_A997 },
    VehicleEntry { model: "duster2", make: "LAPWING", title: "300-H", key: 0x0170_7A89_3E97_0344 },
    VehicleEntry { model: "mallard", make: "LAPWING", title: "MALLARD", key: 0xF9C6_1F0E_9075_2BED },
    VehicleEntry { model: "mammatus", make: "LAPWING", title: "MAMMATUS", key: 0x67A1_CBFE_0ADD_FD54 },
    VehicleEntry { model: "nimbus", make: "LAPWING", title: "NIMBUS", key: 0xE083_1068_7813_3705 },
    VehicleEntry { model: "dodo", make: "MAMMOTH", title: "DODO", key: 0xAFBE_2516_20DA_F34D },
    VehicleEntry { model: "216cstreamer", make: "STREAMER", title: "216-C", key: 0xA10B_B1F7_EDA7_D841 },
];

const CAT_EMERGENCY_MILITARY: &[VehicleEntry] = &[
    VehicleEntry { model: "riot", make: "BRUTE", title: "POLICE RIOT", key: 0x0BB9_FDEF_C4BD_E3DB },
    VehicleEntry { model: "polmav", make: "BUCKINGHAM", title: "POLICE MAVERICK", key: 0x58FC_7079_F9A3_0ABA },
    VehicleEntry { model: "valkyrie", make: "BUCKINGHAM", title: "VALKYRIE", key: 0x8BE7_2B31_90F3_264E },
    VehicleEntry { model: "crake", make: "DECKER", title: "CRAKE", key: 0x785D_0AEF_E4DF_ABBB },
    VehicleEntry { model: "ambulance", make: "DECLASSE", title: "AMBULANCE", key: 0x3B06_70BE_A710_2573 },
    VehicleEntry { model: "coastguard", make: "DINGUS", title: "GARDA", key: 0x12AD_0BEC_CB5D_E87C },
    VehicleEntry { model: "apc", make: "HAUNERS", title: "APC", key: 0x3E44_C05A_19E2_EBBD },
    VehicleEntry { model: "brigade", make: "HAUNERS", title: "BRIGADE", key: 0x813B_4B53_0E46_3889 },
    VehicleEntry { model: "cargobob", make: "HAUNERS", title: "CARGOBOB", key: 0x2716_9B29_EB40_B641 },
    VehicleEntry { model: "lazer", make: "HAUNERS", title: "P-996 LAZER", key: 0x6C00_88BE_0B14_40A1 },
    VehicleEntry { model: "rhino", make: "HAUNERS", title: "RHINO TANK", key: 0x833F_7939_ECB6_A4E3 },
    VehicleEntry { model: "ridgway", make: "HAUNERS", title: "RIDGWAY", key: 0x4F0A_932D_E35A_0E73 },
    VehicleEntry { model: "ambulance2", make: "INTERSTATE", title: "AMBULANCE", key: 0x4987_C27A_FC04_1E6D },
    VehicleEntry { model: "stockade", make: "'99 INTERSTATE", title: "STOCKADE", key: 0xBD61_21AD_5672_9DC4 },
    VehicleEntry { model: "patriot3", make: "'92 MAMMOTH", title: "PATRIOT", key: 0x4F97_3E5E_2320_1EB3 },
    VehicleEntry { model: "firetruk2", make: "MTL", title: "PUMPER", key: 0x9F17_4535_F077_6A5B },
];

const CAT_INDUSTRIAL_UTILITY: &[VehicleEntry] = &[
    VehicleEntry { model: "digger", make: "B3000", title: "EXCAVATOR", key: 0xC5D7_B9CD_1CA9_D5DE },
    VehicleEntry { model: "baletrailer", make: "BALE", title: "TRAILER", key: 0x36A5_5933_34CF_0B3A },
    VehicleEntry { model: "ripley", make: "BRUTE", title: "RIPLEY", key: 0x61E7_A0A5_901B_7F5C },
    VehicleEntry { model: "biff", make: "CARTRIGHT", title: "BIFF", key: 0xDDEF_8843_112B_2F92 },
    VehicleEntry { model: "hauler", make: "CARTRIGHT", title: "HAULER", key: 0xA2D9_8D0B_FF75_BABB },
    VehicleEntry { model: "tiptruck", make: "DECLASSE", title: "D7700", key: 0x8164_1535_832F_BD74 },
    VehicleEntry { model: "dump", make: "", title: "DUMP", key: 0x14A5_04B2_366C_4081 },
    VehicleEntry { model: "furrowtc2350", make: "FURROW", title: "TC 2350", key: 0xEF09_B242_B682_B9A9 },
    VehicleEntry { model: "graintrailer", make: "GRAIN", title: "TRAILER", key: 0xE629_C671_9A92_536F },
    VehicleEntry { model: "airtug", make: "HVY", title: "AIRTUG", key: 0xF5CC_DB99_2CA0_BFD0 },
    VehicleEntry { model: "bulldozer", make: "HVY", title: "BULLDOZER", key: 0xDB43_99E4_3A1C_19DE },
    VehicleEntry { model: "benson", make: "'97 INTERSTATE", title: "BENSON", key: 0xB1AA_BBE3_79E6_C06B },
    VehicleEntry { model: "towtruck", make: "'80 INTERSTATE", title: "YANKEE", key: 0x3F0D_910B_190D_B6FC },
    VehicleEntry { model: "tractor2", make: "'99 JACK", title: "SHEEPE FIELDMASTER", key: 0x3849_76E3_228F_B145 },
    VehicleEntry { model: "mb210", make: "JOBUILT", title: "MB2-10", key: 0x449A_8943_A9DA_8B26 },
    VehicleEntry { model: "phantom3", make: "'81 JOBUILT", title: "PHANTOM CUSTOM", key: 0xEFA1_6C1F_C306_C197 },
    VehicleEntry { model: "rubble", make: "JOBUILT", title: "RUBBLE", key: 0xA8E5_B3B7_5595_F855 },
    VehicleEntry { model: "forklift", make: "", title: "LIFTA", key: 0x1E24_E10B_AA8F_013A },
    VehicleEntry { model: "caddy", make: "MAIBATSU", title: "CADDY", key: 0x7859_CDC2_6928_CE2D },
    VehicleEntry { model: "caddy2", make: "'82 MAIBATSU", title: "CADDY", key: 0xB961_DE72_C18E_DF77 },
    VehicleEntry { model: "iota", make: "MAIBATSU", title: "IOTA", key: 0x585D_8E38_D55E_D8B4 },
    VehicleEntry { model: "mule", make: "MAIBATSU", title: "MULE", key: 0x2E5F_37F8_732E_594F },
    VehicleEntry { model: "crane", make: "MTL", title: "CR5013", key: 0xF930_24C9_90FA_5BEE },
    VehicleEntry { model: "packer", make: "MTL", title: "PACKER", key: 0xD9DF_B2A3_3DCC_6CD0 },
    VehicleEntry { model: "muckspreader", make: "", title: "MUCKER", key: 0xF348_2F1C_2BBA_4F6F },
    VehicleEntry { model: "sprayer", make: "", title: "SPRAYER", key: 0x87B4_C6DC_5B0F_23AE },
    VehicleEntry { model: "spreader", make: "", title: "SPREADER", key: 0x9308_1C85_322F_5E40 },
    VehicleEntry { model: "telehandler", make: "TH42", title: "TELEHANDLER", key: 0xE335_F173_8A07_3FEB },
    VehicleEntry { model: "golfcarthotrod", make: "'32 VAPID", title: "GOLFER", key: 0xB59F_FDA0_14CF_5C1A },
    VehicleEntry { model: "guardiantx2", make: "VAPID", title: "GUARDIAN TX2", key: 0xA3BA_78A1_19B7_3731 },
];

const CAT_TRAILERS_TRAINS: &[VehicleEntry] = &[
    VehicleEntry { model: "traileradvert", make: "ADVERT", title: "TRAILER", key: 0x8121_59B6_3354_BDF5 },
    VehicleEntry { model: "airmule", make: "", title: "AIRMULE", key: 0x36D5_B35F_2DB4_DECF },
    VehicleEntry { model: "train", make: "AML", title: "205", key: 0xB93E_52D4_DD90_36FF },
    VehicleEntry { model: "traincar2", make: "AML", title: "C2", key: 0x2B33_B068_0B74_5963 },
    VehicleEntry { model: "trailerbaggage1", make: "BAGGAGE", title: "TRAILER 1", key: 0x9541_9D13_0DB9_CFC8 },
    VehicleEntry { model: "trailerbaggage2", make: "BAGGAGE", title: "TRAILER 2", key: 0x5206_C866_C9A1_2887 },
    VehicleEntry { model: "trailerboats1", make: "BOAT", title: "TRAILER 1", key: 0xC604_6E50_D9AA_B079 },
    VehicleEntry { model: "trailerboats2", make: "BOAT", title: "TRAILER 2", key: 0xB237_161F_01B3_A9AD },
    VehicleEntry { model: "trailerboats3", make: "BOAT", title: "TRAILER 3", key: 0x3D4C_96A3_B2BD_14FE },
    VehicleEntry { model: "trailerboats4", make: "BOAT", title: "TRAILER 4", key: 0x5E5E_5958_D4AD_69D2 },
    VehicleEntry { model: "trailerboats5", make: "BOAT", title: "TRAILER 5", key: 0xE9C2_0F73_6C4E_CA84 },
    VehicleEntry { model: "trailerbox", make: "BOX", title: "TRAILER", key: 0x8AB3_B730_A31F_A764 },
    VehicleEntry { model: "trailercar", make: "CAR", title: "TRAILER", key: 0x1AE7_FB94_02B1_9C09 },
    VehicleEntry { model: "trailerfood", make: "FOOD", title: "TRAILER", key: 0xC7D1_1853_C8F8_DDBD },
    VehicleEntry { model: "freightcar", make: "FREIGHT", title: "CAR", key: 0x9D6C_E814_87AA_FE39 },
    VehicleEntry { model: "freightgrain", make: "FREIGHT", title: "CONTAINER", key: 0x6478_4D26_585B_4C19 },
    VehicleEntry { model: "freighttrailer", make: "FREIGHT", title: "TRAILER", key: 0x1D8B_67FC_5923_E749 },
    VehicleEntry { model: "freight", make: "FREIGHT", title: "TRAIN", key: 0x9C1E_F98E_53D9_15CF },
    VehicleEntry { model: "trailerfuel", make: "FUEL", title: "TRAILER", key: 0x4B07_DB89_65F3_9AB4 },
    VehicleEntry { model: "trailergenerator", make: "GENERATOR", title: "TRAILER", key: 0x4828_42F9_30E9_CB85 },
    VehicleEntry { model: "trailergooseneck", make: "GOOSENECK", title: "TRAILER", key: 0x524E_E43F_2896_3650 },
    VehicleEntry { model: "trailerjetfuel", make: "JET", title: "FUEL TRAILER", key: 0xDB8C_B92A_4CBA_3353 },
    VehicleEntry { model: "trailerlivestock", make: "LIVESTOCK", title: "TRAILER", key: 0x590D_9A86_2B15_0F3B },
    VehicleEntry { model: "metromule", make: "", title: "METROMULE", key: 0xFC6D_3606_FCE5_C4B4 },
    VehicleEntry { model: "metrotrain2", make: "", title: "METROTRAIN", key: 0x0D9C_A116_D9C1_B64A },
    VehicleEntry { model: "trailermotorbike", make: "MOTORBIKE", title: "TRAILER", key: 0xDDAE_B6DE_B3F0_CBDA },
    VehicleEntry { model: "quadtrailer", make: "QUAD", title: "TRAILER", key: 0x2E60_77A8_514A_5F6C },
    VehicleEntry { model: "trailersmall", make: "SMALL", title: "TRAILER", key: 0x7D26_ACDB_D3BC_B481 },
    VehicleEntry { model: "trailersmoker", make: "SMOKER", title: "TRAILER", key: 0xFD51_227D_82AD_B62F },
    VehicleEntry { model: "trailertip", make: "TIPPER", title: "TRAILER", key: 0x8FFF_5E42_7EB5_B1CE },
    VehicleEntry { model: "tankercar", make: "", title: "TR5000", key: 0xDDED_95FD_84DE_C483 },
    VehicleEntry { model: "trailers", make: "", title: "TRAILERS", key: 0xFE29_572E_616C_25AD },
    VehicleEntry { model: "traileruld1", make: "ULD", title: "TRAILER 1", key: 0x8970_C692_A0DA_E75C },
    VehicleEntry { model: "traileruld2", make: "ULD", title: "TRAILER 2", key: 0x15A0_62E3_FD99_3486 },
    VehicleEntry { model: "trailerwyman", make: "WYMAN", title: "TRAILER", key: 0x7B4E_1D9F_1CB8_5552 },
];

pub const CATEGORIES: &[CategoryDef] = &[
    CategoryDef {
        id: "super",
        label: "SUPER",
        accent_top: [0.95, 0.22, 0.56, 0.92],
        accent_bottom: [0.30, 0.05, 0.24, 0.96],
        vehicles: CAT_SUPER,
    },
    CategoryDef {
        id: "sports",
        label: "SPORTS",
        accent_top: [0.16, 0.48, 0.88, 0.92],
        accent_bottom: [0.04, 0.10, 0.24, 0.96],
        vehicles: CAT_SPORTS,
    },
    CategoryDef {
        id: "classics",
        label: "SPORTS CLASSICS",
        accent_top: [0.84, 0.24, 0.28, 0.92],
        accent_bottom: [0.20, 0.04, 0.06, 0.96],
        vehicles: CAT_CLASSICS,
    },
    CategoryDef {
        id: "muscle",
        label: "MUSCLE",
        accent_top: [0.82, 0.44, 0.16, 0.92],
        accent_bottom: [0.18, 0.08, 0.04, 0.96],
        vehicles: CAT_MUSCLE,
    },
    CategoryDef {
        id: "coupes-sedans",
        label: "COUPES & SEDANS",
        accent_top: [0.22, 0.62, 0.72, 0.92],
        accent_bottom: [0.05, 0.14, 0.20, 0.96],
        vehicles: CAT_COUPES_SEDANS,
    },
    CategoryDef {
        id: "suvs-pickups",
        label: "SUVS & PICKUPS",
        accent_top: [0.28, 0.62, 0.34, 0.92],
        accent_bottom: [0.06, 0.16, 0.08, 0.96],
        vehicles: CAT_SUVS_PICKUPS,
    },
    CategoryDef {
        id: "off-road",
        label: "OFF-ROAD",
        accent_top: [0.62, 0.48, 0.20, 0.92],
        accent_bottom: [0.16, 0.11, 0.04, 0.96],
        vehicles: CAT_OFF_ROAD,
    },
    CategoryDef {
        id: "vans-buses",
        label: "VANS & BUSES",
        accent_top: [0.45, 0.52, 0.62, 0.92],
        accent_bottom: [0.10, 0.12, 0.16, 0.96],
        vehicles: CAT_VANS_BUSES,
    },
    CategoryDef {
        id: "motorcycles",
        label: "MOTORCYCLES",
        accent_top: [0.64, 0.26, 0.86, 0.92],
        accent_bottom: [0.14, 0.05, 0.24, 0.96],
        vehicles: CAT_MOTORCYCLES,
    },
    CategoryDef {
        id: "bicycles",
        label: "BICYCLES",
        accent_top: [0.20, 0.78, 0.62, 0.92],
        accent_bottom: [0.04, 0.18, 0.14, 0.96],
        vehicles: CAT_BICYCLES,
    },
    CategoryDef {
        id: "boats",
        label: "BOATS",
        accent_top: [0.12, 0.66, 0.70, 0.92],
        accent_bottom: [0.04, 0.16, 0.20, 0.96],
        vehicles: CAT_BOATS,
    },
    CategoryDef {
        id: "helicopters",
        label: "HELICOPTERS",
        accent_top: [0.34, 0.44, 0.56, 0.92],
        accent_bottom: [0.08, 0.11, 0.16, 0.96],
        vehicles: CAT_HELICOPTERS,
    },
    CategoryDef {
        id: "planes",
        label: "PLANES",
        accent_top: [0.20, 0.58, 0.82, 0.92],
        accent_bottom: [0.05, 0.12, 0.22, 0.96],
        vehicles: CAT_PLANES,
    },
    CategoryDef {
        id: "emergency-military",
        label: "EMERGENCY & MILITARY",
        accent_top: [0.30, 0.36, 0.78, 0.92],
        accent_bottom: [0.06, 0.08, 0.20, 0.96],
        vehicles: CAT_EMERGENCY_MILITARY,
    },
    CategoryDef {
        id: "industrial-utility",
        label: "INDUSTRIAL & UTILITY",
        accent_top: [0.78, 0.62, 0.18, 0.92],
        accent_bottom: [0.18, 0.14, 0.04, 0.96],
        vehicles: CAT_INDUSTRIAL_UTILITY,
    },
    CategoryDef {
        id: "trailers-trains",
        label: "TRAILERS & TRAINS",
        accent_top: [0.52, 0.40, 0.66, 0.92],
        accent_bottom: [0.12, 0.09, 0.16, 0.96],
        vehicles: CAT_TRAILERS_TRAINS,
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use pengvin_mod::vehicles::{VEHICLES, vehicle_by_model};
    use std::collections::HashSet;

    #[test]
    fn catalog_is_every_vehicle_in_the_game_exactly_once() {
        let mut seen = HashSet::new();
        let mut total = 0usize;
        for cat in CATEGORIES {
            assert!(!cat.vehicles.is_empty(), "empty category {}", cat.id);
            for v in cat.vehicles {
                assert!(seen.insert(v.model), "duplicate model {}", v.model);
                let sdk = vehicle_by_model(v.model)
                    .unwrap_or_else(|| panic!("model {} missing from SDK", v.model));
                assert_eq!(sdk.key, v.key, "hash mismatch for {}", v.model);
                total += 1;
            }
        }
        // Nothing hidden, nothing unlocked-only: the whole roster.
        assert_eq!(total, VEHICLES.len());
        for sdk in VEHICLES {
            assert!(seen.contains(sdk.model), "missing {}", sdk.model);
        }
    }

    #[test]
    fn trucks_and_pickups_have_a_category() {
        let cat = CATEGORIES
            .iter()
            .find(|c| c.id == "suvs-pickups")
            .expect("SUVs & Pickups category");
        assert!(cat.vehicles.len() > 30);
    }

    #[test]
    fn tune_cards_contain_only_repair_and_wash() {
        assert_eq!(TUNE_CARDS.len(), 2);
        assert_eq!(TUNE_CARDS[0].action, TuneAction::Repair);
        assert_eq!(TUNE_CARDS[1].action, TuneAction::Wash);
    }
}

