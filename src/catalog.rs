use serde::Serialize;

pub const PC_REVISION: &str = "8a24047fbce8915993804e7819f4df4fa591551f";
pub const SWITCH_REVISION: &str = "855b9dc9600f12b306fefa38e4b90ea0b4fe0975";

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Reward {
    Piece,
    Container,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize)]
pub enum Field {
    #[serde(rename = "weekEventReg")]
    Week,
    #[serde(rename = "permanentSceneFlags.collectible")]
    Collectible,
    #[serde(rename = "permanentSceneFlags.switch0")]
    Switch0,
}

#[derive(Debug, Serialize)]
pub struct Rule {
    pub id: &'static str,
    pub name: &'static str,
    pub reward: Reward,
    pub field: Field,
    pub index: usize,
    pub mask: u32,
    pub scene: &'static str,
    pub flag: &'static str,
    pub survives_song_of_time: bool,
}

macro_rules! rule {
    ($id:literal, $name:literal, $reward:ident, $field:ident, $index:literal, $mask:literal,
     $scene:literal, $flag:literal) => {
        Rule {
            id: $id,
            name: $name,
            reward: Reward::$reward,
            field: Field::$field,
            index: $index,
            mask: $mask,
            scene: $scene,
            flag: $flag,
            survives_song_of_time: true,
        }
    };
}

pub static RULES: &[Rule] = &[
    rule!(
        "ancient-castle-of-ikana-piece-of-heart",
        "Ancient Castle Of Ikana Piece Of Heart",
        Piece,
        Collectible,
        29,
        0x400,
        "SCENE_CASTLE",
        "0x0A"
    ),
    rule!(
        "beneath-the-graveyard-piece-of-heart",
        "Beneath The Graveyard Piece Of Heart",
        Piece,
        Collectible,
        12,
        0x80000000,
        "SCENE_HAKASHITA",
        "0x1F"
    ),
    rule!(
        "clock-town-east-honey-darling-all-days",
        "Clock Town East Honey Darling All Days",
        Piece,
        Week,
        22,
        0x80,
        "SCENE_BOWLING",
        "WEEKEVENTREG_RECEIVED_HONEY_AND_DARLING_HEART_PIECE"
    ),
    rule!(
        "clock-town-east-shooting-gallery-perfect-score",
        "Clock Town East Shooting Gallery Perfect Score",
        Piece,
        Week,
        32,
        0x4,
        "SCENE_SYATEKI_MIZU",
        "WEEKEVENTREG_RECEIVED_TOWN_SHOOTING_GALLERY_HEART_PIECE"
    ),
    rule!(
        "clock-town-east-treasure-chest-game-goron",
        "Clock Town East Treasure Chest Game Goron",
        Piece,
        Switch0,
        23,
        0x2,
        "SCENE_TAKARAYA",
        "0x01"
    ),
    rule!(
        "clock-town-north-tree-piece-of-heart",
        "Clock Town North Tree Piece Of Heart",
        Piece,
        Collectible,
        110,
        0x400,
        "SCENE_BACKTOWN",
        "0x0A"
    ),
    rule!(
        "clock-town-postbox",
        "Clock Town Postbox",
        Piece,
        Week,
        81,
        0x8,
        "SCENE_CLOCKTOWER",
        "WEEKEVENTREG_81_08"
    ),
    rule!(
        "clock-town-south-platform-piece-of-heart",
        "Clock Town South Platform Piece Of Heart",
        Piece,
        Collectible,
        111,
        0x400,
        "SCENE_CLOCKTOWER",
        "0x0A"
    ),
    rule!(
        "clock-town-west-bank-piece-of-heart",
        "Clock Town West Bank Piece Of Heart",
        Piece,
        Week,
        59,
        0x8,
        "SCENE_ICHIBA",
        "WEEKEVENTREG_RECEIVED_BANK_HEART_PIECE"
    ),
    rule!(
        "clock-town-west-postman-minigame",
        "Clock Town West Postman Minigame",
        Piece,
        Week,
        77,
        0x1,
        "SCENE_POSTHOUSE",
        "WEEKEVENTREG_RECEIVED_POSTMAN_COUNTING_GAME_HEART_PIECE"
    ),
    rule!(
        "clock-town-west-sisters-piece-of-heart",
        "Clock Town West Sisters Piece Of Heart",
        Piece,
        Week,
        75,
        0x80,
        "SCENE_ICHIBA",
        "WEEKEVENTREG_RECEIVED_ROSA_SISTERS_HEART_PIECE"
    ),
    rule!(
        "deku-palace-piece-of-heart",
        "Deku Palace Piece Of Heart",
        Piece,
        Collectible,
        43,
        0x40000000,
        "SCENE_22DEKUCITY",
        "0x1E"
    ),
    rule!(
        "deku-playground-all-days",
        "Deku Playground All Days",
        Piece,
        Week,
        14,
        0x80,
        "SCENE_DEKUTES",
        "WEEKEVENTREG_RECEIVED_DEKU_PLAYGROUND_HEART_PIECE"
    ),
    rule!(
        "doggy-racetrack-piece-of-heart",
        "Doggy Racetrack Piece Of Heart",
        Piece,
        Week,
        8,
        0x20,
        "SCENE_F01_B",
        "WEEKEVENTREG_RECEIVED_DOGGY_RACETRACK_HEART_PIECE"
    ),
    rule!(
        "goron-village-piece-of-heart",
        "Goron Village Piece Of Heart",
        Piece,
        Collectible,
        77,
        0x40000000,
        "SCENE_11GORONNOSATO",
        "0x1E"
    ),
    rule!(
        "great-bay-coast-fisherman-minigame",
        "Great Bay Coast Fisherman Minigame",
        Piece,
        Week,
        82,
        0x10,
        "SCENE_30GYOSON",
        "WEEKEVENTREG_RECEIVED_FISHERMANS_JUMPING_GAME_HEART_PIECE"
    ),
    rule!(
        "great-bay-coast-marine-lab-fish-piece-of-heart",
        "Great Bay Coast Marine Lab Fish Piece Of Heart",
        Piece,
        Week,
        56,
        0x2,
        "SCENE_LABO",
        "WEEKEVENTREG_RECEIVED_MARINE_RESEARCH_LAB_FISH_HEART_PIECE"
    ),
    rule!(
        "great-bay-coast-piece-of-heart",
        "Great Bay Coast Piece Of Heart",
        Piece,
        Collectible,
        55,
        0x20,
        "SCENE_30GYOSON",
        "0x05"
    ),
    rule!(
        "great-bay-temple-boss-heart-container",
        "Great Bay Temple Boss Heart Container",
        Container,
        Collectible,
        95,
        0x80000000,
        "SCENE_SEA_BS",
        "0x1F"
    ),
    rule!(
        "ikana-canyon-ghost-hut-piece-of-heart",
        "Ikana Canyon Ghost Hut Piece Of Heart",
        Piece,
        Week,
        54,
        0x40,
        "SCENE_TOUGITES",
        "WEEKEVENTREG_RECEIVED_SPIRIT_HOUSE_HEART_PIECE"
    ),
    rule!(
        "ikana-canyon-scrub-piece-of-heart",
        "Ikana Canyon Scrub Piece Of Heart",
        Piece,
        Collectible,
        19,
        0x40000000,
        "SCENE_IKANA",
        "0x1E"
    ),
    rule!(
        "keaton-quiz-piece-of-heart",
        "Keaton Quiz Piece of Heart",
        Piece,
        Week,
        79,
        0x80,
        "SCENE_BACKTOWN",
        "WEEKEVENTREG_RECEIVED_KEATON_HEART_PIECE"
    ),
    rule!(
        "mayors-office-piece-of-heart",
        "Mayor's Office Piece Of Heart",
        Piece,
        Week,
        60,
        0x10,
        "SCENE_SONCHONOIE",
        "WEEKEVENTREG_RECEIVED_MAYOR_HEART_PIECE"
    ),
    rule!(
        "moon-trial-deku-piece-of-heart",
        "Moon Trial Deku Piece Of Heart",
        Piece,
        Collectible,
        42,
        0x2,
        "SCENE_LAST_DEKU",
        "0x01"
    ),
    rule!(
        "moon-trial-goron-piece-of-heart",
        "Moon Trial Goron Piece Of Heart",
        Piece,
        Collectible,
        63,
        0x2,
        "SCENE_LAST_GORON",
        "0x01"
    ),
    rule!(
        "moon-trial-link-piece-of-heart",
        "Moon Trial Link Piece Of Heart",
        Piece,
        Collectible,
        102,
        0x2,
        "SCENE_LAST_LINK",
        "0x01"
    ),
    rule!(
        "moon-trial-zora-piece-of-heart",
        "Moon Trial Zora Piece Of Heart",
        Piece,
        Collectible,
        71,
        0x2,
        "SCENE_LAST_ZORA",
        "0x01"
    ),
    rule!(
        "mountain-village-frog-choir",
        "Mountain Village Frog Choir",
        Piece,
        Week,
        35,
        0x80,
        "SCENE_10YUKIYAMANOMURA",
        "WEEKEVENTREG_RECEIVED_FROG_CHOIR_HEART_PIECE"
    ),
    rule!(
        "ocean-spider-house-chest-piece-of-heart",
        "Ocean Spider House Chest Piece Of Heart",
        Piece,
        Collectible,
        40,
        0x80000000,
        "SCENE_KINDAN2",
        "0x1F"
    ),
    rule!(
        "path-to-snowhead-piece-of-heart",
        "Path To Snowhead Piece Of Heart",
        Piece,
        Collectible,
        91,
        0x100,
        "SCENE_14YUKIDAMANOMITI",
        "0x08"
    ),
    rule!(
        "pinnacle-rock-reunite-seahorse",
        "Pinnacle Rock Reunite Seahorse",
        Piece,
        Week,
        32,
        0x1,
        "SCENE_SINKAI",
        "WEEKEVENTREG_RECEIVED_SEAHORSE_HEART_PIECE"
    ),
    rule!(
        "pirate-fortress-interior-sewers-piece-of-heart",
        "Pirate Fortress Interior Sewers Piece Of Heart",
        Piece,
        Collectible,
        35,
        0x1000,
        "SCENE_PIRATE",
        "0x0C"
    ),
    rule!(
        "road-to-southern-swamp-piece-of-heart",
        "Road To Southern Swamp Piece Of Heart",
        Piece,
        Collectible,
        64,
        0x2,
        "SCENE_24KEMONOMITI",
        "0x01"
    ),
    rule!(
        "secret-shrine-piece-of-heart-chest",
        "Secret Shrine Piece Of Heart Chest",
        Piece,
        Collectible,
        96,
        0x400,
        "SCENE_RANDOM",
        "0x0A"
    ),
    rule!(
        "snowhead-temple-boss-heart-container",
        "Snowhead Temple Boss Heart Container",
        Container,
        Collectible,
        68,
        0x80000000,
        "SCENE_HAKUGIN_BS",
        "0x1F"
    ),
    rule!(
        "southern-swamp-piece-of-heart",
        "Southern Swamp Piece Of Heart",
        Piece,
        Collectible,
        69,
        0x40000000,
        "SCENE_20SICHITAI",
        "0x1E"
    ),
    rule!(
        "stock-pot-inn-grandma-long-story",
        "Stock Pot Inn Grandma Long Story",
        Piece,
        Week,
        50,
        0x4,
        "SCENE_YADOYA",
        "WEEKEVENTREG_50_04"
    ),
    rule!(
        "stock-pot-inn-grandma-short-story",
        "Stock Pot Inn Grandma Short Story",
        Piece,
        Week,
        50,
        0x2,
        "SCENE_YADOYA",
        "WEEKEVENTREG_50_02"
    ),
    rule!(
        "stock-pot-inn-toilet-hand",
        "Stock Pot Inn Toilet Hand",
        Piece,
        Week,
        73,
        0x8,
        "SCENE_YADOYA",
        "WEEKEVENTREG_73_08"
    ),
    rule!(
        "stone-tower-temple-inverted-boss-heart-container",
        "Stone Tower Temple Inverted Boss Heart Container",
        Container,
        Collectible,
        54,
        0x80000000,
        "SCENE_INISIE_BS",
        "0x1F"
    ),
    rule!(
        "swamp-shooting-gallery-perfect-score",
        "Swamp Shooting Gallery Perfect Score",
        Piece,
        Week,
        32,
        0x2,
        "SCENE_SYATEKI_MORI",
        "WEEKEVENTREG_RECEIVED_SWAMP_SHOOTING_GALLERY_HEART_PIECE"
    ),
    rule!(
        "swordsman-school-piece-of-heart",
        "Swordsman School Piece Of Heart",
        Piece,
        Week,
        63,
        0x20,
        "SCENE_DOUJOU",
        "WEEKEVENTREG_RECEIVED_SWORDSMANS_SCHOOL_HEART_PIECE"
    ),
    rule!(
        "termina-field-bio-baba-grotto",
        "Termina Field Bio Baba Grotto",
        Piece,
        Collectible,
        7,
        0x4,
        "SCENE_KAKUSIANA",
        "0x02"
    ),
    rule!(
        "termina-field-dodongo-grotto-chest",
        "Termina Field Dodongo Grotto Chest",
        Piece,
        Collectible,
        7,
        0x400,
        "SCENE_KAKUSIANA",
        "0x0A"
    ),
    rule!(
        "termina-field-gossip-stone-grotto",
        "Termina Field Gossip Stone Grotto",
        Piece,
        Week,
        90,
        0x10,
        "SCENE_KAKUSIANA",
        "WEEKEVENTREG_RECEIVED_GOSSIP_STONE_GROTTO_HEART_PIECE"
    ),
    rule!(
        "termina-field-grotto-scrub",
        "Termina Field Grotto Scrub",
        Piece,
        Week,
        53,
        0x2,
        "SCENE_KAKUSIANA",
        "WEEKEVENTREG_RECEIVED_BUSINESS_SCRUB_HEART_PIECE"
    ),
    rule!(
        "termina-field-peahat-grotto-chest",
        "Termina Field Peahat Grotto Chest",
        Piece,
        Collectible,
        7,
        0x800,
        "SCENE_KAKUSIANA",
        "0x0B"
    ),
    rule!(
        "tourist-information-archery",
        "Tourist Information Archery",
        Piece,
        Week,
        26,
        0x40,
        "SCENE_MAP_SHOP",
        "WEEKEVENTREG_26_40"
    ),
    rule!(
        "tourist-information-good-photo",
        "Tourist Information Good Photo",
        Piece,
        Week,
        87,
        0x4,
        "SCENE_MAP_SHOP",
        "WEEKEVENTREG_87_04"
    ),
    rule!(
        "twin-islands-underwater-chest-heart-piece",
        "Twin Islands Underwater Chest Heart Piece",
        Piece,
        Collectible,
        93,
        0x80,
        "SCENE_17SETUGEN",
        "0x07"
    ),
    rule!(
        "woodfall-piece-of-heart-chest",
        "Woodfall Piece Of Heart Chest",
        Piece,
        Collectible,
        70,
        0x400,
        "SCENE_21MITURINMAE",
        "0x0A"
    ),
    rule!(
        "woodfall-temple-boss-container",
        "Woodfall Temple Boss Container",
        Container,
        Collectible,
        31,
        0x80000000,
        "SCENE_MITURIN_BS",
        "0x1F"
    ),
    rule!(
        "zora-cape-waterfall-piece-of-heart",
        "Zora Cape Waterfall Piece Of Heart",
        Piece,
        Collectible,
        56,
        0x80,
        "SCENE_31MISAKI",
        "0x07"
    ),
    rule!(
        "zora-hall-evans-piece-of-heart",
        "Zora Hall Evans Piece Of Heart",
        Piece,
        Week,
        39,
        0x20,
        "SCENE_BANDROOM",
        "WEEKEVENTREG_RECEIVED_EVAN_HEART_PIECE"
    ),
    rule!(
        "zora-hall-scrub-piece-of-heart",
        "Zora Hall Scrub Piece Of Heart",
        Piece,
        Collectible,
        76,
        0x40000000,
        "SCENE_BANDROOM",
        "0x1E"
    ),
    rule!(
        "beaver-brothers-race",
        "Beaver Brothers race",
        Piece,
        Week,
        25,
        0x1,
        "SCENE_35TAKI",
        "WEEKEVENTREG_RECEIVED_BEAVER_BROS_HEART_PIECE"
    ),
];
