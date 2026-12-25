// Bibliocraft Legacy for Horizon — the slice-1 furniture model (pure).
//
// Ported from Bibliocraft Legacy 26.1.2-1.7.1
// (`MinecraftschurliMods/Bibliocraft-Legacy`, MIT) for Minecraft 26.3.
// Upstream source was read for behaviour only; this is a clean-room Rust
// rewrite. Slice 1 is content-only: the four plain furniture blocks are
// declared in `../content`, and this model is the single place their
// templates, state counts and shape boxes are spelled out.
//
// The four blocks are `oak_bookcase`, `oak_shelf`, `black_oak_seat` and
// `desk_bell`. Each is a decorative block: the upstream bookcase/shelf
// inventories, the seat entity, the desk bell's sound and the redstone/enchant
// answers are deferred (see `../notes.md`).

// The furniture model. It was test-only while only the tests read it
// (slice 1); the table's state/shape rules (slice 6) read `Facing`/`Box3`
// in production too, so the module compiles always and the parts only the
// tests exercise are allowed dead here.
#[allow(dead_code)]
pub(crate) mod model {
    /// A horizontal facing, in vanilla's order (`north`, `east`, `south`, `west`).
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Facing {
        North,
        East,
        South,
        West,
    }

    impl Facing {
        /// Every horizontal facing, clockwise from north.
        pub const ALL: [Self; 4] = [Self::North, Self::East, Self::South, Self::West];

        /// The facing one clockwise quarter-turn away.
        #[must_use]
        pub const fn clockwise(self) -> Self {
            match self {
                Self::North => Self::East,
                Self::East => Self::South,
                Self::South => Self::West,
                Self::West => Self::North,
            }
        }

        /// The facing half a turn away (`Direction.getOpposite`).
        #[must_use]
        pub const fn opposite(self) -> Self {
            match self {
                Self::North => Self::South,
                Self::South => Self::North,
                Self::East => Self::West,
                Self::West => Self::East,
            }
        }

        /// The facing's state-property value name.
        #[must_use]
        pub const fn id(self) -> &'static str {
            match self {
                Self::North => "north",
                Self::East => "east",
                Self::South => "south",
                Self::West => "west",
            }
        }

        /// The facing a state-property value names, or `None` for another value.
        #[must_use]
        pub fn from_id(id: &str) -> Option<Self> {
            Self::ALL.into_iter().find(|facing| facing.id() == id)
        }

        /// One block step in this facing (`[dx, dy, dz]`; north is -z).
        #[must_use]
        pub const fn step(self) -> [i32; 3] {
            match self {
                Self::North => [0, 0, -1],
                Self::East => [1, 0, 0],
                Self::South => [0, 0, 1],
                Self::West => [-1, 0, 0],
            }
        }

        /// Clockwise quarter-turns from north, as `rotate_y` takes them.
        const fn quarter_turns(self) -> u8 {
            match self {
                Self::North => 0,
                Self::East => 1,
                Self::South => 2,
                Self::West => 3,
            }
        }

        /// The facing a block placed by a player looking at `yaw` gets
        /// (`getHorizontalDirection().getOpposite()`): the direction opposite the
        /// look, rounded to the nearest quadrant, with yaw 0 looking south
        /// (vanilla's convention).
        #[must_use]
        pub fn from_yaw(yaw: f32) -> Self {
            let normalized = yaw.rem_euclid(360.0);
            let quadrant = (((normalized + 45.0) / 90.0) as u32) % 4;
            match quadrant {
                0 => Self::North,
                1 => Self::East,
                2 => Self::South,
                _ => Self::West,
            }
        }
    }

    /// An axis-aligned box in block space (`0..1` on each axis).
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct Box3 {
        /// The minimum corner.
        pub min: [f64; 3],
        /// The maximum corner.
        pub max: [f64; 3],
    }

    impl Box3 {
        /// A box from its two corners.
        #[must_use]
        pub const fn new(min: [f64; 3], max: [f64; 3]) -> Self {
            Self { min, max }
        }

        /// The box as `[min_x, min_y, min_z, max_x, max_y, max_z]`, the content
        /// format's shape row.
        #[must_use]
        pub const fn to_array(self) -> [f64; 6] {
            [
                self.min[0],
                self.min[1],
                self.min[2],
                self.max[0],
                self.max[1],
                self.max[2],
            ]
        }
    }

    /// Rotate a box clockwise around Y, as upstream `ShapeUtil.rotate` does.
    #[must_use]
    pub fn rotate_y(box3: Box3, quarter_turns: u8) -> Box3 {
        let [mut x1, y1, mut z1, mut x2, y2, mut z2] = box3.to_array();
        for _ in 0..(quarter_turns % 4) {
            let (next_x1, next_z1, next_x2, next_z2) = (1.0 - z2, x1, 1.0 - z1, x2);
            x1 = next_x1;
            z1 = next_z1;
            x2 = next_x2;
            z2 = next_z2;
        }
        Box3::new([x1, y1, z1], [x2, y2, z2])
    }

    /// The bookcase's north-facing boxes (`BookcaseBlock.java:22-28`).
    const BOOKCASE_NORTH: [Box3; 6] = [
        Box3::new([0.0625, 0.0, 0.5], [0.9375, 0.0625, 0.9375]),
        Box3::new([0.0, 0.0, 0.9375], [1.0, 1.0, 1.0]),
        Box3::new([0.0625, 0.9375, 0.5], [0.9375, 1.0, 0.9375]),
        Box3::new([0.0625, 0.4375, 0.5], [0.9375, 0.5625, 0.9375]),
        Box3::new([0.9375, 0.0, 0.5], [1.0, 1.0, 0.9375]),
        Box3::new([0.0, 0.0, 0.5], [0.0625, 1.0, 0.9375]),
    ];

    /// The shelf's north-facing box (`ShelfBlock.java:20`).
    const SHELF_NORTH: [Box3; 1] = [Box3::new([0.0, 0.0, 0.5], [1.0, 1.0, 1.0])];

    /// The seat's fixed ten boxes (`SeatBlock.java:30-39`).
    const SEAT: [Box3; 10] = [
        Box3::new([0.0625, 0.625, 0.0625], [0.9375, 0.8125, 0.9375]),
        Box3::new([0.125, 0.8125, 0.125], [0.875, 0.875, 0.875]),
        Box3::new([0.1875, 0.0, 0.1875], [0.3125, 0.625, 0.3125]),
        Box3::new([0.6875, 0.0, 0.1875], [0.8125, 0.625, 0.3125]),
        Box3::new([0.6875, 0.0, 0.6875], [0.8125, 0.625, 0.8125]),
        Box3::new([0.1875, 0.0, 0.6875], [0.3125, 0.625, 0.8125]),
        Box3::new([0.21875, 0.28125, 0.3125], [0.28125, 0.34375, 0.6875]),
        Box3::new([0.71875, 0.28125, 0.3125], [0.78125, 0.34375, 0.6875]),
        Box3::new([0.3125, 0.28125, 0.21875], [0.6875, 0.34375, 0.28125]),
        Box3::new([0.3125, 0.28125, 0.71875], [0.6875, 0.34375, 0.78125]),
    ];

    /// The desk bell's fixed eight boxes (`DeskBellBlock.java:30-38`).
    const DESK_BELL: [Box3; 8] = [
        Box3::new([0.375, 0.0, 0.375], [0.625, 0.125, 0.625]),
        Box3::new([0.40625, 0.125, 0.40625], [0.59375, 0.15625, 0.59375]),
        Box3::new([0.40625, 0.0, 0.34375], [0.59375, 0.09375, 0.375]),
        Box3::new([0.40625, 0.0, 0.625], [0.59375, 0.09375, 0.65625]),
        Box3::new([0.34375, 0.0, 0.40625], [0.375, 0.09375, 0.59375]),
        Box3::new([0.625, 0.0, 0.40625], [0.65625, 0.09375, 0.59375]),
        Box3::new(
            [0.484375, 0.15625, 0.484375],
            [0.515625, 0.171875, 0.515625],
        ),
        Box3::new([0.46875, 0.171875, 0.46875], [0.53125, 0.203125, 0.53125]),
    ];

    /// The four blocks in slice 1.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Piece {
        Bookcase,
        Shelf,
        Seat,
        DeskBell,
    }

    impl Piece {
        /// Every block in the slice.
        pub const ALL: [Self; 4] = [Self::Bookcase, Self::Shelf, Self::Seat, Self::DeskBell];

        /// The block's registry id.
        #[must_use]
        pub const fn id(self) -> &'static str {
            match self {
                Self::Bookcase => "bibliocraft:oak_bookcase",
                Self::Shelf => "bibliocraft:oak_shelf",
                Self::Seat => "bibliocraft:black_oak_seat",
                Self::DeskBell => "bibliocraft:desk_bell",
            }
        }

        /// The vanilla template whose class and states the block copies.
        #[must_use]
        pub const fn template(self) -> &'static str {
            match self {
                Self::Bookcase | Self::Shelf => "minecraft:white_glazed_terracotta",
                Self::Seat => "minecraft:oak_log",
                Self::DeskBell => "minecraft:mangrove_roots",
            }
        }

        /// How many states the block declares: the template's times its own.
        #[must_use]
        pub const fn state_count(self) -> usize {
            match self {
                Self::Bookcase | Self::Shelf => 8,
                Self::Seat => 12,
                Self::DeskBell => 2,
            }
        }

        /// The template state property the content `shapes` selector reads.
        #[must_use]
        pub const fn shape_property(self) -> &'static str {
            match self {
                Self::Bookcase | Self::Shelf => "facing",
                Self::Seat => "axis",
                Self::DeskBell => "waterlogged",
            }
        }

        /// The block's outline/collision boxes. `facing` turns the directional
        /// blocks; `waterlogged` does not change any slice-1 shape.
        #[must_use]
        pub fn shape(self, facing: Facing, _waterlogged: bool) -> Vec<Box3> {
            match self {
                Self::Bookcase => bookcase_shape(facing),
                Self::Shelf => shelf_shape(facing),
                Self::Seat => seat_shape(),
                Self::DeskBell => desk_bell_shape(),
            }
        }
    }

    /// The bookcase shape for a facing.
    #[must_use]
    pub fn bookcase_shape(facing: Facing) -> Vec<Box3> {
        rotate_all(&BOOKCASE_NORTH, facing)
    }

    /// The shelf shape for a facing.
    #[must_use]
    pub fn shelf_shape(facing: Facing) -> Vec<Box3> {
        rotate_all(&SHELF_NORTH, facing)
    }

    /// The seat shape (fixed, no facing).
    #[must_use]
    pub fn seat_shape() -> Vec<Box3> {
        SEAT.to_vec()
    }

    /// The desk bell shape (fixed, no facing).
    #[must_use]
    pub fn desk_bell_shape() -> Vec<Box3> {
        DESK_BELL.to_vec()
    }

    fn rotate_all(boxes: &[Box3], facing: Facing) -> Vec<Box3> {
        boxes
            .iter()
            .map(|box3| rotate_y(*box3, facing.quarter_turns()))
            .collect()
    }
}

// ---------------------------------------------------------------------------
// Slice 2 — the bookcase and the shelf are storage (`BEMenuBlockEntity` blocks)
// ---------------------------------------------------------------------------

/// The bookcase block (`BookcaseBlock`; the first wood type carried).
pub const BOOKCASE: &str = "bibliocraft:oak_bookcase";
/// The shelf block (`ShelfBlock`; the first wood type carried).
pub const SHELF: &str = "bibliocraft:oak_shelf";
/// The table block (`TableBlock`; the first wood type carried).
pub const TABLE: &str = "bibliocraft:oak_table";
/// The seat block (`SeatBlock`); black oak is the representative id of the
/// `<colour>_<wood>_seat` matrix (see [`SEAT_COLOURS`]).
pub const SEAT: &str = "bibliocraft:black_oak_seat";
/// Every wood type the wooden families are built in, in upstream's registration
/// order (`BCEventHandler.registerBibliocraftWoodTypes`: the vanilla wood types).
pub const WOOD_TYPES: [&str; 12] = [
    "oak", "spruce", "birch", "jungle", "acacia", "dark_oak", "crimson", "warped", "mangrove",
    "bamboo", "cherry", "pale_oak",
];

/// Every seat colour, in vanilla `DyeColor` order: `BCBlocks.SEAT` is a `Nested`
/// holder over the wood types and `List.of(DyeColor.values())`, so each wood type
/// has one seat per colour (`<colour>_<wood>_seat`).
pub const SEAT_COLOURS: [&str; 16] = [
    "white",
    "orange",
    "magenta",
    "light_blue",
    "yellow",
    "lime",
    "pink",
    "gray",
    "light_gray",
    "cyan",
    "purple",
    "blue",
    "brown",
    "green",
    "red",
    "black",
];

/// A wooden furniture family: the same block, shape and behaviour in every wood
/// type (and, for the seat, every colour). Upstream registers each family as a
/// `GroupedHolder` over the wood types (`BCBlocks`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    /// The bookcase, a 16-slot book-only storage block.
    Bookcase,
    /// The shelf, a plain 4-slot storage block.
    Shelf,
    /// The table, whose type and facing follow its table neighbours.
    Table,
    /// The seat, one block per colour and wood type.
    Seat,
    /// The fancy lamp, one block per colour and metal.
    Lamp,
    /// The fancy lantern, one block per colour and metal.
    Lantern,
    /// The display case, one block per colour and wood type, in a floor and a wall form.
    DisplayCase,
    /// The potion shelf, a 12-slot potion-only storage block with a per-cell click.
    PotionShelf,
    /// The cookie jar, an 8-slot cookie-only storage block with a menu.
    CookieJar,
    /// The disc rack, a 9-slot disc-only storage block and its wall form.
    DiscRack,
    /// The dinner plate, a one-slot food-only block whose clicks fill, bite and eat it.
    DinnerPlate,
    /// The sword pedestal, a one-slot sword-only block whose click swaps the hand.
    SwordPedestal,
    /// The clock family: the fancy clock, its wall form and the grandfather clock.
    Clock,
    /// The typewriter, one block per colour plus the clear one.
    Typewriter,
    /// The printing table, the clear and the iron one.
    PrintingTable,
    /// The label, one block per wood type: a three-slot container whose click
    /// forwards to the block behind it.
    Label,
    /// The fancy armour stand, one block per wood type plus the iron one: a
    /// two-block, four-slot equipment container with a menu.
    FancyArmorStand,
    /// The tool rack, a wall-mounted four-slot tool-only storage block with a
    /// per-cell click.
    ToolRack,
    /// The fancy sign, one floor and one wall block per wood type, holding two
    /// faces of sixteen formatted lines.
    FancySign,
    /// The fancy crafter, one block per wood type: a 3 x 3 crafting grid with a
    /// result slot and eight storage slots, crafting on its own while powered.
    FancyCrafter,
    /// The seat back, one block per colour and wood type: a `type` enum item
    /// set that survives only on a seat.
    SeatBack,
    /// The clipboard, a facing block entity holding pages of text and checkboxes.
    Clipboard,
}

impl Family {
    /// Every family this port carries.
    pub const ALL: [Self; 22] = [
        Self::Bookcase,
        Self::Shelf,
        Self::Table,
        Self::Seat,
        Self::Lamp,
        Self::Lantern,
        Self::DisplayCase,
        Self::PotionShelf,
        Self::CookieJar,
        Self::DiscRack,
        Self::DinnerPlate,
        Self::SwordPedestal,
        Self::Clock,
        Self::Typewriter,
        Self::PrintingTable,
        Self::Label,
        Self::FancyArmorStand,
        Self::ToolRack,
        Self::FancySign,
        Self::FancyCrafter,
        Self::SeatBack,
        Self::Clipboard,
    ];

    /// The family's id suffix: `<wood>_bookcase`, `<colour>_<wood>_seat`, …
    #[must_use]
    pub const fn suffix(self) -> &'static str {
        match self {
            Self::Bookcase => "bookcase",
            Self::Shelf => "shelf",
            Self::Table => "table",
            Self::Seat => "seat",
            Self::Lamp => "lamp",
            Self::Lantern => "lantern",
            Self::DisplayCase => "display_case",
            Self::PotionShelf => "potion_shelf",
            Self::CookieJar => "cookie_jar",
            Self::DiscRack => "disc_rack",
            Self::DinnerPlate => "dinner_plate",
            Self::SwordPedestal => "sword_pedestal",
            Self::Clock => "clock",
            Self::Typewriter => "typewriter",
            Self::PrintingTable => "printing_table",
            Self::Label => "label",
            Self::FancyArmorStand => "fancy_armor_stand",
            Self::ToolRack => "tool_rack",
            Self::FancySign => "fancy_sign",
            Self::FancyCrafter => "fancy_crafter",
            Self::SeatBack => "seat_back",
            Self::Clipboard => "clipboard",
        }
    }

    /// The family `block` belongs to, if it is one of this mod's furniture ids
    /// (`bibliocraft:` + a name ending in `_<family>`).
    ///
    /// The longest matching suffix wins: `oak_potion_shelf` ends in both
    /// `_potion_shelf` and `_shelf`, and it is a potion shelf, not a shelf.
    /// The cookie jar, the floor disc rack, the dinner plate and the sword
    /// pedestal are the families with a single un-prefixed id
    /// (`bibliocraft:cookie_jar`, `bibliocraft:disc_rack`,
    /// `bibliocraft:dinner_plate`, `bibliocraft:sword_pedestal`), which the `_`
    /// boundary rule cannot match, so their exact ids are checked first (the
    /// wall disc rack, `wall_disc_rack`, does match it).
    #[must_use]
    pub fn of(block: &str) -> Option<Self> {
        if block == COOKIE_JAR {
            return Some(Self::CookieJar);
        }
        if block == DISC_RACK {
            return Some(Self::DiscRack);
        }
        if block == DINNER_PLATE {
            return Some(Self::DinnerPlate);
        }
        if block == SWORD_PEDESTAL {
            return Some(Self::SwordPedestal);
        }
        if block == TYPEWRITER {
            return Some(Self::Typewriter);
        }
        if block == PRINTING_TABLE || block == IRON_PRINTING_TABLE {
            return Some(Self::PrintingTable);
        }
        if block == CLIPBOARD {
            return Some(Self::Clipboard);
        }
        let name = block.strip_prefix("bibliocraft:")?;
        Self::ALL
            .into_iter()
            .filter(|family| {
                name.strip_suffix(family.suffix())
                    .is_some_and(|prefix| prefix.ends_with('_'))
            })
            .max_by_key(|family| family.suffix().len())
    }
}

/// The bookcase's slots (`BookcaseBlockEntity`: `private static final int SLOTS = 16`).
pub const BOOKCASE_SLOTS: usize = 16;
/// The shelf's slots (`ShelfBlockEntity`: `super(BCBlockEntities.SHELF, 4, …)`).
pub const SHELF_SLOTS: usize = 4;
/// The potion shelf's slots (`PotionShelfBlockEntity`: `super(…, 12, 1, …)`).
pub const POTION_SHELF_SLOTS: usize = 12;
/// The bookcase's menu type (`data/bibliocraft/horizon/menu/bookcase.json`).
pub const BOOKCASE_MENU: &str = "bibliocraft:bookcase";
/// The shelf's menu type (`data/bibliocraft/horizon/menu/shelf.json`).
pub const SHELF_MENU: &str = "bibliocraft:shelf";
/// The potion shelf's menu type (`data/bibliocraft/horizon/menu/potion_shelf.json`).
pub const POTION_SHELF_MENU: &str = "bibliocraft:potion_shelf";
/// The item a bookcase's comparator answers to (`RedstoneBookItem`).
pub const REDSTONE_BOOK: &str = "bibliocraft:redstone_book";
/// The item tag a bookcase accepts (`BCTags.Items.BOOKCASE_BOOKS`).
pub const BOOKCASE_BOOKS: &str = "bibliocraft:bookcase_books";
/// The item tag a potion shelf accepts (`BCTags.Items.POTION_SHELF_POTIONS`).
pub const POTION_SHELF_POTIONS: &str = "bibliocraft:potion_shelf_potions";
/// The cookie jar's slots (`CookieJarBlockEntity`: `super(…, 8, 1, …)`).
pub const COOKIE_JAR_SLOTS: usize = 8;
/// The cookie jar's menu type (`data/bibliocraft/horizon/menu/cookie_jar.json`).
pub const COOKIE_JAR_MENU: &str = "bibliocraft:cookie_jar";
/// The item tag a cookie jar accepts (`BCTags.Items.COOKIE_JAR_COOKIES`).
pub const COOKIE_JAR_COOKIES: &str = "bibliocraft:cookie_jar_cookies";
/// The floor disc rack (`BCBlocks.DISC_RACK`).
pub const DISC_RACK: &str = "bibliocraft:disc_rack";
/// The wall disc rack (`BCBlocks.WALL_DISC_RACK`): no item of its own; the
/// floor block's item places it on a side click and it drops the floor item.
pub const WALL_DISC_RACK: &str = "bibliocraft:wall_disc_rack";
/// The disc rack's slots (`DiscRackBlockEntity`: `super(…, 9, 1, …)`).
pub const DISC_RACK_SLOTS: usize = 9;
/// The disc rack's menu type (`data/bibliocraft/horizon/menu/disc_rack.json`).
pub const DISC_RACK_MENU: &str = "bibliocraft:disc_rack";
/// The item tag a disc rack accepts (`BCTags.Items.DISC_RACK_DISCS`).
pub const DISC_RACK_DISCS: &str = "bibliocraft:disc_rack_discs";
/// The tool rack's slots (`ToolRackBlockEntity`: `super(…, 4, 1, …)`).
pub const TOOL_RACK_SLOTS: usize = 4;
/// The tool rack's menu type (`data/bibliocraft/horizon/menu/tool_rack.json`).
pub const TOOL_RACK_MENU: &str = "bibliocraft:tool_rack";
/// The item tag a tool rack accepts (`BCTags.Items.TOOL_RACK_TOOLS`).
pub const TOOL_RACK_TOOLS: &str = "bibliocraft:tool_rack_tools";
/// The states each disc rack form declares: four facings times the declared
/// `waterlogged`.
pub const DISC_RACK_STATES: usize = 8;

/// How many slots `block` holds, or `None` when it is not a storage block.
#[must_use]
pub fn slots(block: &str) -> Option<usize> {
    match Family::of(block)? {
        Family::Bookcase => Some(BOOKCASE_SLOTS),
        Family::Shelf => Some(SHELF_SLOTS),
        Family::PotionShelf => Some(POTION_SHELF_SLOTS),
        Family::DisplayCase => Some(DISPLAY_CASE_SLOTS),
        Family::CookieJar => Some(COOKIE_JAR_SLOTS),
        Family::DiscRack => Some(DISC_RACK_SLOTS),
        Family::DinnerPlate => Some(DINNER_PLATE_SLOTS),
        Family::SwordPedestal => Some(SWORD_PEDESTAL_SLOTS),
        Family::Typewriter => Some(TYPEWRITER_SLOTS),
        Family::PrintingTable => Some(PRINTING_TABLE_SLOTS),
        Family::Label => Some(LABEL_SLOTS),
        Family::FancyArmorStand => Some(FANCY_ARMOR_STAND_SLOTS),
        Family::ToolRack => Some(TOOL_RACK_SLOTS),
        Family::FancyCrafter => Some(FANCY_CRAFTER_SLOTS),
        Family::Table | Family::Seat | Family::Lamp | Family::Lantern | Family::Clock => None,
        Family::FancySign | Family::SeatBack | Family::Clipboard => None,
    }
}

/// The content menu `block` opens, or `None` when it opens none.
#[must_use]
pub fn menu(block: &str) -> Option<&'static str> {
    match Family::of(block)? {
        Family::Bookcase => Some(BOOKCASE_MENU),
        Family::Shelf => Some(SHELF_MENU),
        Family::PotionShelf => Some(POTION_SHELF_MENU),
        Family::CookieJar => Some(COOKIE_JAR_MENU),
        Family::DiscRack => Some(DISC_RACK_MENU),
        Family::PrintingTable => Some(PRINTING_TABLE_MENU),
        Family::Label => Some(LABEL_MENU),
        Family::FancyArmorStand => Some(FANCY_ARMOR_STAND_MENU),
        Family::ToolRack => Some(TOOL_RACK_MENU),
        Family::FancyCrafter => Some(FANCY_CRAFTER_MENU),
        Family::Table
        | Family::Seat
        | Family::Lamp
        | Family::Lantern
        | Family::DisplayCase
        | Family::DinnerPlate
        | Family::SwordPedestal
        | Family::Clock
        | Family::Typewriter => None,
        Family::FancySign | Family::SeatBack | Family::Clipboard => None,
    }
}

/// Upstream's `BookcaseBlock.getAnalogOutputSignal`: the slot index (0 to 15) of the
/// highest slot holding a redstone book, and 0 when none does.
///
/// The book's own description names the same scale: slot 1 (top left) yields no signal,
/// slot 2 yields 1, and slot 16 (bottom right) yields 15.
#[must_use]
pub fn signal(redstone_book: &[bool]) -> i32 {
    redstone_book
        .iter()
        .rposition(|&is_redstone_book| is_redstone_book)
        .map_or(0, |index| index as i32)
}

/// Upstream's `BookcaseBlock.getEnchantPowerBonus`: 0.125 per non-empty slot, so an
/// empty bookcase gives an enchanting table nothing (it is not in vanilla's static
/// provider tag), eight books give one bookshelf's worth and a full one gives two.
#[must_use]
pub fn enchant_power(filled_slots: usize) -> f32 {
    filled_slots as f32 * 0.125
}

/// The desk bell block (`DeskBellBlock`).
pub const DESK_BELL: &str = "bibliocraft:desk_bell";
/// The desk bell's sound event (`BCSoundEvents.DESK_BELL`, `createVariableRangeEvent`):
/// the same id as the block, by upstream's registration in its own namespace.
pub const DESK_BELL_SOUND: &str = "bibliocraft:desk_bell";

/// Upstream's `DeskBellBlock.useWithoutItem` rings the bell, and that method only
/// runs with an empty hand — with an item in hand the item's own use runs first.
#[must_use]
pub fn bell_rings_on_use(hand_empty: bool) -> bool {
    hand_empty
}

/// Upstream's `DeskBellBlock.neighborChanged` rings the bell while the block
/// below carries a redstone signal (`level.hasNeighborSignal(pos.below())`).
#[must_use]
pub fn bell_rings_on_neighbor(signal_below: i32) -> bool {
    signal_below > 0
}

/// A table's connection type (`TableBlock.Type`): how many of its horizontal
/// neighbours are tables, and in which arrangement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableType {
    None,
    One,
    Straight,
    Curve,
    Three,
    All,
}

impl TableType {
    /// The `type` state property's value name.
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            TableType::None => "none",
            TableType::One => "one",
            TableType::Straight => "straight",
            TableType::Curve => "curve",
            TableType::Three => "three",
            TableType::All => "all",
        }
    }
}

/// Upstream's `TableBlock.getNewState`: the `(type, facing)` a table takes
/// from which of its horizontal neighbours (`[north, east, south, west]`)
/// are tables. The placed facing survives only for NONE and ALL.
#[must_use]
pub fn table_state(
    neighbours: [bool; 4],
    placed_facing: model::Facing,
) -> (TableType, model::Facing) {
    use model::Facing::{East, North, South, West};
    let [north, east, south, west] = neighbours;
    if north && east && south && west {
        (TableType::All, placed_facing)
    } else if north && south && west {
        (TableType::Three, West)
    } else if east && west && north {
        (TableType::Three, North)
    } else if south && north && east {
        (TableType::Three, East)
    } else if west && east && south {
        (TableType::Three, South)
    } else if north && south {
        (TableType::Straight, North)
    } else if east && west {
        (TableType::Straight, East)
    } else if north && east {
        (TableType::Curve, East)
    } else if east && south {
        (TableType::Curve, South)
    } else if south && west {
        (TableType::Curve, West)
    } else if west && north {
        (TableType::Curve, North)
    } else if north {
        (TableType::One, North)
    } else if east {
        (TableType::One, East)
    } else if south {
        (TableType::One, South)
    } else if west {
        (TableType::One, West)
    } else {
        (TableType::None, placed_facing)
    }
}

const TABLE_NONE_BOXES: [[f64; 6]; 12] = [
    [0.0625, 0.875, 0.0, 0.9375, 1.0, 1.0],
    [0.0, 0.875, 0.0625, 0.0625, 1.0, 0.9375],
    [0.9375, 0.875, 0.0625, 1.0, 1.0, 0.9375],
    [0.4375, 0.0625, 0.4375, 0.5625, 0.875, 0.5625],
    [0.0625, 0.0, 0.4375, 0.3125, 0.09375, 0.5625],
    [0.1875, 0.09375, 0.4375, 0.4375, 0.1875, 0.5625],
    [0.6875, 0.0, 0.4375, 0.9375, 0.09375, 0.5625],
    [0.5625, 0.09375, 0.4375, 0.8125, 0.1875, 0.5625],
    [0.4375, 0.0, 0.0625, 0.5625, 0.09375, 0.3125],
    [0.4375, 0.09375, 0.1875, 0.5625, 0.1875, 0.4375],
    [0.4375, 0.0, 0.6875, 0.5625, 0.09375, 0.9375],
    [0.4375, 0.09375, 0.5625, 0.5625, 0.1875, 0.8125],
];
const TABLE_ONE_NORTH: [[f64; 6]; 8] = [
    [0.0, 0.875, 0.0, 1.0, 1.0, 0.9375],
    [0.0625, 0.875, 0.9375, 0.9375, 1.0, 1.0],
    [0.1875, 0.1875, 0.6875, 0.3125, 0.875, 0.8125],
    [0.21875, 0.125, 0.71875, 0.28125, 0.1875, 0.78125],
    [0.1875, 0.0, 0.6875, 0.3125, 0.125, 0.8125],
    [0.6875, 0.1875, 0.6875, 0.8125, 0.875, 0.8125],
    [0.71875, 0.125, 0.71875, 0.78125, 0.1875, 0.78125],
    [0.6875, 0.0, 0.6875, 0.8125, 0.125, 0.8125],
];
const TABLE_CURVE_NORTH: [[f64; 6]; 5] = [
    [0.0, 0.875, 0.0, 1.0, 1.0, 0.9375],
    [0.0, 0.875, 0.9375, 0.9375, 1.0, 1.0],
    [0.6875, 0.1875, 0.6875, 0.8125, 0.875, 0.8125],
    [0.71875, 0.125, 0.71875, 0.78125, 0.1875, 0.78125],
    [0.6875, 0.0, 0.6875, 0.8125, 0.125, 0.8125],
];
const TABLE_SLAB: [f64; 6] = [0.0, 0.875, 0.0, 1.0, 1.0, 1.0];

/// Upstream's `TableBlock.getShape` per `(type, facing)`: the outline and
/// the collision are this one shape in vanilla.
#[must_use]
pub fn table_shape(kind: TableType, facing: model::Facing) -> Vec<[f64; 6]> {
    let quarters = match facing {
        model::Facing::North => 0,
        model::Facing::East => 1,
        model::Facing::South => 2,
        model::Facing::West => 3,
    };
    let rotated = |boxes: &[[f64; 6]]| {
        boxes
            .iter()
            .map(|box6| {
                model::rotate_y(
                    model::Box3::new([box6[0], box6[1], box6[2]], [box6[3], box6[4], box6[5]]),
                    quarters,
                )
                .to_array()
            })
            .collect()
    };
    match kind {
        TableType::None => TABLE_NONE_BOXES.to_vec(),
        TableType::One => rotated(&TABLE_ONE_NORTH),
        TableType::Straight | TableType::Three | TableType::All => vec![TABLE_SLAB],
        TableType::Curve => rotated(&TABLE_CURVE_NORTH),
    }
}

// ---------------------------------------------------------------------------
// Slice 9 - the fancy lamps (`FancyLampBlock`, a `GroupedHolder` over colours)
// ---------------------------------------------------------------------------

/// The two metals a fancy lamp is made in (`BCBlocks.FANCY_GOLD_LAMP` /
/// `FANCY_IRON_LAMP`).
pub const LAMP_METALS: [&str; 2] = ["gold", "iron"];

/// Every lamp colour, in vanilla `DyeColor` order: `FANCY_GOLD_LAMP`/`FANCY_IRON_LAMP`
/// are `GroupedHolder<DyeColor, …>`, so each metal has one lamp per colour beside
/// its clear one (the seat's `DyeColor` order, see [`SEAT_COLOURS`]).
pub const LAMP_COLOURS: [&str; 16] = SEAT_COLOURS;

/// The three mounting types of a fancy light (`AbstractFancyLightBlock.Type`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LampType {
    /// Standing on a floor (placed against an up face).
    Standing,
    /// Hanging from a ceiling (placed against a down face).
    Hanging,
    /// On a wall (placed against any horizontal face).
    Wall,
}

impl LampType {
    /// Every type, in upstream's enum order.
    pub const ALL: [Self; 3] = [Self::Standing, Self::Hanging, Self::Wall];

    /// The `type` state property's value name.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Standing => "standing",
            Self::Hanging => "hanging",
            Self::Wall => "wall",
        }
    }

    /// The type a placement against `face` gives
    /// (`AbstractFancyLightBlock.getStateForPlacement`: up is standing, down is
    /// hanging, every side is wall).
    #[must_use]
    pub fn from_face(face: &str) -> Self {
        match face {
            "up" => Self::Standing,
            "down" => Self::Hanging,
            _ => Self::Wall,
        }
    }
}

/// The lamp id for a colour (`None` is the clear lamp) and metal:
/// `fancy_gold_lamp`, `red_fancy_iron_lamp`, … (`BCBlocks.FANCY_GOLD_LAMP`/
/// `FANCY_IRON_LAMP`, `GroupedHolder<DyeColor, …>`).
#[must_use]
pub fn lamp_id(colour: Option<&str>, metal: &str) -> String {
    match colour {
        Some(colour) => format!("bibliocraft:{colour}_fancy_{metal}_lamp"),
        None => format!("bibliocraft:fancy_{metal}_lamp"),
    }
}

/// Every lamp id, in upstream's registration order: metal-major, the clear lamp
/// then `DyeColor.values()` within each metal.
pub fn lamp_ids() -> impl Iterator<Item = String> {
    LAMP_METALS.into_iter().flat_map(|metal| {
        std::iter::once(None)
            .chain(LAMP_COLOURS.iter().copied().map(Some))
            .map(move |colour| lamp_id(colour, metal))
    })
}

/// Upstream's `FancyLampBlock.neighborChanged`: a lamp is lit while unpowered, and
/// when the signal state and the lit state disagree the state flips - a lit lamp
/// under a signal darkens, an unlit lamp without one relights.
#[must_use]
pub fn lamp_next_lit(lit: bool, powered: bool) -> Option<bool> {
    (lit == powered).then_some(!lit)
}

/// The tick delay upstream implies: the relight waits four ticks
/// (`scheduleTick(pos, this, 4)`); the darkening is immediate upstream and is
/// deferred one tick here (the neighbour host cannot write the state).
#[must_use]
pub fn lamp_tick_delay(lit: bool) -> i32 {
    if lit { 1 } else { 4 }
}

const LAMP_STANDING_NORTH: [[f64; 6]; 8] = [
    [0.3125, 0.0, 0.34375, 0.6875, 0.0625, 0.71875],
    [0.375, 0.0625, 0.40625, 0.625, 0.125, 0.65625],
    [0.4375, 0.125, 0.46875, 0.5625, 0.25, 0.59375],
    [0.46875, 0.25, 0.5, 0.53125, 0.89375, 0.75],
    [0.125, 0.71875, 0.0625, 0.875, 0.9375, 0.5],
    [0.125, 0.71875, 0.0, 0.875, 0.875, 0.0625],
    [0.125, 0.65625, 0.0, 0.875, 0.71875, 0.4375],
    [0.125, 0.59375, 0.0, 0.875, 0.65625, 0.21875],
];
const LAMP_HANGING_NORTH: [[f64; 6]; 12] = [
    [0.3125, 0.9375, 0.3125, 0.6875, 1.0, 0.6875],
    [0.375, 0.875, 0.375, 0.625, 0.9375, 0.625],
    [0.4375, 0.75, 0.4375, 0.5625, 0.875, 0.5625],
    [0.46875, 0.28125, 0.46875, 0.53125, 0.75, 0.53125],
    [0.125, 0.1875, 0.0625, 0.875, 0.40625, 0.5],
    [0.125, 0.1875, 0.0, 0.875, 0.34375, 0.0625],
    [0.125, 0.125, 0.0, 0.875, 0.1875, 0.4375],
    [0.125, 0.0625, 0.0, 0.875, 0.125, 0.21875],
    [0.125, 0.1875, 0.5, 0.875, 0.40625, 0.9375],
    [0.125, 0.1875, 0.9375, 0.875, 0.34375, 1.0],
    [0.125, 0.125, 0.5625, 0.875, 0.1875, 1.0],
    [0.125, 0.0625, 0.78125, 0.875, 0.125, 1.0],
];
const LAMP_WALL_NORTH: [[f64; 6]; 7] = [
    [0.4375, 0.09375, 0.9375, 0.5625, 0.34375, 1.0],
    [0.46875, 0.14375, 0.875, 0.53125, 0.26875, 0.9375],
    [0.46875, 0.2375, 0.5, 0.53125, 0.3625, 0.9375],
    [0.125, 0.1875, 0.0625, 0.875, 0.40625, 0.5],
    [0.125, 0.1875, 0.0, 0.875, 0.34375, 0.0625],
    [0.125, 0.125, 0.0, 0.875, 0.1875, 0.4375],
    [0.125, 0.0625, 0.0, 0.875, 0.125, 0.21875],
];

/// The clockwise quarter turns that take a north-facing shape to `facing`.
fn facing_quarters(facing: model::Facing) -> u8 {
    match facing {
        model::Facing::North => 0,
        model::Facing::East => 1,
        model::Facing::South => 2,
        model::Facing::West => 3,
    }
}

/// `boxes` rotated by `quarters` clockwise quarter turns (`ShapeUtil.rotate`).
fn rotated_boxes(boxes: &[[f64; 6]], quarters: u8) -> Vec<[f64; 6]> {
    boxes
        .iter()
        .map(|box6| {
            model::rotate_y(
                model::Box3::new([box6[0], box6[1], box6[2]], [box6[3], box6[4], box6[5]]),
                quarters,
            )
            .to_array()
        })
        .collect()
}

/// Upstream's `FancyLampBlock.getShape` per `(type, facing)`: the outline and the
/// collision are this one shape in vanilla.
#[must_use]
pub fn lamp_shape(kind: LampType, facing: model::Facing) -> Vec<[f64; 6]> {
    let boxes: &[[f64; 6]] = match kind {
        LampType::Standing => &LAMP_STANDING_NORTH,
        LampType::Hanging => &LAMP_HANGING_NORTH,
        LampType::Wall => &LAMP_WALL_NORTH,
    };
    rotated_boxes(boxes, facing_quarters(facing))
}

// ---------------------------------------------------------------------------
// Slice 10 - the fancy lanterns (`FancyLanternBlock`, a `GroupedHolder` over colours)
// ---------------------------------------------------------------------------

/// The two metals a fancy lantern is made in (`BCBlocks.FANCY_GOLD_LANTERN` /
/// `FANCY_IRON_LANTERN`).
pub const LANTERN_METALS: [&str; 2] = ["gold", "iron"];

/// Every lantern colour, in vanilla `DyeColor` order: `FANCY_GOLD_LANTERN`/
/// `FANCY_IRON_LANTERN` are `GroupedHolder<DyeColor, …>`, so each metal has one
/// lantern per colour beside its clear one (see [`LAMP_COLOURS`]).
pub const LANTERN_COLOURS: [&str; 16] = SEAT_COLOURS;

/// The lantern id for a colour (`None` is the clear lantern) and metal:
/// `fancy_gold_lantern`, `red_fancy_iron_lantern`, … (`BCBlocks.FANCY_GOLD_LANTERN`/
/// `FANCY_IRON_LANTERN`, `GroupedHolder<DyeColor, …>`).
#[must_use]
pub fn lantern_id(colour: Option<&str>, metal: &str) -> String {
    match colour {
        Some(colour) => format!("bibliocraft:{colour}_fancy_{metal}_lantern"),
        None => format!("bibliocraft:fancy_{metal}_lantern"),
    }
}

/// Every lantern id, in upstream's registration order: metal-major, the clear
/// lantern then `DyeColor.values()` within each metal.
pub fn lantern_ids() -> impl Iterator<Item = String> {
    LANTERN_METALS.into_iter().flat_map(|metal| {
        std::iter::once(None)
            .chain(LANTERN_COLOURS.iter().copied().map(Some))
            .map(move |colour| lantern_id(colour, metal))
    })
}

/// Upstream's `FancyLanternBlock.useItemOn`: an empty-hand click on a lit lantern
/// extinguishes it (the lantern has no redstone rule of its own, unlike the lamp).
/// Returns the new `lit` value, or `None` when the click does something else.
#[must_use]
pub fn lantern_use(hand_empty: bool, lit: bool) -> Option<bool> {
    (hand_empty && lit).then_some(false)
}

/// Upstream's `FancyLanternBlock.getToolModifiedState` for
/// `ItemAbilities.FIRESTARTER_LIGHT`: a firestarter relights an unlit lantern.
/// Returns the new `lit` value, or `None` when the action does not apply.
#[must_use]
pub fn lantern_relit(lit: bool) -> Option<bool> {
    (!lit).then_some(true)
}

const LANTERN_STANDING: [[f64; 6]; 9] = [
    [0.25, 0.0, 0.25, 0.75, 0.0625, 0.75],
    [0.3125, 0.0625, 0.3125, 0.375, 0.625, 0.375],
    [0.625, 0.0625, 0.3125, 0.6875, 0.625, 0.375],
    [0.3125, 0.0625, 0.625, 0.375, 0.625, 0.6875],
    [0.625, 0.0625, 0.625, 0.6875, 0.625, 0.6875],
    [0.34375, 0.0625, 0.34375, 0.65625, 0.625, 0.65625],
    [0.25, 0.625, 0.25, 0.75, 0.6875, 0.75],
    [0.3125, 0.6875, 0.3125, 0.6875, 0.75, 0.6875],
    [0.375, 0.75, 0.375, 0.625, 0.8125, 0.625],
];
const LANTERN_HANGING: [[f64; 6]; 10] = [
    [0.25, 0.0, 0.25, 0.75, 0.0625, 0.75],
    [0.3125, 0.0625, 0.3125, 0.375, 0.625, 0.375],
    [0.625, 0.0625, 0.3125, 0.6875, 0.625, 0.375],
    [0.3125, 0.0625, 0.625, 0.375, 0.625, 0.6875],
    [0.625, 0.0625, 0.625, 0.6875, 0.625, 0.6875],
    [0.34375, 0.0625, 0.34375, 0.65625, 0.625, 0.65625],
    [0.25, 0.625, 0.25, 0.75, 0.6875, 0.75],
    [0.3125, 0.6875, 0.3125, 0.6875, 0.75, 0.6875],
    [0.375, 0.75, 0.375, 0.625, 0.8125, 0.625],
    [0.40625, 0.8125, 0.40625, 0.59375, 1.0, 0.59375],
];
const LANTERN_WALL_NORTH: [[f64; 6]; 12] = [
    [0.25, 0.0, 0.25, 0.75, 0.0625, 0.75],
    [0.3125, 0.0625, 0.3125, 0.375, 0.625, 0.375],
    [0.625, 0.0625, 0.3125, 0.6875, 0.625, 0.375],
    [0.3125, 0.0625, 0.625, 0.375, 0.625, 0.6875],
    [0.625, 0.0625, 0.625, 0.6875, 0.625, 0.6875],
    [0.34375, 0.0625, 0.34375, 0.65625, 0.625, 0.65625],
    [0.25, 0.625, 0.25, 0.75, 0.6875, 0.75],
    [0.3125, 0.6875, 0.3125, 0.6875, 0.75, 0.6875],
    [0.375, 0.75, 0.375, 0.625, 0.8125, 0.625],
    [0.4375, 0.65625, 0.9375, 0.5625, 0.90625, 1.0],
    [0.46875, 0.70625, 0.875, 0.53125, 0.83125, 0.9375],
    [0.46875, 0.8125, 0.46875, 0.53125, 0.925, 0.9375],
];

/// Upstream's `FancyLanternBlock.getShape` per `(type, facing)`: unlike the lamp,
/// only the wall form is rotated by facing (the standing and hanging forms are
/// identical at every facing); the outline and collision are this one shape.
#[must_use]
pub fn lantern_shape(kind: LampType, facing: model::Facing) -> Vec<[f64; 6]> {
    let boxes: &[[f64; 6]] = match kind {
        LampType::Standing => &LANTERN_STANDING,
        LampType::Hanging => &LANTERN_HANGING,
        LampType::Wall => &LANTERN_WALL_NORTH,
    };
    let quarters = if kind == LampType::Wall {
        facing_quarters(facing)
    } else {
        0
    };
    rotated_boxes(boxes, quarters)
}

// ---------------------------------------------------------------------------
// Slice 11 - the display cases (`DisplayCaseBlock`/`WallDisplayCaseBlock`)
// ---------------------------------------------------------------------------

/// The floor display case block (first wood type and colour carried).
pub const DISPLAY_CASE: &str = "bibliocraft:black_oak_display_case";

/// Every display case colour, in vanilla `DyeColor` order: `BCBlocks.DISPLAY_CASE`/
/// `WALL_DISPLAY_CASE` are `GroupedHolder.Nested` over the wood types and
/// `DyeColor.values()` (the seat's colour order, see [`SEAT_COLOURS`]).
pub const DISPLAY_CASE_COLOURS: [&str; 16] = SEAT_COLOURS;

/// The display case's one slot (`DisplayCaseBlockEntity`:
/// `super(BCBlockEntities.DISPLAY_CASE.get(), 1, 1, pos, state)`).
pub const DISPLAY_CASE_SLOTS: usize = 1;

/// The states a display case declares: the template's four facings times the
/// declared `waterlogged` and `open`.
pub const DISPLAY_CASE_STATES: usize = 16;

/// The floor display case id for a colour and wood type (`BCBlocks.DISPLAY_CASE`).
#[must_use]
pub fn display_case_id(colour: &str, wood: &str) -> String {
    format!("bibliocraft:{colour}_{wood}_display_case")
}

/// The wall display case id for a colour and wood type (`BCBlocks.WALL_DISPLAY_CASE`).
#[must_use]
pub fn wall_display_case_id(colour: &str, wood: &str) -> String {
    format!("bibliocraft:{colour}_{wood}_wall_display_case")
}

/// Every floor display case id, in upstream's registration order: wood-major,
/// then `DyeColor.values()` within each wood (`GroupedHolder.Nested`).
pub fn display_case_ids() -> impl Iterator<Item = String> {
    WOOD_TYPES.into_iter().flat_map(|wood| {
        DISPLAY_CASE_COLOURS
            .iter()
            .map(move |colour| display_case_id(colour, wood))
    })
}

/// Every wall display case id, in the same order.
pub fn wall_display_case_ids() -> impl Iterator<Item = String> {
    WOOD_TYPES.into_iter().flat_map(|wood| {
        DISPLAY_CASE_COLOURS
            .iter()
            .map(move |colour| wall_display_case_id(colour, wood))
    })
}

/// What a click on a display case does (`AbstractDisplayCaseBlock.useItemOn`
/// then `BCFacingInteractibleBlock.useItemOn`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayCaseAction {
    /// Flip `open` (a sneak click).
    Toggle,
    /// Open a closed case.
    Open,
    /// Close an open, empty case on an empty-hand click.
    Close,
    /// Swap the hand and the display slot.
    Swap,
    /// Leave the click to the game.
    Pass,
}

/// The click's action: a sneak click toggles; a closed case opens; an open case
/// with an empty hand and slot closes; otherwise an accessible open case swaps
/// and an inaccessible one passes.
#[must_use]
pub fn display_case_use(
    open: bool,
    sneaking: bool,
    hand_empty: bool,
    slot_empty: bool,
    access: bool,
) -> DisplayCaseAction {
    if sneaking {
        DisplayCaseAction::Toggle
    } else if !open {
        DisplayCaseAction::Open
    } else if hand_empty && slot_empty {
        DisplayCaseAction::Close
    } else if access {
        DisplayCaseAction::Swap
    } else {
        DisplayCaseAction::Pass
    }
}

/// Whether a click reaches the case's slot (`canAccessFromDirection`): the floor
/// case only from its top face, the wall case from the face it faces.
#[must_use]
pub fn display_case_access(wall: bool, facing: model::Facing, face: &str) -> bool {
    if wall {
        facing.id() == face
    } else {
        face == "up"
    }
}

/// The display case's north/south box (`DisplayCaseBlock.Z_SHAPE`).
const DISPLAY_CASE_Z: [f64; 6] = [0.0625, 0.0, 0.0, 0.9375, 0.5, 1.0];

/// The wall display case's north box (`WallDisplayCaseBlock.NORTH_SHAPE`).
const WALL_DISPLAY_CASE_NORTH: [f64; 6] = [0.0625, 0.0, 0.5, 0.9375, 1.0, 1.0];

/// `DisplayCaseBlock.getShape`: the Z box on a north/south facing, its quarter
/// turn on east/west (`state.getValue(FACING).getAxis()`).
#[must_use]
pub fn display_case_shape(facing: model::Facing) -> Vec<[f64; 6]> {
    let quarters = match facing {
        model::Facing::North | model::Facing::South => 0,
        model::Facing::East | model::Facing::West => 1,
    };
    rotated_boxes(&[DISPLAY_CASE_Z], quarters)
}

/// `WallDisplayCaseBlock.getShape`: the north box, rotated per facing.
#[must_use]
pub fn wall_display_case_shape(facing: model::Facing) -> Vec<[f64; 6]> {
    rotated_boxes(&[WALL_DISPLAY_CASE_NORTH], facing_quarters(facing))
}

// ---------------------------------------------------------------------------
// Slice 12 - the potion shelves (`PotionShelfBlock`)
// ---------------------------------------------------------------------------

/// The potion shelf block (`PotionShelfBlock`; the first wood type carried).
pub const POTION_SHELF: &str = "bibliocraft:oak_potion_shelf";

/// The potion shelf id for a wood type (`BCBlocks.POTION_SHELF`).
#[must_use]
pub fn potion_shelf_id(wood: &str) -> String {
    format!("bibliocraft:{wood}_potion_shelf")
}

/// Every potion shelf id, in upstream's wood order.
pub fn potion_shelf_ids() -> impl Iterator<Item = String> {
    WOOD_TYPES.into_iter().map(potion_shelf_id)
}

/// The potion shelf's north-facing boxes (`PotionShelfBlock.NORTH_SHAPE`): the
/// back panel and the two feet.
const POTION_SHELF_NORTH: [[f64; 6]; 3] = [
    [0.0, 0.0625, 0.75, 1.0, 1.0, 1.0],
    [0.0, 0.0, 0.75, 0.0625, 0.0625, 1.0],
    [0.9375, 0.0, 0.75, 1.0, 0.0625, 1.0],
];

/// `PotionShelfBlock.getShape`: the three boxes, rotated per facing.
#[must_use]
pub fn potion_shelf_shape(facing: model::Facing) -> Vec<[f64; 6]> {
    rotated_boxes(&POTION_SHELF_NORTH, facing_quarters(facing))
}

/// `BCFacingInteractibleBlock.canAccessFromDirection`: the potion shelf's
/// cells are reached from the face it faces and from the face behind it.
#[must_use]
pub fn potion_shelf_access(facing: model::Facing, face: &str) -> bool {
    facing.id() == face || facing.opposite().id() == face
}

/// `PotionShelfBlock.lookingAtSlot`: the 3 x 4 cell grid a hit point lands in,
/// row-major from the top-left cell as the block's facing sees it, or `None`
/// outside every cell (upstream's `-1`).
///
/// The grid is read across the axis clockwise of the facing, mirrored when
/// that direction is positive; each cell is 0.21875 wide starting at
/// 0.171875, and each row 0.3125 tall from a 0.90625 top.
#[must_use]
pub fn potion_shelf_slot(facing: model::Facing, hit: [f64; 3], pos: [i32; 3]) -> Option<usize> {
    let across = facing.clockwise();
    let axis = match across {
        model::Facing::East | model::Facing::West => 0,
        model::Facing::North | model::Facing::South => 2,
    };
    let mut hit_x = hit[axis] - f64::from(pos[axis]) + 0.125;
    if matches!(across, model::Facing::East | model::Facing::South) {
        hit_x = 1.25 - hit_x;
    }
    let hit_y = hit[1] - f64::from(pos[1]);
    for row in 0..3usize {
        for column in 0..4usize {
            let min_x = 0.171875 + column as f64 * 0.21875;
            let max_x = min_x + 0.21875;
            let max_y = 0.90625 - row as f64 * 0.3125;
            let min_y = max_y - 0.21875;
            if hit_x >= min_x && hit_x < max_x && hit_y >= min_y && hit_y < max_y {
                return Some(row * 4 + column);
            }
        }
    }
    None
}

/// `BCUtil.swapItem` against a slotCapacity-1 filtered handler (the potion
/// shelf's and the disc rack's): the whole hand stack is inserted or the swap
/// fails, a slot item is taken by an empty hand, and `hand_allowed` is the
/// family tag's answer for the held item.
#[must_use]
pub fn capacity_one_swap(hand_count: u32, hand_allowed: bool, slot_occupied: bool) -> bool {
    if hand_count == 0 && !slot_occupied {
        return false;
    }
    hand_count == 0 || (hand_allowed && hand_count == 1)
}

// ---------------------------------------------------------------------------
// Slice 13 - the cookie jar (`CookieJarBlock`)
// ---------------------------------------------------------------------------

/// The cookie jar (`BCBlocks.COOKIE_JAR` is one `DeferredBlock`).
pub const COOKIE_JAR: &str = "bibliocraft:cookie_jar";

/// The two boxes every jar has (`CookieJarBlock.OPEN_SHAPE`): the body and the
/// neck.
const COOKIE_JAR_OPEN: [[f64; 6]; 2] = [
    [0.125, 0.0, 0.125, 0.875, 0.625, 0.875],
    [0.25, 0.625, 0.25, 0.75, 0.75, 0.75],
];

/// The closed jar's lid (`CookieJarBlock.CLOSED_SHAPE` is the open shape plus it).
const COOKIE_JAR_LID: [f64; 6] = [0.1875, 0.75, 0.1875, 0.8125, 0.875, 0.8125];

/// `CookieJarBlock.getShape`: the body and the neck, plus the lid while closed.
#[must_use]
pub fn cookie_jar_shape(open: bool) -> Vec<[f64; 6]> {
    let mut boxes = COOKIE_JAR_OPEN.to_vec();
    if !open {
        boxes.push(COOKIE_JAR_LID);
    }
    boxes
}

/// `CookieJarBlock.getAnalogOutputSignal`: 15 while open, 0 closed.
#[must_use]
pub fn cookie_jar_signal(open: bool) -> i32 {
    if open { 15 } else { 0 }
}

/// Whether `menu` is the cookie jar's menu - the one whose opening sets its
/// `open` state (`CookieJarBlockEntity`'s opener counter).
#[must_use]
pub fn cookie_jar_menu(menu: &str) -> bool {
    menu == COOKIE_JAR_MENU
}

// ---------------------------------------------------------------------------
// Slice 14 - the disc racks (`DiscRackBlock`/`WallDiscRackBlock`)
// ---------------------------------------------------------------------------

/// The floor disc rack's north/south boxes (`DiscRackBlock.Z_SHAPE`): the back
/// panel and the disc row.
const DISC_RACK_Z: [[f64; 6]; 2] = [
    [0.3125, 0.0, 0.1875, 0.6875, 0.0625, 0.8125],
    [0.375, 0.0625, 0.203125, 0.625, 0.25, 0.796875],
];

/// The wall disc rack's north boxes (`WallDiscRackBlock.NORTH_SHAPE`).
const WALL_DISC_RACK_NORTH: [[f64; 6]; 2] = [
    [0.3125, 0.1875, 0.9375, 0.6875, 0.8125, 1.0],
    [0.375, 0.203125, 0.75, 0.625, 0.796875, 0.9375],
];

/// `DiscRackBlock.getShape`: it reads the facing's **axis**, so the Z boxes
/// serve north and south, and the same boxes turned a quarter serve east and
/// west (`state.getValue(FACING).getAxis()`).
#[must_use]
pub fn disc_rack_shape(facing: model::Facing) -> Vec<[f64; 6]> {
    let quarters = match facing {
        model::Facing::North | model::Facing::South => 0,
        model::Facing::East | model::Facing::West => 1,
    };
    rotated_boxes(&DISC_RACK_Z, quarters)
}

/// `WallDiscRackBlock.getShape`: the north boxes, rotated per facing.
#[must_use]
pub fn wall_disc_rack_shape(facing: model::Facing) -> Vec<[f64; 6]> {
    rotated_boxes(&WALL_DISC_RACK_NORTH, facing_quarters(facing))
}

/// `canAccessFromDirection` of both disc rack forms: the floor rack is
/// reached from above and from the two sides across its facing; the wall rack
/// from the face it faces and the two sides across it. `face` is the state
/// property's spelling (`up`, `north`, ...).
#[must_use]
pub fn disc_rack_access(wall: bool, facing: model::Facing, face: &str) -> bool {
    let facing_x = matches!(facing, model::Facing::East | model::Facing::West);
    let across = if facing_x {
        matches!(face, "north" | "south")
    } else {
        matches!(face, "east" | "west")
    };
    if wall {
        facing.id() == face || across
    } else {
        face == "up" || across
    }
}

/// `DiscRackBlock.lookingAtSlot`: nine slots along the facing's axis. The hit
/// coordinate inside the block is scaled to 16 and offset so slot 0 starts at
/// the positive end of a north/west facing and at the negative end of a
/// south/east one; a value outside `0..9` is no slot (upstream's `-1`, keeping
/// the Java cast's truncation toward zero).
#[must_use]
pub fn disc_rack_slot(facing: model::Facing, hit: [f64; 3], pos: [i32; 3]) -> Option<usize> {
    let x = (hit[0] - f64::from(pos[0])) * 16.0;
    let z = (hit[2] - f64::from(pos[2])) * 16.0;
    let value = match facing {
        model::Facing::South => z - 3.5,
        model::Facing::East => x - 3.5,
        model::Facing::North => 12.5 - z,
        model::Facing::West => 12.5 - x,
    };
    let slot = value as i32;
    (0..DISC_RACK_SLOTS as i32)
        .contains(&slot)
        .then_some(slot as usize)
}

/// `WallDiscRackBlock.lookingAtSlot`: nine slots down the vertical, slot 0 at
/// the top; below the row is no slot.
#[must_use]
pub fn wall_disc_rack_slot(hit: [f64; 3], pos: [i32; 3]) -> Option<usize> {
    let y = (hit[1] - f64::from(pos[1])) * 16.0;
    let slot = (12.5 - y) as i32;
    (0..DISC_RACK_SLOTS as i32)
        .contains(&slot)
        .then_some(slot as usize)
}

/// `DiscRackItem.getPlacementState`: the floor rack faces the look clockwise
/// (`getHorizontalDirection().getClockWise()`). [`model::Facing::from_yaw`] is
/// already the opposite of the look (the template placement rule), so it is
/// turned back to the look first.
#[must_use]
pub fn disc_rack_placement_facing(yaw: f32) -> model::Facing {
    model::Facing::from_yaw(yaw).opposite().clockwise()
}

// ---------------------------------------------------------------------------
// Slice 15 - the dinner plate (`DinnerPlateBlock`)
// ---------------------------------------------------------------------------

/// The dinner plate block (`BCBlocks.DINNER_PLATE`).
pub const DINNER_PLATE: &str = "bibliocraft:dinner_plate";
/// The dinner plate's one slot (`DinnerPlateBlockEntity`: `super(…, 1, …)`).
pub const DINNER_PLATE_SLOTS: usize = 1;
/// The most `progress` a plate's state carries (`DinnerPlateBlock.PROGRESS`, 0..3).
pub const DINNER_PLATE_PROGRESS_MAX: u8 = 3;

/// The dinner plate's fixed fifteen boxes (`DinnerPlateBlock.SHAPE`): the plate
/// and its rim.
const DINNER_PLATE_BOXES: [[f64; 6]; 15] = [
    [0.25, 0.0, 0.3125, 0.75, 0.0625, 0.6875],
    [0.1875, 0.0, 0.375, 0.25, 0.0625, 0.625],
    [0.75, 0.0, 0.375, 0.8125, 0.0625, 0.625],
    [0.71875, 0.03125, 0.34375, 0.78125, 0.09375, 0.65625],
    [0.34375, 0.03125, 0.21875, 0.65625, 0.09375, 0.28125],
    [0.21875, 0.03125, 0.34375, 0.28125, 0.09375, 0.65625],
    [0.34375, 0.03125, 0.71875, 0.65625, 0.09375, 0.78125],
    [0.28125, 0.03125, 0.28125, 0.40625, 0.09375, 0.34375],
    [0.28125, 0.03125, 0.34375, 0.34375, 0.09375, 0.40625],
    [0.59375, 0.03125, 0.28125, 0.71875, 0.09375, 0.34375],
    [0.65625, 0.03125, 0.34375, 0.71875, 0.09375, 0.40625],
    [0.59375, 0.03125, 0.65625, 0.71875, 0.09375, 0.71875],
    [0.65625, 0.03125, 0.59375, 0.71875, 0.09375, 0.65625],
    [0.28125, 0.03125, 0.65625, 0.40625, 0.09375, 0.71875],
    [0.28125, 0.03125, 0.59375, 0.34375, 0.09375, 0.65625],
];

/// `DinnerPlateBlock.getShape`: one fixed shape, whatever the state.
#[must_use]
pub fn dinner_plate_shape() -> Vec<[f64; 6]> {
    DINNER_PLATE_BOXES.to_vec()
}

/// What one click on a dinner plate does (`DinnerPlateBlock.useItemOn`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DinnerPlateUse {
    /// The hand's food went on the empty plate; `progress` resets to 0.
    Fill,
    /// A bite: `progress` advances, and the bite that reaches the maximum eats
    /// the stored food and empties the plate.
    Bite,
    /// Nothing to do: an empty hand on an empty plate (upstream's `PASS`).
    Pass,
}

/// `DinnerPlateBlock.useItemOn`'s branch: a filled plate is bitten whatever the
/// hand holds, an empty one takes food from the hand, and an empty hand passes.
#[must_use]
pub fn dinner_plate_use(hand_food: bool, slot_filled: bool) -> DinnerPlateUse {
    if slot_filled {
        DinnerPlateUse::Bite
    } else if hand_food {
        DinnerPlateUse::Fill
    } else {
        DinnerPlateUse::Pass
    }
}

/// The `progress` a bite writes and whether it finishes the stored food:
/// 0 -> 1 -> 2 -> (0, eaten). A state already at the maximum (unreachable by
/// clicks) eats and resets instead of overflowing upstream's 0..3 property.
#[must_use]
pub fn dinner_plate_bite(progress: u8) -> (u8, bool) {
    let next = progress.saturating_add(1).min(DINNER_PLATE_PROGRESS_MAX);
    let eaten = next == DINNER_PLATE_PROGRESS_MAX;
    (if eaten { 0 } else { next }, eaten)
}

// ---------------------------------------------------------------------------
// Slice 16 - the sword pedestal (`SwordPedestalBlock`)
// ---------------------------------------------------------------------------

/// The sword pedestal block (`BCBlocks.SWORD_PEDESTAL`).
pub const SWORD_PEDESTAL: &str = "bibliocraft:sword_pedestal";
/// The sword pedestal's one slot (`SwordPedestalBlockEntity`:
/// `super(…, 1, 1, …)`).
pub const SWORD_PEDESTAL_SLOTS: usize = 1;
/// The item tag a sword pedestal accepts (`BCTags.Items.SWORD_PEDESTAL_SWORDS`).
pub const SWORD_PEDESTAL_SWORDS: &str = "bibliocraft:sword_pedestal_swords";

/// The sword pedestal's north/south boxes (`SwordPedestalBlock.Z_SHAPE`): the
/// four stepped plinth slabs.
const SWORD_PEDESTAL_Z: [[f64; 6]; 4] = [
    [0.0, 0.0, 0.25, 1.0, 0.0625, 0.75],
    [0.0625, 0.0625, 0.25, 0.9375, 0.125, 0.75],
    [0.125, 0.125, 0.25, 0.875, 0.1875, 0.75],
    [0.1875, 0.1875, 0.25, 0.8125, 0.25, 0.75],
];

/// `SwordPedestalBlock.getShape`: it reads the facing's axis - the Z boxes on
/// north/south, the same boxes turned one quarter on east/west.
#[must_use]
pub fn sword_pedestal_shape(facing: model::Facing) -> Vec<[f64; 6]> {
    let quarters = match facing {
        model::Facing::North | model::Facing::South => 0,
        model::Facing::East | model::Facing::West => 1,
    };
    rotated_boxes(&SWORD_PEDESTAL_Z, quarters)
}

/// `SwordPedestalBlock.canAccessFromDirection`: a click reaches the pedestal
/// from every face but the bottom.
#[must_use]
pub fn sword_pedestal_access(face: &str) -> bool {
    face != "down"
}

/// `SwordPedestalBlock.getAnalogOutputSignal`: 15 while the one slot holds a
/// sword, 0 when it is empty.
#[must_use]
pub fn sword_pedestal_signal(slot_filled: bool) -> i32 {
    if slot_filled { 15 } else { 0 }
}

// ---------------------------------------------------------------------------
// Slice 17 - the clock family (`AbstractClockBlock`, `FancyClockBlock`,
// `WallFancyClockBlock`, `GrandfatherClockBlock` and `ClockBlockEntity`)
// ---------------------------------------------------------------------------

/// The fancy clock block (`BCBlocks.FANCY_CLOCK`).
pub const FANCY_CLOCK: &str = "bibliocraft:oak_fancy_clock";
/// The wall fancy clock block (`BCBlocks.WALL_FANCY_CLOCK`): it has no item of
/// its own, the fancy clock item places it off an up click.
pub const WALL_FANCY_CLOCK: &str = "bibliocraft:oak_wall_fancy_clock";
/// The grandfather clock block (`BCBlocks.GRANDFATHER_CLOCK`): two blocks
/// high, the block entity on the upper half.
pub const GRANDFATHER_CLOCK: &str = "bibliocraft:oak_grandfather_clock";
/// The length of the overworld day the clock face is read over. Upstream reads
/// the overworld timeline's period (`BCUtil.getDayDuration`); the pin exposes
/// the clock time but no period query, and the overworld day is 24000.
pub const CLOCK_DAY_LENGTH: i32 = 24000;
/// How many ticks a redstone trigger keeps `powered` set
/// (`ClockBlockEntity.tick`: `redstoneTick = 2`).
pub const CLOCK_REDSTONE_TICKS: i32 = 2;

/// One of the three forms of the clock family (`BCBlocks.FANCY_CLOCK`,
/// `WALL_FANCY_CLOCK` and `GRANDFATHER_CLOCK`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClockKind {
    /// The floor fancy clock.
    Fancy,
    /// The wall fancy clock, placed by the same item from a side click.
    Wall,
    /// The two-block grandfather clock.
    Grandfather,
}

impl ClockKind {
    /// The form `block` is, if it is one of this family's ids.
    #[must_use]
    pub fn of(block: &str) -> Option<Self> {
        let name = block.strip_prefix("bibliocraft:")?;
        if name.ends_with("_grandfather_clock") {
            Some(Self::Grandfather)
        } else if name.ends_with("_wall_fancy_clock") {
            Some(Self::Wall)
        } else if name.ends_with("_fancy_clock") {
            Some(Self::Fancy)
        } else {
            None
        }
    }

    /// The states the form declares: `facing` x `waterlogged` x `powered`
    /// (16), the grandfather's doubled by `half` (32).
    #[must_use]
    pub const fn state_count(self) -> usize {
        match self {
            Self::Fancy | Self::Wall => 16,
            Self::Grandfather => 32,
        }
    }

    /// Whether the form hangs on a wall.
    #[must_use]
    pub const fn is_wall(self) -> bool {
        matches!(self, Self::Wall)
    }

    /// Whether the form is two blocks high.
    #[must_use]
    pub const fn is_grandfather(self) -> bool {
        matches!(self, Self::Grandfather)
    }
}

/// The half of a grandfather clock (`DoubleBlockHalf`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClockHalf {
    /// The half a placement puts down (the item's block).
    Lower,
    /// The half carrying the block entity and its clock.
    Upper,
}

impl ClockHalf {
    /// The state property's value name.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Lower => "lower",
            Self::Upper => "upper",
        }
    }

    /// The half a `half` property value names.
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "lower" => Some(Self::Lower),
            "upper" => Some(Self::Upper),
            _ => None,
        }
    }

    /// The other half.
    #[must_use]
    pub const fn other(self) -> Self {
        match self {
            Self::Lower => Self::Upper,
            Self::Upper => Self::Lower,
        }
    }
}

/// Every clock block id: 12 wood types x (fancy, wall fancy, grandfather).
pub fn clock_block_ids() -> impl Iterator<Item = String> {
    WOOD_TYPES.iter().flat_map(|wood| {
        ["fancy_clock", "wall_fancy_clock", "grandfather_clock"]
            .map(|suffix| format!("{wood}_{suffix}"))
    })
}

/// The fancy clock's east/west shape boxes (`FancyClockBlock.X_SHAPE`): the
/// case, the face and the six crown studs.
const CLOCK_FANCY_X: [[f64; 6]; 8] = [
    [0.25, 0.0, 0.25, 0.75, 0.0625, 0.75],
    [0.3125, 0.0625, 0.25, 0.6875, 0.875, 0.75],
    [0.3125, 0.875, 0.25, 0.375, 0.9375, 0.3125],
    [0.3125, 0.875, 0.4375, 0.375, 0.9375, 0.5625],
    [0.3125, 0.875, 0.6875, 0.375, 0.9375, 0.75],
    [0.625, 0.875, 0.25, 0.6875, 0.9375, 0.3125],
    [0.625, 0.875, 0.4375, 0.6875, 0.9375, 0.5625],
    [0.625, 0.875, 0.6875, 0.6875, 0.9375, 0.75],
];

/// The wall fancy clock's north shape boxes (`WallFancyClockBlock.NORTH_SHAPE`).
const CLOCK_WALL_NORTH: [[f64; 6]; 7] = [
    [0.25, 0.0625, 0.625, 0.75, 0.875, 1.0],
    [0.25, 0.875, 0.625, 0.3125, 0.9375, 0.6875],
    [0.4375, 0.875, 0.625, 0.5625, 0.9375, 0.6875],
    [0.6875, 0.875, 0.625, 0.75, 0.9375, 0.6875],
    [0.25, 0.875, 0.9375, 0.3125, 0.9375, 1.0],
    [0.4375, 0.875, 0.9375, 0.5625, 0.9375, 1.0],
    [0.6875, 0.875, 0.9375, 0.75, 0.9375, 1.0],
];

/// The grandfather clock's upper-half east/west boxes
/// (`GrandfatherClockBlock.X_SHAPE_TOP`).
const CLOCK_GRANDFATHER_TOP_X: [[f64; 6]; 7] = [
    [0.3125, 0.0, 0.25, 0.6875, 0.875, 0.75],
    [0.3125, 0.875, 0.25, 0.375, 0.9375, 0.3125],
    [0.3125, 0.875, 0.4375, 0.375, 0.9375, 0.5625],
    [0.3125, 0.875, 0.6875, 0.375, 0.9375, 0.75],
    [0.625, 0.875, 0.25, 0.6875, 0.9375, 0.3125],
    [0.625, 0.875, 0.4375, 0.6875, 0.9375, 0.5625],
    [0.625, 0.875, 0.6875, 0.6875, 0.9375, 0.75],
];

/// The grandfather clock's lower-half east/west boxes
/// (`GrandfatherClockBlock.X_SHAPE_BOTTOM`).
const CLOCK_GRANDFATHER_BOTTOM_X: [[f64; 6]; 5] = [
    [0.3125, 0.0625, 0.25, 0.6875, 1.0, 0.75],
    [0.3125, 0.0, 0.25, 0.4375, 0.0625, 0.375],
    [0.3125, 0.0, 0.625, 0.4375, 0.0625, 0.75],
    [0.5625, 0.0, 0.25, 0.6875, 0.0625, 0.375],
    [0.5625, 0.0, 0.625, 0.6875, 0.0625, 0.75],
];

/// `FancyClockBlock.getShape`, `WallFancyClockBlock.getShape` and
/// `GrandfatherClockBlock.getShape`: the fancy and grandfather shapes read the
/// facing's *axis* (the X boxes on east/west), the wall's a shape per facing;
/// the grandfather's also reads its half.
#[must_use]
pub fn clock_shape(kind: ClockKind, facing: model::Facing, half: ClockHalf) -> Vec<[f64; 6]> {
    let axis_x = matches!(facing, model::Facing::East | model::Facing::West);
    match kind {
        ClockKind::Fancy => rotated_boxes(&CLOCK_FANCY_X, if axis_x { 0 } else { 1 }),
        ClockKind::Wall => {
            let quarters = match facing {
                model::Facing::North => 0,
                model::Facing::East => 1,
                model::Facing::South => 2,
                model::Facing::West => 3,
            };
            rotated_boxes(&CLOCK_WALL_NORTH, quarters)
        }
        ClockKind::Grandfather => {
            let boxes: &[[f64; 6]] = match half {
                ClockHalf::Upper => &CLOCK_GRANDFATHER_TOP_X,
                ClockHalf::Lower => &CLOCK_GRANDFATHER_BOTTOM_X,
            };
            rotated_boxes(boxes, if axis_x { 0 } else { 1 })
        }
    }
}

/// `ClockBER.extractRenderState`: the hour hand's rotation in degrees from the
/// day time, the same float arithmetic as upstream
/// (`-((dayTime + dayDuration * 0.25f) % (dayDuration / 2f)) * 0.03f`). A
/// 12-hour face, so half a day repeats.
#[must_use]
pub fn clock_hands_rotation(day_time: i64) -> f32 {
    let day = CLOCK_DAY_LENGTH as f32;
    let offset = day_time as f32 + day * 0.25;
    -(offset % (day / 2.0)) * 0.03
}

/// The minute hand: twelve turns of the hour hand, `(handsRotation * 12) % 360`.
#[must_use]
pub fn clock_minute_rotation(hour_rotation: f32) -> f32 {
    (hour_rotation * 12.0) % 360.0
}

/// The pendulum's swing, `sin((dayTime % 40 - 20) * PI / 20)`: a 40-tick period.
#[must_use]
pub fn clock_pendulum_rotation(day_time: i64) -> f32 {
    let phase = day_time.rem_euclid(40) as f64 - 20.0;
    (phase * std::f64::consts::PI / 20.0).sin() as f32
}

/// The wall-clock hour the face shows (0..23): Minecraft's day starts at 06:00.
#[must_use]
pub fn clock_hour_of_day(day_time: i64) -> i32 {
    ((day_time.rem_euclid(i64::from(CLOCK_DAY_LENGTH)) + 6000) / 1000 % 24) as i32
}

/// The wall-clock minute of the hour (0..59).
#[must_use]
pub fn clock_minute_of_hour(day_time: i64) -> i32 {
    (day_time.rem_euclid(1000) * 60 / 1000) as i32
}

/// `ClockTrigger.getInGameTime`: an in-game hour and minute as a day time -
/// hour 0 is midnight (time 18000), hour 12 noon (6000).
#[must_use]
pub fn clock_trigger_time(hour: i32, minute: i32) -> i32 {
    let day = f64::from(CLOCK_DAY_LENGTH);
    let ticks = f64::from(hour) * day / 24.0 + f64::from(minute) * day / 1440.0 + day * 0.75;
    (ticks as i32) % CLOCK_DAY_LENGTH
}

/// Whether a trigger's in-game time is the current one.
#[must_use]
pub fn clock_trigger_fires(trigger_time: i32, day_time: i64) -> bool {
    trigger_time == day_time.rem_euclid(i64::from(CLOCK_DAY_LENGTH)) as i32
}

/// `ClockBlockEntity.tick`'s trigger scan: `(hour, minute, sound, redstone)`
/// rows matching the day time ask for `(sound, redstone)`.
#[must_use]
pub fn clock_trigger_effects(triggers: &[(i32, i32, bool, bool)], day_time: i64) -> (bool, bool) {
    let mut sound = false;
    let mut redstone = false;
    for &(hour, minute, wants_sound, wants_redstone) in triggers {
        if !clock_trigger_fires(clock_trigger_time(hour, minute), day_time) {
            continue;
        }
        sound |= wants_sound;
        redstone |= wants_redstone;
        if sound && redstone {
            break;
        }
    }
    (sound, redstone)
}

/// A clock's ticking sound (`BCSoundEvents.CLOCK_TICK`/`CLOCK_TOCK`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClockSound {
    /// The even second's tick.
    Tick,
    /// The odd second's tock.
    Tock,
}

impl ClockSound {
    /// The sound event id the tick plays.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Tick => "bibliocraft:clock_tick",
            Self::Tock => "bibliocraft:clock_tock",
        }
    }
}

/// `ClockBlockEntity.tick`'s ticking sound: every 20 ticks while time advances,
/// a tick on the even second and a tock on the odd one.
#[must_use]
pub fn clock_tick_sound(day_time: i64, tick_sound: bool, advance_time: bool) -> Option<ClockSound> {
    if !tick_sound || !advance_time || day_time % 20 != 0 {
        return None;
    }
    Some(if day_time % 40 == 0 {
        ClockSound::Tick
    } else {
        ClockSound::Tock
    })
}

/// The next `(ticks left, powered)` of a redstone pulse: a fired trigger sets
/// two ticks, each tick down consumes one.
#[must_use]
pub fn clock_redstone_pulse(ticks_left: i32) -> (i32, bool) {
    if ticks_left <= 0 {
        (0, false)
    } else {
        let next = ticks_left - 1;
        (next, next > 0)
    }
}

/// `AbstractClockBlock.getAnalogOutputSignal`: 15 while `powered`, else 0.
#[must_use]
pub fn clock_powered_signal(powered: bool) -> i32 {
    if powered { 15 } else { 0 }
}

/// `FancyClockItem.getPlacementState`: an up click places the floor form, any
/// other face the wall form.
#[must_use]
pub fn clock_placement_kind(face_up: bool) -> ClockKind {
    if face_up {
        ClockKind::Fancy
    } else {
        ClockKind::Wall
    }
}

/// `GrandfatherClockBlock.getStateForPlacement`: the lower half places only
/// with room for the upper one above it.
#[must_use]
pub fn grandfather_can_place(space_above: bool) -> bool {
    space_above
}

// ---------------------------------------------------------------------------
// Slice 18 - the typewriter (`TypewriterBlock`, `TypewriterBlockEntity`,
// `TypewriterPage` and `TypewriterPageCloningRecipe`)
// ---------------------------------------------------------------------------

/// The clear typewriter (`BCBlocks.CLEAR_TYPEWRITER`); the 16 coloured ones are
/// `<colour>_typewriter` (`BCBlocks.TYPEWRITER`, a `GroupedHolder` over `DyeColor`).
pub const TYPEWRITER: &str = "bibliocraft:typewriter";
/// The page item a completed typewriter page becomes (`BCItems.TYPEWRITER_PAGE`).
pub const TYPEWRITER_PAGE: &str = "bibliocraft:typewriter_page";
/// The item tag the typewriter's input slot accepts (`BCTags.Items.TYPEWRITER_PAPER`).
pub const TYPEWRITER_PAPER: &str = "bibliocraft:typewriter_paper";
/// The typewriter's slots (`TypewriterBlockEntity.INPUT` + `.OUTPUT`).
pub const TYPEWRITER_SLOTS: usize = 2;
/// The slot paper goes into (`TypewriterBlockEntity.INPUT`).
pub const TYPEWRITER_INPUT: usize = 0;
/// The slot the finished page waits in (`TypewriterBlockEntity.OUTPUT`).
pub const TYPEWRITER_OUTPUT: usize = 1;
/// The lines a page holds before the typewriter emits it
/// (`TypewriterPage.MAX_LINES`).
pub const TYPEWRITER_MAX_LINES: usize = 14;
/// The characters a line holds (`TypewriterPage.MAX_LINE_LENGTH`).
pub const TYPEWRITER_MAX_LINE_LENGTH: usize = 16;

/// Every typewriter block, the clear one first: upstream registers it alone and
/// the coloured ones as a `GroupedHolder` over `DyeColor.values()`.
pub fn typewriter_ids() -> impl Iterator<Item = String> {
    std::iter::once(TYPEWRITER.to_owned()).chain(
        SEAT_COLOURS
            .iter()
            .map(|colour| format!("bibliocraft:{colour}_typewriter")),
    )
}

/// The `paper` state `line` typed lines show (`TypewriterBlock.setPage`:
/// `PAPER` is an integer property 0..7 set to `page.line() / 2`, so the paper
/// rises a stage every two lines and stands at 7 on the last line).
#[must_use]
pub fn typewriter_paper_state(line: usize) -> u8 {
    let stage = line.min(TYPEWRITER_MAX_LINES) / 2;
    u8::try_from(stage).unwrap_or(7)
}

/// Whether `line` completed the page (`TypewriterBlockEntity.setPage`:
/// `page.line() == MAX_LINES` emits the page item and resets the page).
#[must_use]
pub fn typewriter_page_complete(line: usize) -> bool {
    line >= TYPEWRITER_MAX_LINES
}

/// `TypewriterBlockEntity.insertPaper`: one paper goes in while the input slot
/// is empty, or holds the same item and has room under its maximum.
#[must_use]
pub fn typewriter_inserts(input_empty: bool, same_item: bool, count: u32, max: u32) -> bool {
    input_empty || (same_item && count < max)
}

/// `TypewriterPageCloningRecipe.matches` + `assemble`: a grid clones when it
/// holds exactly one written page stack, at least one paper stack and nothing
/// else; the assembled stack is the page with one copy per paper stack.
#[must_use]
pub fn typewriter_clone_copies(pages: u32, paper_stacks: u32, other_stacks: u32) -> Option<u32> {
    (pages == 1 && paper_stacks > 0 && other_stacks == 0).then_some(paper_stacks)
}

// ---------------------------------------------------------------------------
// The printing table
// ---------------------------------------------------------------------------

/// The clear printing table (`BCBlocks.PRINTING_TABLE`).
pub const PRINTING_TABLE: &str = "bibliocraft:printing_table";
/// The iron printing table (`BCBlocks.IRON_PRINTING_TABLE`): the same block
/// entity, the same menu; only its properties (and upstream's tank automation)
/// differ.
pub const IRON_PRINTING_TABLE: &str = "bibliocraft:iron_printing_table";
/// The printing table's slots (`PrintingTableBlockEntity`: a 3 x 3 recipe grid,
/// the right input and the result).
pub const PRINTING_TABLE_SLOTS: usize = 11;
/// The right input slot, `PrintingTableMenu`'s `ResourceHandlerSlot` at 90,35.
pub const PRINTING_TABLE_RIGHT: usize = 9;
/// The result slot, `PrintingTableMenu.ResultSlot` at 142,35.
pub const PRINTING_TABLE_RESULT: usize = 10;
/// The printing table's menu type (`data/bibliocraft/horizon/menu/printing_table.json`).
pub const PRINTING_TABLE_MENU: &str = "bibliocraft:printing_table";
/// The recipe type the printing table's recipes are filed under
/// (`BCRecipes.PRINTING_TABLE`).
pub const PRINTING_TABLE_RECIPE: &str = "bibliocraft:printing_table";
/// The serializer of the page-binding recipe
/// (`PrintingTableBindingTypewriterPagesRecipe`).
pub const BINDING_TYPEWRITER_PAGES: &str = "bibliocraft:printing_table_binding_typewriter_pages";
/// The book the page-binding recipe makes (`Items.WRITTEN_BOOK`).
pub const WRITTEN_BOOK: &str = "minecraft:written_book";
/// The binding recipe's duration in ticks (`typewriter_pages_binding.json`).
pub const BINDING_DURATION: i32 = 200;
/// The component the bound book carries (`DataComponents.WRITTEN_BOOK_CONTENT`).
pub const WRITTEN_BOOK_CONTENT: &str = "minecraft:written_book_content";

/// `PrintingTableBlock.getShape`: the table top and its four rim strips, the
/// X shape on an east/west facing (`ShapeUtil.rotate(Z_SHAPE, CLOCKWISE_90)`).
#[must_use]
pub fn printing_table_shape(facing: model::Facing) -> Vec<[f64; 6]> {
    let north = vec![
        [0.0, 0.0, 0.0, 1.0, 0.9375, 1.0],
        [0.0, 0.9375, 0.0, 0.0625, 1.0, 1.0],
        [0.1875, 0.9375, 0.0, 0.25, 1.0, 1.0],
        [0.75, 0.9375, 0.0, 0.8125, 1.0, 1.0],
        [0.9375, 0.9375, 0.0, 1.0, 1.0, 1.0],
    ];
    match facing {
        model::Facing::East | model::Facing::West => north
            .into_iter()
            .map(|box3| {
                let min = [box3[0], box3[1], box3[2]];
                let max = [box3[3], box3[4], box3[5]];
                let turned = model::rotate_y(model::Box3::new(min, max), 1);
                turned.to_array()
            })
            .collect(),
        model::Facing::North | model::Facing::South => north,
    }
}

/// `PrintingTableBindingTypewriterPagesRecipe.concatTypewriterPageText`: one
/// book page from a typewriter page's lines, one line per row, each line closed
/// by a newline.
///
/// Upstream closes a non-empty line only when `line.length() < MAX_LINES` (14),
/// a line *length* compared with the maximum line *count*: a 14-16 character
/// line would run into the next one. The port closes every line (see notes.md,
/// `## Upstream defects fixed`).
#[must_use]
pub fn page_text(lines: &[String]) -> String {
    let mut text = String::new();
    for line in lines {
        text.push_str(line);
        text.push('\n');
    }
    text
}

/// `PrintingTableBindingTypewriterPagesRecipe.matches`: at least one page
/// stack in the 3 x 3 grid, every non-empty grid stack a written page, and a
/// right input the recipe's ingredient accepts.
#[must_use]
pub fn binding_matches(
    non_empty: usize,
    pages: usize,
    right_present: bool,
    right_allowed: bool,
) -> bool {
    non_empty > 0 && right_present && right_allowed && non_empty == pages
}

/// `PrintingTableBlockEntity.tick`: the duration advances while a recipe is
/// active and the tank is full (an experience-free recipe is always full), and
/// a duration that reaches the maximum finishes the recipe and resets.
#[must_use]
pub fn binding_advance(duration: i32, max_duration: i32, experience_full: bool) -> (i32, bool) {
    let mut duration = duration;
    if duration < max_duration && experience_full {
        duration += 1;
    }
    if max_duration > 0 && duration >= max_duration {
        (0, true)
    } else {
        (duration, false)
    }
}

/// `PrintingTableBlockEntity.calculateRecipe`: the result fits the result slot
/// when it is empty, or holds the same item with the same components and the
/// count stays under the item's maximum (`ItemStack.isSameItemSameComponents`).
#[must_use]
pub fn result_fits(
    output_empty: bool,
    same_item: bool,
    same_components: bool,
    output_count: u32,
    result_count: u32,
    max_stack: u32,
) -> bool {
    if output_empty {
        return true;
    }
    same_item && same_components && output_count.saturating_add(result_count) <= max_stack
}

// ---------------------------------------------------------------------------
// Slice 20 - the labels (`LabelBlock`)
// ---------------------------------------------------------------------------

/// The label block (`LabelBlock`; the first wood type carried).
pub const LABEL: &str = "bibliocraft:oak_label";

/// The label's slots (`LabelBlockEntity`: `super(…, 3, 1, …)` - three slots of
/// capacity one).
pub const LABEL_SLOTS: usize = 3;

/// The label's menu type (`data/bibliocraft/horizon/menu/label.json`).
pub const LABEL_MENU: &str = "bibliocraft:label";

/// The label id for a wood type (`BCBlocks.LABEL` is a `GroupedHolder` over
/// every wood type).
#[must_use]
pub fn label_id(wood: &str) -> String {
    format!("bibliocraft:{wood}_label")
}

/// Every label id, in upstream's wood order.
pub fn label_ids() -> impl Iterator<Item = String> {
    WOOD_TYPES.into_iter().map(label_id)
}

/// The label's north-facing boxes (`LabelBlock.NORTH_SHAPE`): the back plate,
/// its two side posts and the two lips.
const LABEL_NORTH: [[f64; 6]; 5] = [
    [0.1875, 0.0625, 0.96875, 0.8125, 0.4375, 1.0],
    [0.78125, 0.0625, 0.9375, 0.8125, 0.4375, 0.96875],
    [0.1875, 0.0625, 0.9375, 0.21875, 0.4375, 0.96875],
    [0.21875, 0.0625, 0.9375, 0.78125, 0.09375, 0.96875],
    [0.21875, 0.40625, 0.9375, 0.78125, 0.4375, 0.96875],
];

/// `LabelBlock.getShape`: the five boxes, rotated per facing.
#[must_use]
pub fn label_shape(facing: model::Facing) -> Vec<[f64; 6]> {
    rotated_boxes(&LABEL_NORTH, facing_quarters(facing))
}

/// `LabelBlock.getLightEmission`: the summed light of the three stored blocks,
/// capped at 15.
///
/// Each stored block's own light is read in the glue (a stack that places no
/// block is 0, and so is a stored label: its state's own light is 0), so this
/// rule is the sum and the cap.
#[must_use]
pub fn label_light(levels: [u8; LABEL_SLOTS]) -> u8 {
    let sum: u16 = levels.iter().map(|&level| u16::from(level)).sum();
    u8::try_from(sum.min(15)).unwrap_or(15)
}

/// The position of the block a label click is forwarded to: the block it is
/// attached to, at `pos` offset opposite its facing
/// (`LabelBlock.useWithoutItem`'s `pos.offset(facing.getOpposite())`).
#[must_use]
pub fn label_forward(facing: model::Facing, pos: [i32; 3]) -> [i32; 3] {
    let step = facing.opposite().step();
    [pos[0] + step[0], pos[1] + step[1], pos[2] + step[2]]
}

// ---------------------------------------------------------------------------
// Slice 21 - the fancy armour stands (`FancyArmorStandBlock`)
// ---------------------------------------------------------------------------

/// The fancy armour stand block (`BCBlocks.FANCY_ARMOR_STAND`; the first wood
/// type carried).
pub const FANCY_ARMOR_STAND: &str = "bibliocraft:oak_fancy_armor_stand";

/// The iron fancy armour stand (`BCBlocks.IRON_FANCY_ARMOR_STAND`): a separate
/// block outside the wood-type group.
pub const IRON_FANCY_ARMOR_STAND: &str = "bibliocraft:iron_fancy_armor_stand";

/// The stand's slots (`FancyArmorStandBlockEntity`: `super(…, 4, 1, …)` - four
/// equipment slots of capacity one).
pub const FANCY_ARMOR_STAND_SLOTS: usize = 4;

/// The stand's menu type (`data/bibliocraft/horizon/menu/fancy_armor_stand.json`).
pub const FANCY_ARMOR_STAND_MENU: &str = "bibliocraft:fancy_armor_stand";

/// The equipment slot each stand slot takes, in menu order
/// (`FancyArmorStandMenu.addSlots`: HEAD, CHEST, LEGS, FEET; the slot index is
/// `3 - EquipmentSlot.getIndex()`).
pub const FANCY_ARMOR_STAND_EQUIPMENT: [&str; FANCY_ARMOR_STAND_SLOTS] =
    ["head", "chest", "legs", "feet"];

/// The stand id for a wood type (`BCBlocks.FANCY_ARMOR_STAND` is a
/// `GroupedHolder` over every wood type).
#[must_use]
pub fn fancy_armor_stand_id(wood: &str) -> String {
    format!("bibliocraft:{wood}_fancy_armor_stand")
}

/// Every stand id: the wood types in upstream's order, then the iron one
/// (`BCBlocks.IRON_FANCY_ARMOR_STAND`, registered after the group).
pub fn fancy_armor_stand_ids() -> impl Iterator<Item = String> {
    WOOD_TYPES
        .into_iter()
        .map(fancy_armor_stand_id)
        .chain(std::iter::once(IRON_FANCY_ARMOR_STAND.to_owned()))
}

/// The stand's bottom-half north/south boxes (`FancyArmorStandBlock.Z_SHAPE_BOTTOM`):
/// the plinth and the post.
const FANCY_ARMOR_STAND_Z_BOTTOM: [[f64; 6]; 2] = [
    [0.0, 0.0, 0.0, 1.0, 0.125, 1.0],
    [0.375, 0.125, 0.375, 0.625, 1.0, 0.625],
];

/// The stand's top-half north/south boxes (`FancyArmorStandBlock.Z_SHAPE_TOP`):
/// the post and the shoulders.
const FANCY_ARMOR_STAND_Z_TOP: [[f64; 6]; 2] = [
    [0.375, 0.0, 0.375, 0.625, 0.875, 0.625],
    [0.0625, 0.125, 0.375, 0.9375, 0.5, 0.625],
];

/// `FancyArmorStandBlock.getShape`: it reads the facing's **axis**, so the Z
/// boxes serve north and south and the same boxes turned one quarter serve
/// east and west (`X_SHAPE_* = ShapeUtil.rotate(Z_SHAPE_*, CLOCKWISE_90)`),
/// per half.
#[must_use]
pub fn fancy_armor_stand_shape(facing: model::Facing, half: &str) -> Vec<[f64; 6]> {
    let boxes = if half == "upper" {
        &FANCY_ARMOR_STAND_Z_TOP
    } else {
        &FANCY_ARMOR_STAND_Z_BOTTOM
    };
    let quarters = match facing {
        model::Facing::North | model::Facing::South => 0,
        model::Facing::East | model::Facing::West => 1,
    };
    rotated_boxes(boxes, quarters)
}

/// `FancyArmorStandBlock.lookingAtSlot`: the equipment slot a hit lands on,
/// read from the hit's height inside the block - the upper half splits at 0.5
/// (chest below, head above), the lower at 0.4375 (feet below, legs above) -
/// as the menu's slot index (`3 - EquipmentSlot.getIndex()`).
#[must_use]
pub fn fancy_armor_stand_slot(half: &str, hit_y: f64) -> usize {
    if half == "upper" {
        if hit_y < 0.5 { 1 } else { 0 }
    } else if hit_y < 0.4375 {
        3
    } else {
        2
    }
}

/// `FancyArmorStandBlockEntity.isValid`: a slot takes only the armour piece
/// whose `equippable` slot is its own (`3 - index`), or nothing.
#[must_use]
pub fn fancy_armor_stand_accepts(index: usize, equippable_slot: Option<&str>) -> bool {
    FANCY_ARMOR_STAND_EQUIPMENT
        .get(index)
        .is_some_and(|expected| equippable_slot == Some(*expected))
}

/// `FancyArmorStandBlock.canAccessFromDirection`: the stand is reached from
/// every face but the vertical ones (the sides of both halves).
#[must_use]
pub fn fancy_armor_stand_access(face: &str) -> bool {
    face != "up" && face != "down"
}

/// `FancyArmorStandBlock.getStateForPlacement`: the two-block stand needs room
/// above (as the grandfather clock does) and places its lower half.
#[must_use]
pub fn fancy_armor_stand_can_place(space_above: bool) -> bool {
    space_above
}

/// The half a two-block stand's other block carries.
#[must_use]
pub fn fancy_armor_stand_other_half(half: &str) -> &'static str {
    if half == "upper" { "lower" } else { "upper" }
}

/// The position of the stand's lower half: `pos` itself for `lower`, one block
/// below for `upper` (the half the block entity lives on).
#[must_use]
pub fn fancy_armor_stand_lower_pos(half: &str, pos: [i32; 3]) -> [i32; 3] {
    if half == "upper" {
        [pos[0], pos[1] - 1, pos[2]]
    } else {
        pos
    }
}

// ---------------------------------------------------------------------------
// Slice 22 - the tool racks (`ToolRackBlock`)
// ---------------------------------------------------------------------------

/// The tool rack block (`ToolRackBlock`; the first wood type carried).
pub const TOOL_RACK: &str = "bibliocraft:oak_tool_rack";

/// The tool rack id for a wood type (`BCBlocks.TOOL_RACK`).
#[must_use]
pub fn tool_rack_id(wood: &str) -> String {
    format!("bibliocraft:{wood}_tool_rack")
}

/// Every tool rack id, in upstream's wood order.
pub fn tool_rack_ids() -> impl Iterator<Item = String> {
    WOOD_TYPES.into_iter().map(tool_rack_id)
}

/// The tool rack's north-facing boxes (`ToolRackBlock.NORTH_SHAPE`): the frame,
/// the back panel and the eight pegs.
const TOOL_RACK_NORTH: [[f64; 6]; 13] = [
    [0.0625, 0.9375, 0.5, 0.9375, 1.0, 1.0],
    [0.9375, 0.0, 0.5, 1.0, 1.0, 1.0],
    [0.0, 0.0, 0.5, 0.0625, 1.0, 1.0],
    [0.0625, 0.0, 0.5, 0.9375, 0.0625, 1.0],
    [0.0625, 0.0625, 0.5625, 0.9375, 0.9375, 1.0],
    [0.75, 0.0625, 0.5, 0.8125, 0.125, 0.5625],
    [0.625, 0.1875, 0.5, 0.6875, 0.25, 0.5625],
    [0.3125, 0.0625, 0.5, 0.375, 0.125, 0.5625],
    [0.1875, 0.1875, 0.5, 0.25, 0.25, 0.5625],
    [0.75, 0.5, 0.5, 0.8125, 0.5625, 0.5625],
    [0.625, 0.625, 0.5, 0.6875, 0.6875, 0.5625],
    [0.3125, 0.5, 0.5, 0.375, 0.5625, 0.5625],
    [0.1875, 0.625, 0.5, 0.25, 0.6875, 0.5625],
];

/// `ToolRackBlock.getShape`: the thirteen boxes, rotated per facing.
#[must_use]
pub fn tool_rack_shape(facing: model::Facing) -> Vec<[f64; 6]> {
    rotated_boxes(&TOOL_RACK_NORTH, facing_quarters(facing))
}

/// `ToolRackBlock.canAccessFromDirection`: only the face the rack faces
/// reaches its cells (unlike [`potion_shelf_access`], its default).
#[must_use]
pub fn tool_rack_access(facing: model::Facing, face: &str) -> bool {
    facing.id() == face
}

/// `ToolRackBlock.lookingAtSlot`: the 2 x 2 cell grid a hit point lands in,
/// row-major from the top-left cell as the block's facing sees it, or `None`
/// outside every cell (upstream's `-1`).
///
/// The grid is read across the axis clockwise of the facing, mirrored when
/// that direction is positive; each cell is 0.4375 wide starting at 0.0625, and
/// each row 0.4375 tall from a 0.9375 top.
#[must_use]
pub fn tool_rack_slot(facing: model::Facing, hit: [f64; 3], pos: [i32; 3]) -> Option<usize> {
    let across = facing.clockwise();
    let axis = match across {
        model::Facing::East | model::Facing::West => 0,
        model::Facing::North | model::Facing::South => 2,
    };
    let mut hit_x = hit[axis] - f64::from(pos[axis]);
    if matches!(across, model::Facing::East | model::Facing::South) {
        hit_x = 1.0 - hit_x;
    }
    let hit_y = hit[1] - f64::from(pos[1]);
    for row in 0..2usize {
        for column in 0..2usize {
            let min_x = 0.0625 + column as f64 * 0.4375;
            let max_x = min_x + 0.4375;
            let max_y = 0.9375 - row as f64 * 0.4375;
            let min_y = max_y - 0.4375;
            if hit_x >= min_x && hit_x < max_x && hit_y >= min_y && hit_y < max_y {
                return Some(row * 2 + column);
            }
        }
    }
    None
}

// ---------------------------------------------------------------------------
// Slice 23 - the fancy signs (`AbstractFancySignBlock`/`FancySignBlock`/`WallFancySignBlock`)
// ---------------------------------------------------------------------------

/// The fancy sign (`FancySignBlock`; the first wood type carried). Its item
/// places either this form or [`WALL_FANCY_SIGN`].
pub const FANCY_SIGN: &str = "bibliocraft:oak_fancy_sign";
/// The wall fancy sign (`WallFancySignBlock`): no item of its own.
pub const WALL_FANCY_SIGN: &str = "bibliocraft:oak_wall_fancy_sign";
/// Lines per face (`FancySignContent.withSize(16)` in `FancySignBlockEntity`'s
/// constructor).
pub const FANCY_SIGN_LINES: usize = 16;
/// The item tag that waxes a sign (`BCTags.Items.FANCY_SIGN_WAX`).
pub const FANCY_SIGN_WAX: &str = "bibliocraft:fancy_sign_wax";

/// The fancy sign id for a wood type (`BCBlocks.FANCY_SIGN`).
#[must_use]
pub fn fancy_sign_id(wood: &str) -> String {
    format!("bibliocraft:{wood}_fancy_sign")
}

/// Every fancy sign id, in upstream's wood order.
pub fn fancy_sign_ids() -> impl Iterator<Item = String> {
    WOOD_TYPES.into_iter().map(fancy_sign_id)
}

/// The wall fancy sign id for a wood type (`BCBlocks.WALL_FANCY_SIGN`).
#[must_use]
pub fn wall_fancy_sign_id(wood: &str) -> String {
    format!("bibliocraft:{wood}_wall_fancy_sign")
}

/// Every wall fancy sign id, in upstream's wood order.
pub fn wall_fancy_sign_ids() -> impl Iterator<Item = String> {
    WOOD_TYPES.into_iter().map(wall_fancy_sign_id)
}

/// One face of a sign: the block-entity key its content saves under
/// (`FancySignBlockEntity.FRONT_CONTENT_KEY`/`BACK_CONTENT_KEY`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FancySignSide {
    /// The face the sign shows when it faces the placing player.
    Front,
    /// The other face.
    Back,
}

impl FancySignSide {
    /// Both faces.
    pub const ALL: [Self; 2] = [Self::Front, Self::Back];

    /// The side's command and readout name.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Front => "front",
            Self::Back => "back",
        }
    }

    /// The side a name selects, or `None` for another name.
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|side| side.id() == id)
    }

    /// The block entity compound key the side's content saves under.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Front => "front_content",
            Self::Back => "back_content",
        }
    }
}

/// The standing sign's north-facing boxes (`FancySignBlock.Z_SHAPE`): the two
/// posts, the frame, the board and the two feet.
const FANCY_SIGN_Z: [[f64; 6]; 9] = [
    [0.9375, 0.1875, 0.4375, 1.0, 0.8125, 0.5625],
    [0.0, 0.1875, 0.4375, 0.0625, 0.8125, 0.5625],
    [0.0625, 0.75, 0.4375, 0.9375, 0.8125, 0.5625],
    [0.0625, 0.1875, 0.4375, 0.9375, 0.25, 0.5625],
    [0.0625, 0.25, 0.46875, 0.9375, 0.75, 0.53125],
    [0.625, 0.0, 0.4375, 0.75, 0.0625, 0.5625],
    [0.65625, 0.0625, 0.46875, 0.71875, 0.1875, 0.53125],
    [0.25, 0.0, 0.4375, 0.375, 0.0625, 0.5625],
    [0.28125, 0.0625, 0.46875, 0.34375, 0.1875, 0.53125],
];

/// The hanging sign's north-facing boxes (`Z_SHAPE_HANGING`): the same frame
/// and board, the two posts hung from the top.
const FANCY_SIGN_Z_HANGING: [[f64; 6]; 9] = [
    [0.9375, 0.1875, 0.4375, 1.0, 0.8125, 0.5625],
    [0.0, 0.1875, 0.4375, 0.0625, 0.8125, 0.5625],
    [0.0625, 0.75, 0.4375, 0.9375, 0.8125, 0.5625],
    [0.0625, 0.1875, 0.4375, 0.9375, 0.25, 0.5625],
    [0.0625, 0.25, 0.46875, 0.9375, 0.75, 0.53125],
    [0.625, 0.9375, 0.4375, 0.75, 1.0, 0.5625],
    [0.65625, 0.8125, 0.46875, 0.71875, 0.9375, 0.53125],
    [0.25, 0.9375, 0.4375, 0.375, 1.0, 0.5625],
    [0.28125, 0.8125, 0.46875, 0.34375, 0.9375, 0.53125],
];

/// `FancySignBlock.getShape`: the face's box set, turned a quarter for the X
/// axis (`X_SHAPE = rotate(Z_SHAPE, CLOCKWISE_90)` - north and south share one
/// set, east and west the other, because the sign is symmetric along its axis).
#[must_use]
pub fn fancy_sign_shape(facing: model::Facing, hanging: bool) -> Vec<[f64; 6]> {
    let boxes: &[[f64; 6]] = if hanging {
        &FANCY_SIGN_Z_HANGING
    } else {
        &FANCY_SIGN_Z
    };
    let quarters = match facing {
        model::Facing::East | model::Facing::West => 1,
        model::Facing::North | model::Facing::South => 0,
    };
    rotated_boxes(boxes, quarters)
}

/// The wall sign's north-facing boxes (`WallFancySignBlock.NORTH_SHAPE`): the
/// two posts, the frame, and the board.
const WALL_FANCY_SIGN_NORTH: [[f64; 6]; 5] = [
    [0.9375, 0.1875, 0.875, 1.0, 0.8125, 1.0],
    [0.0, 0.1875, 0.875, 0.0625, 0.8125, 1.0],
    [0.0625, 0.75, 0.875, 0.9375, 0.8125, 1.0],
    [0.0625, 0.1875, 0.875, 0.9375, 0.25, 1.0],
    [0.0625, 0.25, 0.90625, 0.9375, 0.75, 1.0],
];

/// `WallFancySignBlock.getShape`: the five boxes per facing
/// (`EAST = rotate(NORTH, CLOCKWISE_90)` and so on).
#[must_use]
pub fn wall_fancy_sign_shape(facing: model::Facing) -> Vec<[f64; 6]> {
    rotated_boxes(&WALL_FANCY_SIGN_NORTH, facing_quarters(facing))
}

/// Which face a click edits. The floor form opens the side whose axis matches
/// the facing (`FancySignBlock.useWithoutItem`: the front from the facing
/// side, the back from behind); the wall form always edits the front, the only
/// face it shows (`WallFancySignBlock.useWithoutItem` passes `false`). `None`
/// for a click on the top or bottom of a floor sign.
#[must_use]
pub fn fancy_sign_side(wall: bool, facing: model::Facing, face: &str) -> Option<FancySignSide> {
    if wall {
        return Some(FancySignSide::Front);
    }
    if face == facing.id() {
        Some(FancySignSide::Front)
    } else if face == facing.opposite().id() {
        Some(FancySignSide::Back)
    } else {
        None
    }
}

/// `AbstractFancySignBlock.useItemOn`'s waxing: honeycomb waxes an unwaxed
/// sign and an axe unwaxes a waxed one; anything else changes nothing.
#[must_use]
pub fn fancy_sign_wax(waxed: bool, honeycomb: bool, axe: bool) -> Option<bool> {
    match (waxed, honeycomb, axe) {
        (false, true, _) => Some(true),
        (true, _, true) => Some(false),
        _ => None,
    }
}

/// `AbstractFancySignBlock.useItemOn`: an item custom-named `Dinnerbone` or
/// `Grumm` flips the sign (exact names, as upstream compares them).
#[must_use]
pub fn fancy_sign_flips(name: Option<&str>) -> bool {
    matches!(name, Some("Dinnerbone" | "Grumm"))
}

/// `FancySignItem.getPlacementState`: a ceiling click hangs the sign
/// (`hanging = context.getClickedFace() == Direction.DOWN`).
#[must_use]
pub fn fancy_sign_hanging(face: &str) -> bool {
    face == "down"
}

/// `FancySignItem.getPlacementState`: a horizontal click places the wall form.
#[must_use]
pub fn fancy_sign_wall(face: &str) -> bool {
    model::Facing::from_id(face).is_some()
}

/// The wall form's facing: the face it is mounted on (vanilla's wall-sign
/// direction; upstream approximates it with the look's opposite).
#[must_use]
pub fn fancy_sign_wall_facing(face: &str) -> Option<model::Facing> {
    model::Facing::from_id(face)
}

/// The sixteen lines of one face, padded with blanks and truncated to
/// [`FANCY_SIGN_LINES`] (`FancySignContent.withSize(16)`).
#[must_use]
pub fn fancy_sign_lines(stored: &[String]) -> Vec<String> {
    let mut lines: Vec<String> = stored.iter().take(FANCY_SIGN_LINES).cloned().collect();
    lines.resize(FANCY_SIGN_LINES, String::new());
    lines
}

/// One line of a face, or `None` outside the sixteen.
#[must_use]
pub fn fancy_sign_line(stored: &[String], line: usize) -> Option<String> {
    fancy_sign_lines(stored).into_iter().nth(line)
}

/// Write one line of a face; `false` outside the sixteen (the screen clamps
/// the index the same way).
pub fn fancy_sign_write(lines: &mut [String], line: usize, text: &str) -> bool {
    match lines.get_mut(line) {
        Some(slot) => {
            *slot = text.to_owned();
            true
        }
        None => false,
    }
}

// ---------------------------------------------------------------------------
// The fancy crafter
// ---------------------------------------------------------------------------

/// The fancy crafter block (`FancyCrafterBlock`; the first wood type carried).
pub const FANCY_CRAFTER: &str = "bibliocraft:oak_fancy_crafter";
/// The fancy crafter's menu type (`data/bibliocraft/horizon/menu/fancy_crafter.json`).
pub const FANCY_CRAFTER_MENU: &str = "bibliocraft:fancy_crafter";
/// The 3 x 3 grid's cell count and the index of its first slot
/// (`FancyCrafterBlockEntity.CRAFTING_SLOTS = WIDTH * HEIGHT`).
pub const FANCY_CRAFTER_GRID: usize = 9;
/// The crafting result's block-entity slot (`CRAFTING_RESULT_SLOT_INDEX =
/// CRAFTING_SLOTS`). In the menu the result is the menu's own slot, as the pin's
/// crafting menu declares it; the block entity keeps upstream's slot for the
/// auto-craft's input view.
pub const FANCY_CRAFTER_RESULT: usize = FANCY_CRAFTER_GRID;
/// The storage slots after the result (`STORAGE_SLOTS = 8`): what the craft
/// consumes before the grid's own items.
pub const FANCY_CRAFTER_STORAGE: usize = 8;
/// The block entity's slots: the grid, the result and the storage.
pub const FANCY_CRAFTER_SLOTS: usize = FANCY_CRAFTER_GRID + 1 + FANCY_CRAFTER_STORAGE;
/// The crafting grid's width and height (`WIDTH = HEIGHT = 3`).
pub const FANCY_CRAFTER_SIZE: u32 = 3;
/// The ticks one craft takes (`MAX_CRAFTING_TICKS = 6`).
pub const FANCY_CRAFTER_CRAFT_TICKS: i64 = 6;

/// Every fancy crafter, in upstream's wood registration order.
pub fn fancy_crafter_ids() -> impl Iterator<Item = String> {
    WOOD_TYPES
        .iter()
        .map(|wood| format!("bibliocraft:{wood}_fancy_crafter"))
}

/// `FancyCrafterBlock.NORTH_SHAPE`: the base, the front posts and shelf, the
/// middle board, the top frame and the cap.
const FANCY_CRAFTER_NORTH: [[f64; 6]; 7] = [
    [0.0, 0.0, 0.0, 1.0, 0.25, 1.0],
    [0.0, 0.25, 0.0625, 1.0, 0.625, 1.0],
    [0.0, 0.25, 0.0, 0.125, 0.625, 0.0625],
    [0.875, 0.25, 0.0, 1.0, 0.625, 0.0625],
    [0.0, 0.625, 0.0, 1.0, 0.875, 1.0],
    [0.0625, 0.875, 0.0625, 0.9375, 0.9375, 0.9375],
    [0.0, 0.9375, 0.0, 1.0, 1.0, 1.0],
];

/// `FancyCrafterBlock.getShape`: the seven boxes, rotated per facing.
#[must_use]
pub fn fancy_crafter_shape(facing: model::Facing) -> Vec<[f64; 6]> {
    rotated_boxes(&FANCY_CRAFTER_NORTH, facing_quarters(facing))
}

/// `FancyCrafterBlockEntity.getRedstoneSignal`: one per grid slot that holds an
/// item, or is disabled (the disabled slots are not ported, so a slot counts
/// when it is filled).
#[must_use]
pub fn fancy_crafter_signal(grid_filled: &[bool]) -> i32 {
    i32::try_from(grid_filled.iter().filter(|filled| **filled).count()).unwrap_or(15)
}

/// The auto-craft cadence: one craft every [`FANCY_CRAFTER_CRAFT_TICKS`] while
/// powered.
///
/// Upstream saves a `crafting_ticks_remaining` counter in the block entity and
/// counts it down in its tick. At this pin a block entity's own tick writes are
/// reverted, so the port derives the same cadence from the level's game time
/// instead of persisting a counter (notes.md, deviation).
#[must_use]
pub fn fancy_crafter_crafts(game_time: i64) -> bool {
    game_time.rem_euclid(FANCY_CRAFTER_CRAFT_TICKS) == 0
}

/// One craft's consumption, upstream's post-craft loop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CraftConsumption {
    /// How many items each grid cell loses (one per cell at most).
    pub grid: Vec<u32>,
    /// How many items each storage slot loses.
    pub storage: Vec<u32>,
}

/// Where a craft's consumption lands: for every filled grid cell, a storage slot
/// holding the same item is spent first (the grid cell keeps its stack and is
/// refilled from storage), otherwise the cell loses one.
///
/// This is `FancyCrafterBlockEntity.tick`'s loop: it grows each matching input
/// snapshot by one and shrinks the storage stack, then shrinks every input by
/// one, so a cell the storage paid for ends unchanged.
#[must_use]
pub fn fancy_crafter_consumption<T: Copy + PartialEq>(
    grid: &[Option<T>],
    storage: &[(Option<T>, u32)],
) -> CraftConsumption {
    let mut left: Vec<u32> = storage.iter().map(|(_, count)| *count).collect();
    let mut plan = CraftConsumption {
        grid: vec![0; grid.len()],
        storage: vec![0; storage.len()],
    };
    for (cell, item) in grid.iter().enumerate() {
        let Some(item) = item else {
            continue;
        };
        let paid = storage
            .iter()
            .enumerate()
            .position(|(slot, (held, _))| *held == Some(*item) && left[slot] > 0);
        match paid {
            Some(slot) => {
                left[slot] -= 1;
                plan.storage[slot] += 1;
            }
            None => plan.grid[cell] += 1,
        }
    }
    plan
}

/// `FancyCrafterBlockEntity.getItemCapability`: the down face is the output
/// side (upstream's output handler exposes no slot), every other face the
/// inputs. `face` is a direction id (`down`, `up`, `north`, …).
#[must_use]
pub fn fancy_crafter_face_inputs(face: &str) -> bool {
    face != "down"
}

// ---------------------------------------------------------------------------
// Slice 25 - the seat backs (`SeatBackBlock`, `SeatBackItem`, `SeatBackType`)
// ---------------------------------------------------------------------------

/// The seat back block (`BCBlocks.SEAT_BACK`), a `Nested` holder over the wood
/// types and the dye colours: `<colour>_<wood>_seat_back`. White oak is the
/// representative id (the holders' first wood and colour).
pub const SEAT_BACK: &str = "bibliocraft:white_oak_seat_back";

/// The states one seat back block declares: facing (4) x waterlogged (2) x
/// `type` (5). `SeatBackBlock` extends `BCFacingBlock` and adds `TYPE`.
pub const SEAT_BACK_STATES: usize = 40;

/// A seat back's `type` (`SeatBackType`), in upstream's declaration order: the
/// five items one seat back block can be placed as
/// (`<colour>_<wood>_<type>_seat_back`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeatBackType {
    /// The low rail.
    Small,
    /// The two posts and the bar between them.
    Raised,
    /// The plain board.
    Flat,
    /// The board with its two pegs and the cap.
    Tall,
    /// The board with the two carved arms.
    Fancy,
}

impl SeatBackType {
    /// Every type, in `SeatBackType.values()` order.
    pub const ALL: [Self; 5] = [
        Self::Small,
        Self::Raised,
        Self::Flat,
        Self::Tall,
        Self::Fancy,
    ];

    /// The `type` state property's value name (`getSerializedName`).
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Small => "small",
            Self::Raised => "raised",
            Self::Flat => "flat",
            Self::Tall => "tall",
            Self::Fancy => "fancy",
        }
    }

    /// The type a value name names, or `None` for another value.
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.id() == id)
    }
}

/// The seat back id for a colour and wood type
/// (`BCBlocks.SEAT_BACK` is a `Nested` holder over both).
#[must_use]
pub fn seat_back_id(colour: &str, wood: &str) -> String {
    format!("bibliocraft:{colour}_{wood}_seat_back")
}

/// Every seat back block id, wood-major as upstream's holders nest them.
pub fn seat_back_block_ids() -> impl Iterator<Item = String> {
    WOOD_TYPES.into_iter().flat_map(|wood| {
        SEAT_COLOURS
            .into_iter()
            .map(move |colour| seat_back_id(colour, wood))
    })
}

/// The type item id of one seat back: the type name before `_seat_back`
/// (`BCItems.SMALL_SEAT_BACK`, `RAISED_SEAT_BACK`, `FLAT_SEAT_BACK`,
/// `TALL_SEAT_BACK`, `FANCY_SEAT_BACK`).
#[must_use]
pub fn seat_back_item_id(colour: &str, wood: &str, kind: SeatBackType) -> String {
    format!("bibliocraft:{colour}_{wood}_{}_seat_back", kind.id())
}

/// Every seat back type item id: five per block.
pub fn seat_back_item_ids() -> impl Iterator<Item = String> {
    WOOD_TYPES.into_iter().flat_map(|wood| {
        SEAT_COLOURS.into_iter().flat_map(move |colour| {
            SeatBackType::ALL.map(move |kind| seat_back_item_id(colour, wood, kind))
        })
    })
}

/// The `SeatBackType` a type item names, or `None` when `item` is not one (the
/// block id itself names no type).
#[must_use]
pub fn seat_back_type_of_item(item: &str) -> Option<SeatBackType> {
    let name = item.strip_prefix("bibliocraft:")?;
    let prefix = name.strip_suffix("_seat_back")?;
    let (_, kind) = prefix.rsplit_once('_')?;
    SeatBackType::from_id(kind)
}

/// `SeatBackBlock.getCloneItemStack`: the type item of a block's `type`.
#[must_use]
pub fn seat_back_item_for(block: &str, kind: SeatBackType) -> Option<String> {
    let name = block.strip_prefix("bibliocraft:")?;
    let base = name.strip_suffix("_seat_back")?;
    Some(format!("bibliocraft:{base}_{}_seat_back", kind.id()))
}

/// `SeatBackBlock.canSurvive`: a seat below (`instanceof SeatBlock`), and
/// nothing else - not another seat back, not a solid block, not air.
#[must_use]
pub fn seat_back_can_survive(below: &str) -> bool {
    Family::of(below) == Some(Family::Seat)
}

/// The small back's north-facing box (`SHAPE_SMALL_NORTH`).
const SEAT_BACK_SMALL_NORTH: [[f64; 6]; 1] = [[0.125, 0.0, 0.8125, 0.875, 0.296875, 0.9375]];

/// The raised back's north-facing boxes (`SHAPE_RAISED_NORTH`): the two posts
/// and the bar.
const SEAT_BACK_RAISED_NORTH: [[f64; 6]; 3] = [
    [0.1875, 0.0, 0.75, 0.3125, 0.5, 0.96875],
    [0.6875, 0.0, 0.75, 0.8125, 0.5, 0.96875],
    [0.125, 0.25, 0.71875, 0.875, 0.625, 0.84375],
];

/// The flat back's north-facing box (`SHAPE_FLAT_NORTH`).
const SEAT_BACK_FLAT_NORTH: [[f64; 6]; 1] = [[0.125, 0.0, 0.8125, 0.875, 0.625, 0.9375]];

/// The tall back's north-facing boxes (`SHAPE_TALL_NORTH`): the board, the two
/// pegs and the cap.
const SEAT_BACK_TALL_NORTH: [[f64; 6]; 4] = [
    [0.125, 0.0, 0.8125, 0.875, 0.6875, 0.9375],
    [0.625, 0.6875, 0.8125, 0.6875, 0.8125, 0.9375],
    [0.3125, 0.6875, 0.8125, 0.375, 0.8125, 0.9375],
    [0.3125, 0.8125, 0.8125, 0.6875, 0.875, 0.9375],
];

/// The fancy back's north-facing boxes (`SHAPE_FANCY_NORTH`): the board, the
/// two cap steps and the two carved arms.
const SEAT_BACK_FANCY_NORTH: [[f64; 6]; 15] = [
    [0.125, 0.0, 0.8125, 0.875, 0.8125, 0.9375],
    [0.25, 0.8125, 0.8125, 0.75, 0.84375, 0.9375],
    [0.375, 0.84375, 0.8125, 0.625, 0.875, 0.9375],
    [0.875, 0.0, 0.0625, 1.0, 0.03125, 0.4375],
    [0.875, 0.03125, 0.1875, 1.0, 0.0625, 0.3125],
    [0.875, 0.0, 0.6875, 1.0, 0.0625, 0.75],
    [0.875, 0.0, 0.75, 1.0, 0.8125, 0.9375],
    [0.875, 0.375, 0.71875, 1.0, 0.75, 0.75],
    [0.875, 0.5, 0.6875, 1.0, 0.625, 0.71875],
    [0.0, 0.0, 0.0625, 0.125, 0.03125, 0.4375],
    [0.0, 0.03125, 0.1875, 0.125, 0.0625, 0.3125],
    [0.0, 0.0, 0.6875, 0.125, 0.0625, 0.75],
    [0.0, 0.0, 0.75, 0.125, 0.8125, 0.9375],
    [0.0, 0.375, 0.71875, 0.125, 0.75, 0.75],
    [0.0, 0.5, 0.6875, 0.125, 0.625, 0.71875],
];

/// `SeatBackBlock.getShape`: the type's north box set, rotated per facing.
#[must_use]
pub fn seat_back_shape(kind: SeatBackType, facing: model::Facing) -> Vec<[f64; 6]> {
    let north: &[[f64; 6]] = match kind {
        SeatBackType::Small => &SEAT_BACK_SMALL_NORTH,
        SeatBackType::Raised => &SEAT_BACK_RAISED_NORTH,
        SeatBackType::Flat => &SEAT_BACK_FLAT_NORTH,
        SeatBackType::Tall => &SEAT_BACK_TALL_NORTH,
        SeatBackType::Fancy => &SEAT_BACK_FANCY_NORTH,
    };
    rotated_boxes(north, facing_quarters(facing))
}

// ---------------------------------------------------------------------------
// Slice 26 - the clipboard (`ClipboardBlock`/`ClipboardBlockEntity`/`ClipboardItem`/`ClipboardContent`)
// ---------------------------------------------------------------------------

/// The clipboard block (`ClipboardBlock`).
/// The slotted book item (`BCItems.SLOTTED_BOOK`): a held one-slot container.
pub const SLOTTED_BOOK: &str = "bibliocraft:slotted_book";
/// `SlottedBookContainer`: one slot on the stack's `minecraft:container`.
pub const SLOTTED_BOOK_SLOTS: usize = 1;
/// `BCMenus.SLOTTED_BOOK`: the menu the item's use opens.
pub const SLOTTED_BOOK_MENU: &str = "bibliocraft:slotted_book";

/// `SlottedBookMenu.SlottedBookSlot.mayPlace`: another slotted book cannot go
/// into a slotted book's slot; every other stack may.
#[must_use]
pub fn slotted_book_slot_accepts(candidate: &str) -> bool {
    candidate != SLOTTED_BOOK
}

/// `SlottedBookMenu.ViewSlot`: a mirrored slotted book in the player's
/// inventory is view-only (neither a pickup nor a placement).
#[must_use]
pub fn slotted_book_view_slot(is_slotted_book: bool) -> bool {
    is_slotted_book
}

pub const CLIPBOARD: &str = "bibliocraft:clipboard";

/// Pages a clipboard keeps (`ClipboardContent.MAX_PAGES`).
pub const CLIPBOARD_MAX_PAGES: usize = 50;

/// Lines, and checkboxes, on one page (`ClipboardContent.MAX_LINES`).
pub const CLIPBOARD_MAX_LINES: usize = 9;

/// One page's checkbox state (`CheckboxState`), in declaration order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckboxState {
    /// No mark.
    Empty,
    /// A tick.
    Check,
    /// A cross.
    X,
}

impl CheckboxState {
    /// Every state, in `CheckboxState.values()` order.
    pub const ALL: [Self; 3] = [Self::Empty, Self::Check, Self::X];

    /// The state's saved and readout name.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Empty => "empty",
            Self::Check => "check",
            Self::X => "x",
        }
    }

    /// The state a name selects, or `None` for another name.
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|state| state.id() == id)
    }

    /// `CheckboxButton`'s click cycle: empty -> check -> x -> empty.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Empty => Self::Check,
            Self::Check => Self::X,
            Self::X => Self::Empty,
        }
    }
}

/// One clipboard page (`ClipboardContent.Page`): nine checkbox states and nine
/// text lines, padded to [`CLIPBOARD_MAX_LINES`] as upstream's constructor does
/// (`BCUtil.extend`, which pads and never truncates).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClipboardPage {
    /// One state per line, at least nine.
    pub checkboxes: Vec<CheckboxState>,
    /// One text per line, at least nine.
    pub lines: Vec<String>,
}

impl ClipboardPage {
    /// A page from its saved lists, padded to nine lines.
    #[must_use]
    pub fn new(mut checkboxes: Vec<CheckboxState>, mut lines: Vec<String>) -> Self {
        while checkboxes.len() < CLIPBOARD_MAX_LINES {
            checkboxes.push(CheckboxState::Empty);
        }
        while lines.len() < CLIPBOARD_MAX_LINES {
            lines.push(String::new());
        }
        Self { checkboxes, lines }
    }

    /// The empty page (`Page.DEFAULT`): nine empty checkboxes, nine blank lines.
    #[must_use]
    pub fn default_page() -> Self {
        Self::new(Vec::new(), Vec::new())
    }

    /// One line, or `None` outside the nine.
    #[must_use]
    pub fn line(&self, index: usize) -> Option<&str> {
        if index >= CLIPBOARD_MAX_LINES {
            return None;
        }
        self.lines.get(index).map(String::as_str)
    }

    /// One checkbox state, or `None` outside the nine.
    #[must_use]
    pub fn checkbox(&self, index: usize) -> Option<CheckboxState> {
        if index >= CLIPBOARD_MAX_LINES {
            return None;
        }
        self.checkboxes.get(index).copied()
    }

    /// A copy with one line written; `None` outside the nine (the screen's
    /// EditBoxes exist only for the nine).
    #[must_use]
    pub fn with_line(&self, index: usize, text: &str) -> Option<Self> {
        if index >= CLIPBOARD_MAX_LINES {
            return None;
        }
        let mut page = self.clone();
        if let Some(slot) = page.lines.get_mut(index) {
            *slot = text.to_owned();
        }
        Some(page)
    }

    /// A copy with one checkbox cycled; `None` outside the nine.
    #[must_use]
    pub fn with_checkbox_cycled(&self, index: usize) -> Option<Self> {
        if index >= CLIPBOARD_MAX_LINES {
            return None;
        }
        let mut page = self.clone();
        if let Some(slot) = page.checkboxes.get_mut(index) {
            *slot = slot.next();
        }
        Some(page)
    }
}

/// A clipboard's saved content (`ClipboardContent`): the title, the active
/// page index and the pages. Always at least one page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClipboardContent {
    /// The title line.
    pub title: String,
    /// The page the readout and the edits act on.
    pub active: usize,
    /// The pages, at least one and at most [`CLIPBOARD_MAX_PAGES`].
    pub pages: Vec<ClipboardPage>,
}

impl ClipboardContent {
    /// Content from its saved fields, made whole: an empty page list becomes
    /// one empty page and an out-of-range active page is clamped.
    #[must_use]
    pub fn new(title: String, active: usize, pages: Vec<ClipboardPage>) -> Self {
        let mut pages = pages;
        if pages.is_empty() {
            pages.push(ClipboardPage::default_page());
        }
        let active = active.min(pages.len() - 1);
        Self {
            title,
            active,
            pages,
        }
    }

    /// `ClipboardContent.DEFAULT`: an empty title, page 0 and one empty page.
    #[must_use]
    pub fn default_content() -> Self {
        Self::new(String::new(), 0, vec![ClipboardPage::default_page()])
    }

    /// The page `active` names.
    #[must_use]
    pub fn page(&self) -> &ClipboardPage {
        &self.pages[self.active]
    }

    /// `canHaveNewPage`: the last page may make another while under the cap.
    ///
    /// Upstream's `pages.size() - 1 < MAX_PAGES` is true at exactly
    /// [`CLIPBOARD_MAX_PAGES`] pages, so its screen could make a 51st; the port
    /// caps at the documented maximum (recorded under upstream defects fixed).
    #[must_use]
    pub fn can_have_new_page(&self) -> bool {
        self.active < self.pages.len() - 1 || self.pages.len() < CLIPBOARD_MAX_PAGES
    }

    /// `nextPage`: the next page, making one at the end while under the cap.
    #[must_use]
    pub fn next_page(&self) -> Self {
        let mut next = self.clone();
        if next.active >= next.pages.len() - 1 && next.can_have_new_page() {
            next.pages.push(ClipboardPage::default_page());
            next.active = next.pages.len() - 1;
        } else if next.active < next.pages.len() - 1 {
            next.active += 1;
        }
        next
    }

    /// `prevPage`: the previous page, or the same content on the first.
    #[must_use]
    pub fn prev_page(&self) -> Self {
        let mut previous = self.clone();
        if previous.active > 0 {
            previous.active -= 1;
        }
        previous
    }

    /// `setTitle`.
    #[must_use]
    pub fn set_title(&self, title: &str) -> Self {
        Self::new(title.to_owned(), self.active, self.pages.clone())
    }

    /// A copy with one line of the active page written; `None` outside the nine.
    #[must_use]
    pub fn set_line(&self, line: usize, text: &str) -> Option<Self> {
        let page = self.page().with_line(line, text)?;
        Some(self.with_page(page))
    }

    /// A copy with one checkbox of the active page cycled; `None` outside the nine.
    #[must_use]
    pub fn cycle_checkbox(&self, line: usize) -> Option<Self> {
        let page = self.page().with_checkbox_cycled(line)?;
        Some(self.with_page(page))
    }

    /// The same content with the active page replaced.
    fn with_page(&self, page: ClipboardPage) -> Self {
        let mut next = self.clone();
        next.pages[next.active] = page;
        next
    }

    /// The command readout: `title=… active=… pages=… line0=… box0=…` with the
    /// active page's first line and checkbox, and the non-empty line count.
    #[must_use]
    pub fn summary(&self) -> String {
        let page = self.page();
        let filled = page.lines.iter().filter(|line| !line.is_empty()).count();
        format!(
            "title={} active={} pages={} filled={} line0={} box0={}",
            if self.title.is_empty() {
                "-".to_owned()
            } else {
                self.title.clone()
            },
            self.active,
            self.pages.len(),
            filled,
            page.line(0).unwrap_or_default(),
            page.checkbox(0).map_or("empty", CheckboxState::id)
        )
    }
}

/// The clipboard's north-facing boxes (`ClipboardBlock.NORTH_SHAPE`): the board
/// and the clip at its top.
const CLIPBOARD_NORTH: [[f64; 6]; 2] = [
    [0.1875, 0.125, 0.9375, 0.8125, 0.8125, 1.0],
    [0.4375, 0.8125, 0.9375, 0.5625, 0.875, 1.0],
];

/// `ClipboardBlock.getShape`: the board and clip, rotated per facing
/// (`EAST_SHAPE = rotate(NORTH_SHAPE, CLOCKWISE_90)` and so on).
#[must_use]
pub fn clipboard_shape(facing: model::Facing) -> Vec<[f64; 6]> {
    rotated_boxes(&CLIPBOARD_NORTH, facing_quarters(facing))
}

#[cfg(test)]
mod tests {
    use super::model::*;
    use super::{
        BOOKCASE, BOOKCASE_MENU, BOOKCASE_SLOTS, COOKIE_JAR, COOKIE_JAR_COOKIES, COOKIE_JAR_MENU,
        COOKIE_JAR_SLOTS, DESK_BELL, DESK_BELL_SOUND, DINNER_PLATE, DINNER_PLATE_SLOTS, DISC_RACK,
        DISC_RACK_DISCS, DISC_RACK_MENU, DISC_RACK_SLOTS, DISC_RACK_STATES, DISPLAY_CASE,
        DISPLAY_CASE_COLOURS, DISPLAY_CASE_SLOTS, DISPLAY_CASE_STATES, DinnerPlateUse, Family,
        LAMP_COLOURS, LAMP_METALS, LANTERN_COLOURS, LANTERN_METALS, LampType, POTION_SHELF,
        POTION_SHELF_MENU, POTION_SHELF_SLOTS, SEAT_COLOURS, SHELF, SHELF_MENU, SHELF_SLOTS, TABLE,
        TOOL_RACK, TOOL_RACK_MENU, TOOL_RACK_SLOTS, TableType, WALL_DISC_RACK, WOOD_TYPES,
        bell_rings_on_neighbor, bell_rings_on_use, capacity_one_swap, cookie_jar_menu,
        cookie_jar_shape, cookie_jar_signal, dinner_plate_bite, dinner_plate_shape,
        dinner_plate_use, disc_rack_access, disc_rack_placement_facing, disc_rack_shape,
        disc_rack_slot, display_case_access, display_case_id, display_case_ids, display_case_shape,
        display_case_use, enchant_power, lamp_id, lamp_ids, lamp_next_lit, lamp_shape,
        lamp_tick_delay, lantern_id, lantern_ids, lantern_relit, lantern_shape, lantern_use, menu,
        potion_shelf_access, potion_shelf_ids, potion_shelf_shape, potion_shelf_slot, signal,
        slots, table_shape, table_state, tool_rack_access, tool_rack_ids, tool_rack_shape,
        tool_rack_slot, wall_disc_rack_shape, wall_disc_rack_slot, wall_display_case_id,
        wall_display_case_ids, wall_display_case_shape,
    };
    use super::{
        ClockHalf, ClockKind, ClockSound, FANCY_CLOCK, GRANDFATHER_CLOCK, WALL_FANCY_CLOCK,
        clock_block_ids, clock_hands_rotation, clock_hour_of_day, clock_minute_of_hour,
        clock_minute_rotation, clock_pendulum_rotation, clock_placement_kind, clock_powered_signal,
        clock_redstone_pulse, clock_shape, clock_tick_sound, clock_trigger_effects,
        clock_trigger_fires, clock_trigger_time, grandfather_can_place,
    };
    use super::{
        FANCY_CRAFTER, FANCY_CRAFTER_CRAFT_TICKS, FANCY_CRAFTER_GRID, FANCY_CRAFTER_MENU,
        FANCY_CRAFTER_RESULT, FANCY_CRAFTER_SIZE, FANCY_CRAFTER_SLOTS, FANCY_CRAFTER_STORAGE,
        fancy_crafter_consumption, fancy_crafter_crafts, fancy_crafter_face_inputs,
        fancy_crafter_ids, fancy_crafter_shape, fancy_crafter_signal,
    };
    use super::{
        FANCY_SIGN, FANCY_SIGN_LINES, FANCY_SIGN_WAX, FancySignSide, WALL_FANCY_SIGN,
        fancy_sign_flips, fancy_sign_hanging, fancy_sign_id, fancy_sign_ids, fancy_sign_line,
        fancy_sign_lines, fancy_sign_shape, fancy_sign_side, fancy_sign_wall,
        fancy_sign_wall_facing, fancy_sign_wax, fancy_sign_write, wall_fancy_sign_id,
        wall_fancy_sign_ids, wall_fancy_sign_shape,
    };
    use super::{SEAT_BACK, SEAT_BACK_STATES, SeatBackType, seat_back_block_ids};
    use super::{SWORD_PEDESTAL, SWORD_PEDESTAL_SLOTS};
    use super::{seat_back_can_survive, seat_back_item_for, seat_back_item_id, seat_back_item_ids};
    use super::{seat_back_shape, seat_back_type_of_item};
    use super::{sword_pedestal_access, sword_pedestal_shape, sword_pedestal_signal};

    fn boxes(shape: &[Box3]) -> Vec<[f64; 6]> {
        shape.iter().map(|box3| box3.to_array()).collect()
    }

    #[test]
    fn bookcase_north_has_the_six_upstream_boxes() {
        assert_eq!(
            boxes(&bookcase_shape(Facing::North)),
            vec![
                [0.0625, 0.0, 0.5, 0.9375, 0.0625, 0.9375],
                [0.0, 0.0, 0.9375, 1.0, 1.0, 1.0],
                [0.0625, 0.9375, 0.5, 0.9375, 1.0, 0.9375],
                [0.0625, 0.4375, 0.5, 0.9375, 0.5625, 0.9375],
                [0.9375, 0.0, 0.5, 1.0, 1.0, 0.9375],
                [0.0, 0.0, 0.5, 0.0625, 1.0, 0.9375],
            ]
        );
    }

    #[test]
    fn bookcase_east_is_the_north_shape_rotated_clockwise() {
        let north = bookcase_shape(Facing::North);
        let east = bookcase_shape(Facing::East);
        let rotated: Vec<Box3> = north.iter().map(|box3| rotate_y(*box3, 1)).collect();
        assert_eq!(east, rotated);
        assert_eq!(east[5].to_array(), [0.0625, 0.0, 0.0, 0.5, 1.0, 0.0625]);
    }

    #[test]
    fn shelf_is_one_wall_box_and_rotates() {
        assert_eq!(
            boxes(&shelf_shape(Facing::North)),
            vec![[0.0, 0.0, 0.5, 1.0, 1.0, 1.0]]
        );
        assert_eq!(
            boxes(&shelf_shape(Facing::East)),
            vec![[0.0, 0.0, 0.0, 0.5, 1.0, 1.0]]
        );
        assert_eq!(
            boxes(&shelf_shape(Facing::South)),
            vec![[0.0, 0.0, 0.0, 1.0, 1.0, 0.5]]
        );
        assert_eq!(
            boxes(&shelf_shape(Facing::West)),
            vec![[0.5, 0.0, 0.0, 1.0, 1.0, 1.0]]
        );
    }

    #[test]
    fn seat_has_the_ten_upstream_boxes() {
        let seat = boxes(&seat_shape());
        assert_eq!(seat.len(), 10);
        assert_eq!(seat[0], [0.0625, 0.625, 0.0625, 0.9375, 0.8125, 0.9375]);
        assert_eq!(seat[1], [0.125, 0.8125, 0.125, 0.875, 0.875, 0.875]);
        assert_eq!(
            seat[9],
            [0.3125, 0.28125, 0.71875, 0.6875, 0.34375, 0.78125]
        );
    }

    #[test]
    fn desk_bell_has_the_eight_upstream_boxes() {
        let bell = boxes(&desk_bell_shape());
        assert_eq!(bell.len(), 8);
        assert_eq!(bell[0], [0.375, 0.0, 0.375, 0.625, 0.125, 0.625]);
        assert_eq!(
            bell[7],
            [0.46875, 0.171875, 0.46875, 0.53125, 0.203125, 0.53125]
        );
    }

    #[test]
    fn state_counts_are_the_declared_spaces() {
        // The seat's 12 includes the oak_log template's three axis values;
        // the upstream seat has 4 (occupied x waterlogged).
        assert_eq!(Piece::Bookcase.state_count(), 8);
        assert_eq!(Piece::Shelf.state_count(), 8);
        assert_eq!(Piece::Seat.state_count(), 12);
        assert_eq!(Piece::DeskBell.state_count(), 2);
    }

    #[test]
    fn all_four_ids_are_namespaced() {
        assert_eq!(Piece::ALL.len(), 4);
        for block in Piece::ALL {
            assert!(block.id().starts_with("bibliocraft:"), "{}", block.id());
        }
        assert_eq!(Piece::Bookcase.id(), "bibliocraft:oak_bookcase");
        assert_eq!(Piece::Shelf.id(), "bibliocraft:oak_shelf");
        assert_eq!(Piece::Seat.id(), "bibliocraft:black_oak_seat");
        assert_eq!(Piece::DeskBell.id(), "bibliocraft:desk_bell");
    }

    #[test]
    fn templates_are_vanilla_and_match_the_placement_model() {
        assert_eq!(
            Piece::Bookcase.template(),
            "minecraft:white_glazed_terracotta"
        );
        assert_eq!(Piece::Shelf.template(), "minecraft:white_glazed_terracotta");
        assert_eq!(Piece::Seat.template(), "minecraft:oak_log");
        assert_eq!(Piece::DeskBell.template(), "minecraft:mangrove_roots");
    }

    #[test]
    fn waterlogged_does_not_change_a_shape() {
        for block in [Piece::Bookcase, Piece::Shelf] {
            for facing in Facing::ALL {
                assert_eq!(
                    block.shape(facing, false),
                    block.shape(facing, true),
                    "{} {facing:?}",
                    block.id()
                );
            }
        }
        assert_eq!(Piece::Seat.shape(Facing::North, false), seat_shape());
        assert_eq!(Piece::Seat.shape(Facing::North, true), seat_shape());
        assert_eq!(
            Piece::DeskBell.shape(Facing::North, false),
            desk_bell_shape()
        );
        assert_eq!(
            Piece::DeskBell.shape(Facing::North, true),
            desk_bell_shape()
        );
    }

    #[test]
    fn facing_rotation_is_a_four_cycle() {
        // Exact binary fractions keep the four-turn comparison exact.
        let sample = Box3::new([0.125, 0.25, 0.375], [0.5, 0.625, 0.75]);
        let mut box3 = sample;
        for _ in 0..4 {
            box3 = rotate_y(box3, 1);
        }
        assert_eq!(box3, sample);
        assert_eq!(Facing::North.clockwise(), Facing::East);
        assert_eq!(Facing::East.clockwise(), Facing::South);
        assert_eq!(Facing::South.clockwise(), Facing::West);
        assert_eq!(Facing::West.clockwise(), Facing::North);
    }

    #[test]
    fn shape_property_is_the_template_property_used_by_the_content() {
        assert_eq!(Piece::Bookcase.shape_property(), "facing");
        assert_eq!(Piece::Shelf.shape_property(), "facing");
        assert_eq!(Piece::Seat.shape_property(), "axis");
        assert_eq!(Piece::DeskBell.shape_property(), "waterlogged");
    }

    // ------------------------------------------------------------------
    // Slice 2: the bookcase and shelf are storage (upstream's BEMenu blocks)
    // ------------------------------------------------------------------

    /// Upstream registers every wooden family in each of the twelve wood types
    /// (`BCEventHandler.registerBibliocraftWoodTypes`): a furniture block of any
    /// wood belongs to the same family and carries the same slots and menu as the
    /// oak one, and a table of one wood connects to a table of another.
    #[test]
    fn every_wood_type_carries_the_same_family_rules() {
        assert_eq!(WOOD_TYPES.len(), 12);
        for wood in WOOD_TYPES {
            let bookcase = format!("bibliocraft:{wood}_bookcase");
            let shelf = format!("bibliocraft:{wood}_shelf");
            let table = format!("bibliocraft:{wood}_table");
            assert_eq!(Family::of(&bookcase), Some(Family::Bookcase), "{bookcase}");
            assert_eq!(Family::of(&shelf), Some(Family::Shelf), "{shelf}");
            assert_eq!(Family::of(&table), Some(Family::Table), "{table}");
            assert_eq!(slots(&bookcase), Some(BOOKCASE_SLOTS), "{bookcase}");
            assert_eq!(slots(&shelf), Some(SHELF_SLOTS), "{shelf}");
            assert_eq!(slots(&table), None, "{table}");
            assert_eq!(menu(&bookcase), Some(BOOKCASE_MENU), "{bookcase}");
            assert_eq!(menu(&shelf), Some(SHELF_MENU), "{shelf}");
            assert_eq!(menu(&table), None, "{table}");
        }
        // The seat is a wooden family too, but never storage: `<colour>_<wood>_seat`.
        assert_eq!(
            Family::of("bibliocraft:black_spruce_seat"),
            Some(Family::Seat)
        );
        assert_eq!(slots("bibliocraft:black_spruce_seat"), None);
        // Not this mod's furniture (and no suffix alone matches).
        assert_eq!(Family::of("minecraft:oak_table"), None);
        assert_eq!(Family::of("bibliocraft:desk_bell"), None);
        assert_eq!(Family::of("bibliocraft:redstone_book"), None);
    }

    /// The seat matrix: `<colour>_<wood>_seat` for every `DyeColor` value and every
    /// wood type is the seat family and never a storage block (`BCBlocks.SEAT` is a
    /// `Nested` holder over wood x colour).
    #[test]
    fn every_seat_colour_and_wood_is_the_seat_family() {
        assert_eq!(SEAT_COLOURS.len(), 16, "every DyeColor value");
        for colour in SEAT_COLOURS {
            for wood in WOOD_TYPES {
                let seat = format!("bibliocraft:{colour}_{wood}_seat");
                assert_eq!(Family::of(&seat), Some(Family::Seat), "{seat}");
                assert_eq!(slots(&seat), None, "{seat}");
                assert_eq!(menu(&seat), None, "{seat}");
            }
        }
    }

    #[test]
    fn the_bookcase_holds_sixteen_slots_and_the_shelf_four() {
        assert_eq!(slots(BOOKCASE), Some(16));
        assert_eq!(slots(SHELF), Some(4));
        // Decorative blocks do not become containers because they share the file.
        assert_eq!(slots("bibliocraft:black_oak_seat"), None);
        assert_eq!(slots("bibliocraft:desk_bell"), None);
        assert_eq!(slots("minecraft:barrel"), None);
    }

    #[test]
    fn the_menu_is_the_blocks_own_and_only_a_storage_block_has_one() {
        assert_eq!(menu(BOOKCASE), Some("bibliocraft:bookcase"));
        assert_eq!(menu(SHELF), Some("bibliocraft:shelf"));
        assert_eq!(menu("bibliocraft:desk_bell"), None);
    }

    /// Upstream's `BookcaseBlock.getAnalogOutputSignal` scans 15 down to 0 for a
    /// `RedstoneBookItem` and answers that slot index. The item's own text says slot 1
    /// (top left) yields no signal and slot 16 (bottom right) yields 15.
    #[test]
    fn a_redstone_book_answers_the_index_of_the_highest_slot_it_sits_in() {
        let mut slots = [false; BOOKCASE_SLOTS];
        assert_eq!(signal(&slots), 0, "an empty bookcase is silent");
        slots[0] = true;
        assert_eq!(signal(&slots), 0, "slot 1 (index 0) is signal strength 0");
        slots[3] = true;
        assert_eq!(signal(&slots), 3, "slot 4 answers 3");
        slots[BOOKCASE_SLOTS - 1] = true;
        assert_eq!(signal(&slots), 15, "slot 16 answers 15");
    }

    #[test]
    fn only_a_redstone_book_powers_the_comparator() {
        // A plain book in every slot is still no signal: upstream tests the item type.
        assert_eq!(signal(&[false; BOOKCASE_SLOTS]), 0);
    }

    /// Upstream's `BookcaseBlock.getEnchantPowerBonus` adds 0.125 per non-empty slot:
    /// an empty bookcase gives nothing (never a whole vanilla bookshelf), eight books
    /// give one bookshelf's worth, and a full one gives two.
    /// Upstream's `DeskBellBlock`: `useWithoutItem` rings the bell (an empty hand
    /// only — with an item the item's own use runs first), and `neighborChanged`
    /// rings it while the block below carries a redstone signal.
    #[test]
    fn the_desk_bell_rings_on_empty_hand_use_and_on_signal_below() {
        assert!(bell_rings_on_use(true), "an empty hand rings the bell");
        assert!(
            !bell_rings_on_use(false),
            "a held item is used, not the bell"
        );
        assert!(!bell_rings_on_neighbor(0), "no signal below, no ring");
        assert!(bell_rings_on_neighbor(1));
        assert!(bell_rings_on_neighbor(15));
        assert_eq!(DESK_BELL, "bibliocraft:desk_bell");
        assert_eq!(DESK_BELL_SOUND, "bibliocraft:desk_bell");
    }

    /// Upstream's `TableBlock.getNewState`: the type (and facing) a table takes
    /// from which of its four neighbours are tables. Neighbours are
    /// `[north, east, south, west]`; the placed facing survives only for NONE
    /// and ALL, every other type derives its facing from the connections.
    #[test]
    fn a_tables_type_and_facing_follow_its_table_neighbours() {
        use super::model::Facing::{East, North, South, West};
        assert_eq!(TABLE, "bibliocraft:oak_table");
        let none = table_state([false; 4], South);
        assert_eq!(none, (TableType::None, South));
        assert_eq!(
            table_state([true, false, false, false], South),
            (TableType::One, North)
        );
        assert_eq!(
            table_state([false, true, false, false], North),
            (TableType::One, East)
        );
        assert_eq!(
            table_state([false, false, true, false], North),
            (TableType::One, South)
        );
        assert_eq!(
            table_state([false, false, false, true], North),
            (TableType::One, West)
        );
        assert_eq!(
            table_state([true, false, true, false], East),
            (TableType::Straight, North)
        );
        assert_eq!(
            table_state([false, true, false, true], North),
            (TableType::Straight, East)
        );
        assert_eq!(
            table_state([true, true, false, false], South),
            (TableType::Curve, East)
        );
        assert_eq!(
            table_state([false, true, true, false], North),
            (TableType::Curve, South)
        );
        assert_eq!(
            table_state([false, false, true, true], North),
            (TableType::Curve, West)
        );
        assert_eq!(
            table_state([true, false, false, true], South),
            (TableType::Curve, North)
        );
        assert_eq!(
            table_state([true, false, true, true], North),
            (TableType::Three, West)
        );
        assert_eq!(
            table_state([true, true, false, true], South),
            (TableType::Three, North)
        );
        assert_eq!(
            table_state([true, true, true, false], North),
            (TableType::Three, East)
        );
        assert_eq!(
            table_state([false, true, true, true], North),
            (TableType::Three, South)
        );
        assert_eq!(table_state([true; 4], East), (TableType::All, East));
    }

    /// Upstream's table shapes: a lone table stands on a centre post with
    /// splayed feet, one/curve tables carry legs only toward their
    /// connections, and straight/three/all are the bare top slab.
    #[test]
    fn the_table_shapes_match_upstreams_boxes() {
        use super::model::Facing::{East, North};
        assert_eq!(table_shape(TableType::None, North).len(), 12);
        assert_eq!(table_shape(TableType::One, North).len(), 8);
        assert_eq!(
            table_shape(TableType::Straight, North),
            vec![[0.0, 0.875, 0.0, 1.0, 1.0, 1.0]]
        );
        assert_eq!(
            table_shape(TableType::Three, North),
            table_shape(TableType::Straight, East)
        );
        assert_eq!(
            table_shape(TableType::All, North),
            table_shape(TableType::Straight, North)
        );
        assert_eq!(table_shape(TableType::Curve, North).len(), 5);
        // ONE facing east is the north shape turned one clockwise quarter.
        let north = table_shape(TableType::One, North);
        let east: Vec<[f64; 6]> = north
            .iter()
            .map(|b| {
                rotate_y(
                    Box3::new(b[0..3].try_into().unwrap(), b[3..6].try_into().unwrap()),
                    1,
                )
                .to_array()
            })
            .collect();
        assert_eq!(table_shape(TableType::One, East), east);
    }

    #[test]
    fn the_enchanting_bonus_is_an_eighth_per_filled_slot() {
        assert_eq!(enchant_power(0), 0.0, "an empty bookcase gives no power");
        assert_eq!(enchant_power(1), 0.125);
        assert_eq!(enchant_power(8), 1.0, "eight books count as one bookshelf");
        assert_eq!(
            enchant_power(BOOKCASE_SLOTS),
            2.0,
            "a full bookcase counts as two"
        );
    }

    // ------------------------------------------------------------------
    // Slice 9: the fancy lamps (`FancyLampBlock`, a `GroupedHolder` over colours)
    // ------------------------------------------------------------------

    /// `BCBlocks.FANCY_GOLD_LAMP`/`FANCY_IRON_LAMP` are `GroupedHolder<DyeColor, …>`:
    /// the clear lamp plus one per colour, per metal, and each is the lamp family
    /// (never a storage block).
    #[test]
    fn every_fancy_lamp_is_the_lamp_family() {
        assert_eq!(LAMP_METALS.len(), 2);
        assert_eq!(LAMP_COLOURS.len(), 16, "every DyeColor value");
        let ids: Vec<String> = lamp_ids().collect();
        assert_eq!(ids.len(), 34, "2 metals x (1 clear + 16 colours)");
        for id in &ids {
            assert_eq!(Family::of(id), Some(Family::Lamp), "{id}");
            assert_eq!(slots(id), None, "{id}");
            assert_eq!(menu(id), None, "{id}");
        }
        assert_eq!(lamp_id(None, "gold"), "bibliocraft:fancy_gold_lamp");
        assert_eq!(
            lamp_id(Some("red"), "iron"),
            "bibliocraft:red_fancy_iron_lamp"
        );
    }

    /// `AbstractFancyLightBlock.getStateForPlacement`: the mounting type is the
    /// clicked face's - standing on top, hanging under a ceiling, wall on a side.
    #[test]
    fn a_lamps_type_follows_the_clicked_face() {
        assert_eq!(LampType::ALL.len(), 3);
        assert_eq!(LampType::from_face("up"), LampType::Standing);
        assert_eq!(LampType::from_face("down"), LampType::Hanging);
        for face in ["north", "east", "south", "west"] {
            assert_eq!(LampType::from_face(face), LampType::Wall, "{face}");
        }
        assert_eq!(LampType::Standing.id(), "standing");
        assert_eq!(LampType::Hanging.id(), "hanging");
        assert_eq!(LampType::Wall.id(), "wall");
    }

    /// `FancyLampBlock.neighborChanged`/`tick`: a lamp is lit while unpowered;
    /// when the signal and the lit state disagree the state flips - darkening at
    /// once (deferred one tick by the port, the neighbour host cannot write),
    /// relighting after upstream's four.
    #[test]
    fn a_lamp_lights_while_unpowered_and_flips_when_they_disagree() {
        assert_eq!(
            lamp_next_lit(true, false),
            None,
            "lit and unpowered: stays lit"
        );
        assert_eq!(
            lamp_next_lit(false, true),
            None,
            "dark and powered: stays dark"
        );
        assert_eq!(
            lamp_next_lit(true, true),
            Some(false),
            "lit and powered: darken"
        );
        assert_eq!(
            lamp_next_lit(false, false),
            Some(true),
            "dark and unpowered: relight"
        );
        assert_eq!(
            lamp_tick_delay(true),
            1,
            "the darkening is deferred one tick"
        );
        assert_eq!(
            lamp_tick_delay(false),
            4,
            "the relight is upstream's 4-tick delay"
        );
    }

    /// `FancyLampBlock.getShape`: one box set per type (standing 8, hanging 12,
    /// wall 7), rotated by facing like every other directional shape.
    #[test]
    fn the_lamp_shapes_match_upstreams_boxes() {
        assert_eq!(lamp_shape(LampType::Standing, Facing::North).len(), 8);
        assert_eq!(lamp_shape(LampType::Hanging, Facing::North).len(), 12);
        assert_eq!(lamp_shape(LampType::Wall, Facing::North).len(), 7);
        assert_eq!(
            lamp_shape(LampType::Standing, Facing::North)[0],
            [0.3125, 0.0, 0.34375, 0.6875, 0.0625, 0.71875]
        );
        assert_eq!(
            lamp_shape(LampType::Wall, Facing::North)[6],
            [0.125, 0.0625, 0.0, 0.875, 0.125, 0.21875]
        );
        let north = lamp_shape(LampType::Hanging, Facing::North);
        let east: Vec<[f64; 6]> = north
            .iter()
            .map(|b| {
                rotate_y(
                    Box3::new(b[0..3].try_into().unwrap(), b[3..6].try_into().unwrap()),
                    1,
                )
                .to_array()
            })
            .collect();
        assert_eq!(lamp_shape(LampType::Hanging, Facing::East), east);
    }

    // ------------------------------------------------------------------
    // Slice 10: the fancy lanterns (`FancyLanternBlock`, a `GroupedHolder` over colours)
    // ------------------------------------------------------------------

    /// `BCBlocks.FANCY_GOLD_LANTERN`/`FANCY_IRON_LANTERN` are `GroupedHolder<DyeColor, …>`:
    /// the clear lantern plus one per colour, per metal, and each is the lantern family
    /// (never a storage block, never a lamp).
    #[test]
    fn every_fancy_lantern_is_the_lantern_family() {
        assert_eq!(LANTERN_METALS.len(), 2);
        assert_eq!(LANTERN_COLOURS.len(), 16, "every DyeColor value");
        let ids: Vec<String> = lantern_ids().collect();
        assert_eq!(ids.len(), 34, "2 metals x (1 clear + 16 colours)");
        for id in &ids {
            assert_eq!(Family::of(id), Some(Family::Lantern), "{id}");
            assert_eq!(slots(id), None, "{id}");
            assert_eq!(menu(id), None, "{id}");
        }
        assert_eq!(lantern_id(None, "gold"), "bibliocraft:fancy_gold_lantern");
        assert_eq!(
            lantern_id(Some("red"), "iron"),
            "bibliocraft:red_fancy_iron_lantern"
        );
        assert_eq!(
            Family::of("bibliocraft:red_fancy_gold_lamp"),
            Some(Family::Lamp),
            "a lamp is not a lantern"
        );
    }

    /// `FancyLanternBlock.getShape`: its own box sets (standing 9, hanging 10,
    /// wall 12). Unlike the lamp, only the wall form is rotated by facing.
    #[test]
    fn the_lantern_shapes_rotate_only_the_wall_form() {
        assert_eq!(lantern_shape(LampType::Standing, Facing::North).len(), 9);
        assert_eq!(lantern_shape(LampType::Hanging, Facing::North).len(), 10);
        assert_eq!(lantern_shape(LampType::Wall, Facing::North).len(), 12);
        assert_eq!(
            lantern_shape(LampType::Standing, Facing::North)[0],
            [0.25, 0.0, 0.25, 0.75, 0.0625, 0.75]
        );
        assert_eq!(
            lantern_shape(LampType::Hanging, Facing::North)[9],
            [0.40625, 0.8125, 0.40625, 0.59375, 1.0, 0.59375]
        );
        assert_eq!(
            lantern_shape(LampType::Wall, Facing::North)[11],
            [0.46875, 0.8125, 0.46875, 0.53125, 0.925, 0.9375]
        );
        for facing in [Facing::East, Facing::South, Facing::West] {
            assert_eq!(
                lantern_shape(LampType::Standing, facing),
                lantern_shape(LampType::Standing, Facing::North),
                "standing at {facing:?}"
            );
            assert_eq!(
                lantern_shape(LampType::Hanging, facing),
                lantern_shape(LampType::Hanging, Facing::North),
                "hanging at {facing:?}"
            );
        }
        let north = lantern_shape(LampType::Wall, Facing::North);
        let east: Vec<[f64; 6]> = north
            .iter()
            .map(|b| {
                rotate_y(
                    Box3::new(b[0..3].try_into().unwrap(), b[3..6].try_into().unwrap()),
                    1,
                )
                .to_array()
            })
            .collect();
        assert_eq!(lantern_shape(LampType::Wall, Facing::East), east);
        assert_ne!(east, north, "the wall form is directional");
    }

    /// `FancyLanternBlock.useItemOn`: an empty-hand click extinguishes a lit
    /// lantern (it has no redstone rule of its own). A firestarter relights it.
    #[test]
    fn a_lantern_extinguishes_on_an_empty_click_and_relights_from_fire() {
        assert_eq!(
            lantern_use(true, true),
            Some(false),
            "an empty hand on a lit lantern extinguishes it"
        );
        assert_eq!(
            lantern_use(true, false),
            None,
            "an unlit lantern stays dark"
        );
        assert_eq!(
            lantern_use(false, true),
            None,
            "an item in hand: the item's own use runs"
        );
        assert_eq!(
            lantern_relit(false),
            Some(true),
            "a firestarter relights an unlit lantern"
        );
        assert_eq!(lantern_relit(true), None, "a lit lantern is left alone");
    }

    /// `BCFacingBlock.getStateForPlacement`: the placed facing is the direction
    /// opposite the player's look, and yaw 0 looks south (vanilla's convention).
    #[test]
    fn the_placed_facing_is_opposite_the_look() {
        assert_eq!(Facing::from_yaw(0.0), Facing::North);
        assert_eq!(Facing::from_yaw(90.0), Facing::East);
        assert_eq!(Facing::from_yaw(180.0), Facing::South);
        assert_eq!(Facing::from_yaw(270.0), Facing::West);
        // Wrapped and rounded to the nearest quadrant.
        assert_eq!(Facing::from_yaw(-90.0), Facing::West);
        assert_eq!(Facing::from_yaw(400.0), Facing::North);
    }

    // ------------------------------------------------------------------
    // Slice 11: the display cases (`DisplayCaseBlock`/`WallDisplayCaseBlock`)
    // ------------------------------------------------------------------

    /// `BCBlocks.DISPLAY_CASE`/`WALL_DISPLAY_CASE` are `GroupedHolder.Nested` over the
    /// wood types and `DyeColor.values()`: every colour in every wood, one block each
    /// for the floor and the wall form, both the display-case family, both holding one
    /// item, neither opening a menu.
    #[test]
    fn every_display_case_is_the_display_case_family() {
        assert_eq!(DISPLAY_CASE_COLOURS.len(), 16, "every DyeColor value");
        let floor: Vec<String> = display_case_ids().collect();
        let wall: Vec<String> = wall_display_case_ids().collect();
        assert_eq!(floor.len(), 192, "12 woods x 16 colours");
        assert_eq!(wall.len(), 192, "12 woods x 16 colours");
        for id in floor.iter().chain(wall.iter()) {
            assert_eq!(Family::of(id), Some(Family::DisplayCase), "{id}");
            assert_eq!(slots(id), Some(DISPLAY_CASE_SLOTS), "{id}");
            assert_eq!(menu(id), None, "{id}");
        }
        assert_eq!(
            display_case_id("black", "oak"),
            "bibliocraft:black_oak_display_case"
        );
        assert_eq!(
            wall_display_case_id("red", "spruce"),
            "bibliocraft:red_spruce_wall_display_case"
        );
        assert_eq!(DISPLAY_CASE, "bibliocraft:black_oak_display_case");
    }

    /// `AbstractDisplayCaseBlock.useItemOn` then `BCFacingInteractibleBlock.useItemOn`:
    /// sneak toggles open; a closed case opens; an open case with an empty hand and
    /// slot closes; otherwise an accessible open case swaps and an inaccessible one
    /// passes.
    #[test]
    fn a_display_case_opens_then_swaps_from_its_access_side() {
        use super::DisplayCaseAction::{Close, Open, Pass, Swap, Toggle};
        let open = true;
        let closed = false;
        // Sneak toggles, whatever else is true.
        assert_eq!(display_case_use(closed, true, true, true, true), Toggle);
        assert_eq!(display_case_use(open, true, false, false, false), Toggle);
        // A closed case opens.
        assert_eq!(display_case_use(closed, false, true, true, true), Open);
        assert_eq!(display_case_use(closed, false, false, false, false), Open);
        // An open, empty case closes on an empty-hand click.
        assert_eq!(display_case_use(open, false, true, true, true), Close);
        // An open case swaps: an item in hand goes in, an item in the slot comes out.
        assert_eq!(display_case_use(open, false, false, true, true), Swap);
        assert_eq!(display_case_use(open, false, true, false, true), Swap);
        assert_eq!(display_case_use(open, false, false, false, true), Swap);
        // Without access (or with nothing to swap) the click is the game's.
        assert_eq!(display_case_use(open, false, false, true, false), Pass);
        assert_eq!(display_case_use(open, false, true, false, false), Pass);
    }

    /// `canAccessFromDirection`: the floor case is reachable from its top face only,
    /// the wall case from the face it faces.
    #[test]
    fn the_floor_case_is_reached_from_above_and_the_wall_case_from_its_face() {
        for facing in Facing::ALL {
            assert!(display_case_access(false, facing, "up"), "{facing:?}");
            for face in ["down", "north", "east", "south", "west"] {
                assert!(
                    !display_case_access(false, facing, face),
                    "{facing:?} {face}"
                );
            }
            assert!(display_case_access(true, facing, facing.id()), "{facing:?}");
            for face in ["up", "down"] {
                assert!(
                    !display_case_access(true, facing, face),
                    "{facing:?} {face}"
                );
            }
            for other in Facing::ALL.into_iter().filter(|other| *other != facing) {
                assert!(
                    !display_case_access(true, facing, other.id()),
                    "{facing:?} {}",
                    other.id()
                );
            }
        }
    }

    /// `DisplayCaseBlock.getShape`: the Z shape for a north/south facing, its quarter
    /// turn for east/west (`ShapeUtil.rotate`).
    #[test]
    fn the_floor_display_case_shape_turns_with_the_facing_axis() {
        let z = [0.0625, 0.0, 0.0, 0.9375, 0.5, 1.0];
        assert_eq!(display_case_shape(Facing::North), vec![z]);
        assert_eq!(display_case_shape(Facing::South), vec![z]);
        let x = [0.0, 0.0, 0.0625, 1.0, 0.5, 0.9375];
        assert_eq!(display_case_shape(Facing::East), vec![x]);
        assert_eq!(display_case_shape(Facing::West), vec![x]);
    }

    /// `WallDisplayCaseBlock.getShape`: one box, rotated per facing.
    #[test]
    fn the_wall_display_case_shape_rotates_per_facing() {
        let north = [0.0625, 0.0, 0.5, 0.9375, 1.0, 1.0];
        assert_eq!(wall_display_case_shape(Facing::North), vec![north]);
        for facing in [Facing::East, Facing::South, Facing::West] {
            assert_ne!(
                wall_display_case_shape(facing),
                vec![north],
                "{facing:?} must not be the north box"
            );
        }
        let east: Vec<[f64; 6]> = [north]
            .iter()
            .map(|b| {
                rotate_y(
                    Box3::new(b[0..3].try_into().unwrap(), b[3..6].try_into().unwrap()),
                    1,
                )
                .to_array()
            })
            .collect();
        assert_eq!(wall_display_case_shape(Facing::East), east);
    }

    /// The declared state space: the template's four facings times the declared
    /// `waterlogged` and `open`.
    #[test]
    fn a_display_case_declares_four_facings_two_waterlogged_and_two_open() {
        assert_eq!(DISPLAY_CASE_STATES, 4 * 2 * 2);
    }

    /// The potion shelf id is a potion shelf, not a shelf: the two suffixes nest
    /// (`_potion_shelf` ends in `_shelf`) and the longest match must win.
    #[test]
    fn the_potion_shelf_is_not_a_shelf() {
        for id in potion_shelf_ids() {
            assert_eq!(Family::of(&id), Some(Family::PotionShelf), "{id}");
        }
        assert_eq!(Family::of(SHELF), Some(Family::Shelf));
        assert_eq!(Family::of(POTION_SHELF), Some(Family::PotionShelf));
        assert_eq!(
            Family::of("bibliocraft:oak_potion_shelf").map(Family::suffix),
            Some("potion_shelf")
        );
    }

    /// The family covers every wood type once, in upstream's order, and each id
    /// is a potion shelf with the family's slots and menu.
    #[test]
    fn every_wood_type_has_a_potion_shelf_with_twelve_slots_and_a_menu() {
        let ids: Vec<String> = potion_shelf_ids().collect();
        assert_eq!(ids.len(), WOOD_TYPES.len());
        for (id, wood) in ids.iter().zip(WOOD_TYPES) {
            assert_eq!(id, &format!("bibliocraft:{wood}_potion_shelf"));
            assert_eq!(slots(id), Some(POTION_SHELF_SLOTS));
            assert_eq!(menu(id), Some(POTION_SHELF_MENU));
        }
        assert_eq!(POTION_SHELF_SLOTS, 12);
    }

    /// `BCFacingInteractibleBlock.canAccessFromDirection`: the shelf is reached
    /// from its facing side and from the side facing it, never from the others.
    #[test]
    fn the_potion_shelf_is_reached_from_its_facing_and_its_back() {
        for facing in Facing::ALL {
            assert!(potion_shelf_access(facing, facing.id()), "{facing:?}");
            assert!(
                potion_shelf_access(facing, facing.opposite().id()),
                "{facing:?}"
            );
            for face in Facing::ALL
                .into_iter()
                .filter(|other| *other != facing && *other != facing.opposite())
            {
                assert!(
                    !potion_shelf_access(facing, face.id()),
                    "{facing:?} {}",
                    face.id()
                );
            }
        }
    }

    /// `PotionShelfBlock.lookingAtSlot`: the hit point maps to the 3 x 4 cell grid,
    /// row-major (`i * 4 + j`), or no cell outside it.
    #[test]
    fn the_potion_shelf_hit_maps_to_its_cell() {
        let pos = [0, 80, 0];
        let at = |x: f64, y: f64, z: f64| [x, 80.0 + y, z];
        // Facing south: the cells are read on the X axis, no mirror (west).
        assert_eq!(
            potion_shelf_slot(Facing::South, at(0.25, 0.8, 0.25), pos),
            Some(0)
        );
        assert_eq!(
            potion_shelf_slot(Facing::South, at(0.5, 0.5, 0.25), pos),
            Some(6)
        );
        assert_eq!(
            potion_shelf_slot(Facing::South, at(0.75, 0.2, 0.25), pos),
            Some(11)
        );
        // Facing east mirrors the axis (the row reads `1.25 - z`).
        assert_eq!(
            potion_shelf_slot(Facing::East, at(0.25, 0.8, 0.8), pos),
            Some(0)
        );
        assert_eq!(
            potion_shelf_slot(Facing::East, at(0.75, 0.8, 0.2), pos),
            Some(3)
        );
        // Between cells and outside the grid: no slot (upstream's -1).
        assert_eq!(
            potion_shelf_slot(Facing::South, at(0.5, 0.95, 0.25), pos),
            None
        );
        assert_eq!(
            potion_shelf_slot(Facing::South, at(0.02, 0.5, 0.25), pos),
            None
        );
    }

    /// `BCUtil.swapItem` into a slotCapacity-1 handler (the potion shelf's and
    /// the disc rack's): the whole hand stack must fit, the slot must be
    /// fillable, and two empty halves swap nothing.
    #[test]
    fn capacity_one_swap_needs_one_fitting_item() {
        assert!(
            capacity_one_swap(1, true, false),
            "an item into an empty slot"
        );
        assert!(capacity_one_swap(1, true, true), "an item against an item");
        assert!(capacity_one_swap(0, false, true), "an empty hand takes");
        assert!(!capacity_one_swap(0, false, false), "nothing to swap");
        assert!(
            !capacity_one_swap(2, true, false),
            "a stack of two does not fit"
        );
        assert!(
            !capacity_one_swap(1, false, false),
            "a refused item is not inserted"
        );
        assert!(
            !capacity_one_swap(1, false, true),
            "a refused item does not swap out the slot either"
        );
    }

    /// `PotionShelfBlock.getShape`: the three upstream boxes per facing.
    #[test]
    fn the_potion_shelf_shape_rotates_per_facing() {
        let north = potion_shelf_shape(Facing::North);
        assert_eq!(north.len(), 3);
        assert_eq!(north[0], [0.0, 0.0625, 0.75, 1.0, 1.0, 1.0]);
        assert_eq!(north[1], [0.0, 0.0, 0.75, 0.0625, 0.0625, 1.0]);
        assert_eq!(north[2], [0.9375, 0.0, 0.75, 1.0, 0.0625, 1.0]);
        let south = potion_shelf_shape(Facing::South);
        assert_eq!(south[0], [0.0, 0.0625, 0.0, 1.0, 1.0, 0.25]);
        for facing in Facing::ALL {
            assert_eq!(potion_shelf_shape(facing).len(), 3, "{facing:?}");
        }
        assert_ne!(potion_shelf_shape(Facing::East), north);
    }

    /// The cookie jar is its own family: one block with no wood prefix, so the
    /// suffix rule's `_` boundary cannot match it and the exact id is checked.
    #[test]
    fn the_cookie_jar_is_its_own_family() {
        assert_eq!(Family::of(COOKIE_JAR), Some(Family::CookieJar));
        assert_eq!(
            Family::of("bibliocraft:cookie_jar"),
            Some(Family::CookieJar)
        );
        // The classifier is the naming rule, not the registry (a willow
        // bookcase classifies as a bookcase too): any id ending in the suffix.
        assert_eq!(
            Family::of("bibliocraft:oak_cookie_jar"),
            Some(Family::CookieJar)
        );
    }

    /// `CookieJarBlockEntity`: eight slots of capacity one, the cookie tag, and
    /// the menu an opener's click shows.
    #[test]
    fn the_cookie_jar_has_eight_slots_its_menu_and_the_cookie_tag() {
        assert_eq!(COOKIE_JAR_SLOTS, 8);
        assert_eq!(slots(COOKIE_JAR), Some(COOKIE_JAR_SLOTS));
        assert_eq!(menu(COOKIE_JAR), Some(COOKIE_JAR_MENU));
        assert_eq!(COOKIE_JAR_COOKIES, "bibliocraft:cookie_jar_cookies");
        assert!(cookie_jar_menu("bibliocraft:cookie_jar"));
        assert!(!cookie_jar_menu(BOOKCASE_MENU));
        assert!(!cookie_jar_menu(SHELF_MENU));
    }

    /// `CookieJarBlock.getShape`: the body and the neck always, the lid only
    /// while the jar is closed.
    #[test]
    fn the_cookie_jar_shape_has_a_lid_only_when_closed() {
        let open = cookie_jar_shape(true);
        assert_eq!(
            open,
            vec![
                [0.125, 0.0, 0.125, 0.875, 0.625, 0.875],
                [0.25, 0.625, 0.25, 0.75, 0.75, 0.75],
            ]
        );
        let closed = cookie_jar_shape(false);
        assert_eq!(closed.len(), 3);
        assert_eq!(closed[..2], open[..]);
        assert_eq!(closed[2], [0.1875, 0.75, 0.1875, 0.8125, 0.875, 0.8125]);
    }

    /// `CookieJarBlock.getAnalogOutputSignal`: 15 while open, 0 closed.
    #[test]
    fn the_cookie_jar_comparator_answers_its_open_state() {
        assert_eq!(cookie_jar_signal(false), 0);
        assert_eq!(cookie_jar_signal(true), 15);
    }

    /// The disc rack is one family over the floor block and its wall form: the
    /// wall form has no item of its own but the same nine-slot container and
    /// menu (`BCBlocks.DISC_RACK`/`WALL_DISC_RACK`, one `BCBlockEntities` type).
    #[test]
    fn the_disc_rack_is_one_family_over_both_forms() {
        assert_eq!(Family::of(DISC_RACK), Some(Family::DiscRack));
        assert_eq!(Family::of(WALL_DISC_RACK), Some(Family::DiscRack));
        assert_eq!(
            Family::of("bibliocraft:wall_disc_rack").map(Family::suffix),
            Some("disc_rack")
        );
        assert_eq!(DISC_RACK_SLOTS, 9);
        assert_eq!(slots(DISC_RACK), Some(DISC_RACK_SLOTS));
        assert_eq!(slots(WALL_DISC_RACK), Some(DISC_RACK_SLOTS));
        assert_eq!(menu(DISC_RACK), Some(DISC_RACK_MENU));
        assert_eq!(menu(WALL_DISC_RACK), Some(DISC_RACK_MENU));
        assert_eq!(DISC_RACK_DISCS, "bibliocraft:disc_rack_discs");
        // The template's four facings times the declared `waterlogged`.
        assert_eq!(DISC_RACK_STATES, 8);
    }

    /// `DiscRackBlock.getShape` reads the facing's **axis**: the Z boxes on a
    /// north/south facing, the same boxes turned a quarter on east/west.
    #[test]
    fn the_disc_rack_shape_follows_the_facing_axis() {
        let z = vec![
            [0.3125, 0.0, 0.1875, 0.6875, 0.0625, 0.8125],
            [0.375, 0.0625, 0.203125, 0.625, 0.25, 0.796875],
        ];
        assert_eq!(disc_rack_shape(Facing::North), z);
        assert_eq!(disc_rack_shape(Facing::South), z);
        let x: Vec<[f64; 6]> = z
            .iter()
            .map(|box6| {
                rotate_y(
                    Box3::new([box6[0], box6[1], box6[2]], [box6[3], box6[4], box6[5]]),
                    1,
                )
                .to_array()
            })
            .collect();
        assert_eq!(disc_rack_shape(Facing::East), x);
        assert_eq!(disc_rack_shape(Facing::West), x);
    }

    /// `WallDiscRackBlock.getShape`: the north boxes, rotated per facing.
    #[test]
    fn the_wall_disc_rack_shape_rotates_per_facing() {
        let north = wall_disc_rack_shape(Facing::North);
        assert_eq!(
            north,
            vec![
                [0.3125, 0.1875, 0.9375, 0.6875, 0.8125, 1.0],
                [0.375, 0.203125, 0.75, 0.625, 0.796875, 0.9375],
            ]
        );
        let east = wall_disc_rack_shape(Facing::East);
        assert_eq!(east[0], [0.0, 0.1875, 0.3125, 0.0625, 0.8125, 0.6875]);
        assert_eq!(east[1], [0.0625, 0.203125, 0.375, 0.25, 0.796875, 0.625]);
    }

    /// `canAccessFromDirection`: the floor rack is reached from above and from
    /// the two sides across its facing; the wall rack from its facing side and
    /// the two sides across it - never from behind or from the wrong axis.
    #[test]
    fn the_disc_rack_access_rules_differ_between_floor_and_wall() {
        for facing in Facing::ALL {
            let across: Vec<&str> = Facing::ALL
                .into_iter()
                .filter(|other| *other != facing && *other != facing.opposite())
                .map(Facing::id)
                .collect();
            assert!(disc_rack_access(false, facing, "up"), "{facing:?}");
            for side in &across {
                assert!(disc_rack_access(false, facing, side), "{facing:?} {side}");
            }
            for face in [facing.id(), facing.opposite().id(), "down"] {
                assert!(!disc_rack_access(false, facing, face), "{facing:?} {face}");
            }
            assert!(disc_rack_access(true, facing, facing.id()), "{facing:?}");
            for side in &across {
                assert!(disc_rack_access(true, facing, side), "{facing:?} {side}");
            }
            for face in [facing.opposite().id(), "up", "down"] {
                assert!(!disc_rack_access(true, facing, face), "{facing:?} {face}");
            }
        }
    }

    /// `DiscRackBlock.lookingAtSlot`: the hit point maps to one of nine slots
    /// along the facing's axis (mirrored per facing), and
    /// `WallDiscRackBlock.lookingAtSlot` maps it down the vertical.
    #[test]
    fn the_disc_rack_hit_maps_to_its_slot_on_both_forms() {
        let pos = [10, 80, 20];
        let at = |x: f64, y: f64, z: f64| [10.0 + x, 80.0 + y, 20.0 + z];
        // The floor rack: south reads z from the low end, north mirrors it,
        // east reads x and west mirrors it.
        assert_eq!(
            disc_rack_slot(Facing::South, at(0.5, 0.1, 0.25), pos),
            Some(0)
        );
        assert_eq!(
            disc_rack_slot(Facing::South, at(0.5, 0.1, 0.75), pos),
            Some(8)
        );
        assert_eq!(
            disc_rack_slot(Facing::North, at(0.5, 0.1, 0.25), pos),
            Some(8)
        );
        assert_eq!(
            disc_rack_slot(Facing::North, at(0.5, 0.1, 0.75), pos),
            Some(0)
        );
        assert_eq!(
            disc_rack_slot(Facing::East, at(0.25, 0.1, 0.5), pos),
            Some(0)
        );
        assert_eq!(
            disc_rack_slot(Facing::West, at(0.25, 0.1, 0.5), pos),
            Some(8)
        );
        // Past the ninth slot: no slot (upstream's -1).
        assert_eq!(disc_rack_slot(Facing::South, at(0.5, 0.1, 0.9), pos), None);
        // The wall rack: slot 0 is the top, 8 the bottom, below it none.
        assert_eq!(wall_disc_rack_slot(at(0.5, 0.78, 0.95), pos), Some(0));
        assert_eq!(wall_disc_rack_slot(at(0.5, 0.25, 0.95), pos), Some(8));
        assert_eq!(wall_disc_rack_slot(at(0.5, 0.1, 0.95), pos), None);
    }

    /// `DiscRackItem.getPlacementState`: the floor rack faces the look
    /// clockwise - a player looking north (yaw 180) places it east, and the
    /// template's own rule (the look's opposite) is not the answer.
    #[test]
    fn the_disc_rack_faces_the_look_clockwise() {
        // Yaw 0 looks south, 90 west, 180 north, 270 east (vanilla).
        assert_eq!(disc_rack_placement_facing(0.0), Facing::West);
        assert_eq!(disc_rack_placement_facing(90.0), Facing::North);
        assert_eq!(disc_rack_placement_facing(180.0), Facing::East);
        assert_eq!(disc_rack_placement_facing(270.0), Facing::South);
    }

    /// `BCBlocks.DINNER_PLATE` is one block: a one-slot family with no menu
    /// (`DinnerPlateBlockEntity` is a one-slot `BCBlockEntity`, and the click is
    /// its only interface).
    #[test]
    fn the_dinner_plate_is_a_one_slot_family_without_a_menu() {
        assert_eq!(DINNER_PLATE, "bibliocraft:dinner_plate");
        assert_eq!(Family::of(DINNER_PLATE), Some(Family::DinnerPlate));
        assert_eq!(slots(DINNER_PLATE), Some(DINNER_PLATE_SLOTS));
        assert_eq!(DINNER_PLATE_SLOTS, 1);
        assert_eq!(menu(DINNER_PLATE), None);
    }

    /// `DinnerPlateBlock.SHAPE`: fifteen fixed boxes, the plate and its rim.
    #[test]
    fn the_dinner_plate_shape_is_upstreams_fifteen_boxes() {
        let shape = dinner_plate_shape();
        assert_eq!(shape.len(), 15);
        assert_eq!(shape[0], [0.25, 0.0, 0.3125, 0.75, 0.0625, 0.6875]);
        assert_eq!(
            shape[14],
            [0.28125, 0.03125, 0.59375, 0.34375, 0.09375, 0.65625]
        );
    }

    /// `DinnerPlateBlock.useItemOn`: a food click fills an empty plate, any
    /// click on a filled one bites, and an empty hand on an empty plate passes.
    #[test]
    fn a_dinner_plate_click_fills_bites_or_passes() {
        assert_eq!(dinner_plate_use(true, false), DinnerPlateUse::Fill);
        assert_eq!(dinner_plate_use(true, true), DinnerPlateUse::Bite);
        assert_eq!(dinner_plate_use(false, true), DinnerPlateUse::Bite);
        assert_eq!(dinner_plate_use(false, false), DinnerPlateUse::Pass);
    }

    /// The third bite eats the stored food and resets the progress; a saved
    /// state already at the maximum resets instead of overflowing 0..3.
    #[test]
    fn three_bites_finish_a_dinner_plates_food() {
        let (progress, eaten) = dinner_plate_bite(0);
        assert_eq!((progress, eaten), (1, false));
        let (progress, eaten) = dinner_plate_bite(progress);
        assert_eq!((progress, eaten), (2, false));
        let (progress, eaten) = dinner_plate_bite(progress);
        assert_eq!((progress, eaten), (0, true));
        assert_eq!(dinner_plate_bite(3), (0, true));
    }

    /// `BCBlocks.SWORD_PEDESTAL` is one block: a one-slot family with no menu
    /// (`SwordPedestalBlockEntity` is a one-slot `BCBlockEntity`, and the click
    /// is its only interface).
    #[test]
    fn the_sword_pedestal_is_a_one_slot_family_without_a_menu() {
        assert_eq!(SWORD_PEDESTAL, "bibliocraft:sword_pedestal");
        assert_eq!(Family::of(SWORD_PEDESTAL), Some(Family::SwordPedestal));
        assert_eq!(slots(SWORD_PEDESTAL), Some(SWORD_PEDESTAL_SLOTS));
        assert_eq!(SWORD_PEDESTAL_SLOTS, 1);
        assert_eq!(menu(SWORD_PEDESTAL), None);
    }

    /// `SwordPedestalBlock.getShape`: the four stepped boxes read the facing's
    /// axis - the Z boxes on north/south, one quarter turn on east/west.
    #[test]
    fn the_sword_pedestal_shape_turns_with_the_facings_axis() {
        let north = sword_pedestal_shape(Facing::North);
        assert_eq!(north.len(), 4);
        assert_eq!(north[0], [0.0, 0.0, 0.25, 1.0, 0.0625, 0.75]);
        assert_eq!(north, sword_pedestal_shape(Facing::South));
        let east = sword_pedestal_shape(Facing::East);
        assert_eq!(east[0], [0.25, 0.0, 0.0, 0.75, 0.0625, 1.0]);
        assert_eq!(east, sword_pedestal_shape(Facing::West));
    }

    /// `SwordPedestalBlock.canAccessFromDirection` (every face but the bottom)
    /// and `getAnalogOutputSignal` (15 while the slot holds a sword).
    #[test]
    fn a_sword_pedestal_reaches_every_face_but_the_bottom_and_answers_15_full() {
        assert!(!sword_pedestal_access("down"));
        for face in ["up", "north", "south", "east", "west"] {
            assert!(sword_pedestal_access(face));
        }
        assert_eq!(sword_pedestal_signal(false), 0);
        assert_eq!(sword_pedestal_signal(true), 15);
    }

    // ---------------------------------------------------------------------
    // Slice 17 - the clock family
    // ---------------------------------------------------------------------

    /// `BCBlocks.FANCY_CLOCK`/`WALL_FANCY_CLOCK`/`GRANDFATHER_CLOCK` are
    /// three forms of one family: the suffix match finds all of them, and a
    /// clock stores nothing and opens no menu (its screen is client-side).
    #[test]
    fn the_three_clock_forms_are_one_family() {
        for block in [
            "bibliocraft:oak_fancy_clock",
            "bibliocraft:oak_wall_fancy_clock",
            "bibliocraft:oak_grandfather_clock",
        ] {
            assert_eq!(Family::of(block), Some(Family::Clock), "{block}");
        }
        assert_eq!(ClockKind::of(FANCY_CLOCK), Some(ClockKind::Fancy));
        assert_eq!(ClockKind::of(WALL_FANCY_CLOCK), Some(ClockKind::Wall));
        assert_eq!(
            ClockKind::of(GRANDFATHER_CLOCK),
            Some(ClockKind::Grandfather)
        );
        assert_eq!(ClockKind::of("bibliocraft:oak_bookcase"), None);
        // 12 wood types x 3 forms.
        assert_eq!(clock_block_ids().count(), 36);
        assert_eq!(slots(FANCY_CLOCK), None);
        assert_eq!(menu(GRANDFATHER_CLOCK), None);
    }

    /// The state sets: `facing` x `waterlogged` x `powered` (16), and the
    /// grandfather's extra `half` (32).
    #[test]
    fn the_clock_states_are_facing_waterlogged_powered_and_half() {
        assert_eq!(ClockKind::Fancy.state_count(), 16);
        assert_eq!(ClockKind::Wall.state_count(), 16);
        assert_eq!(ClockKind::Grandfather.state_count(), 32);
        assert_eq!(ClockHalf::Lower.id(), "lower");
        assert_eq!(ClockHalf::from_id("upper"), Some(ClockHalf::Upper));
        assert_eq!(ClockHalf::from_id("half"), None);
    }

    /// `FancyClockBlock.getShape` reads the facing's axis: the X boxes on
    /// east/west, the same turned a quarter on north/south.
    #[test]
    fn the_fancy_clock_shape_turns_with_the_facings_axis() {
        let east = clock_shape(ClockKind::Fancy, Facing::East, ClockHalf::Lower);
        assert_eq!(east.len(), 8);
        assert_eq!(east[0], [0.25, 0.0, 0.25, 0.75, 0.0625, 0.75]);
        assert_eq!(
            east,
            clock_shape(ClockKind::Fancy, Facing::West, ClockHalf::Lower)
        );
        let north = clock_shape(ClockKind::Fancy, Facing::North, ClockHalf::Lower);
        assert_eq!(north[1], [0.25, 0.0625, 0.3125, 0.75, 0.875, 0.6875]);
        assert_eq!(
            north,
            clock_shape(ClockKind::Fancy, Facing::South, ClockHalf::Lower)
        );
    }

    /// `WallFancyClockBlock.getShape`: a shape per facing; north is upstream's
    /// set, east is it turned one quarter.
    #[test]
    fn the_wall_clock_shape_is_per_facing() {
        let north = clock_shape(ClockKind::Wall, Facing::North, ClockHalf::Lower);
        assert_eq!(north.len(), 7);
        assert_eq!(north[0], [0.25, 0.0625, 0.625, 0.75, 0.875, 1.0]);
        let east = clock_shape(ClockKind::Wall, Facing::East, ClockHalf::Lower);
        assert_eq!(east[0], [0.0, 0.0625, 0.25, 0.375, 0.875, 0.75]);
    }

    /// `GrandfatherClockBlock.getShape` differs by half (the upper half is the
    /// face; the lower the case) and, like the fancy clock, by the facing axis.
    #[test]
    fn the_grandfather_clock_shape_reads_the_half_and_the_axis() {
        let top = clock_shape(ClockKind::Grandfather, Facing::North, ClockHalf::Upper);
        let bottom = clock_shape(ClockKind::Grandfather, Facing::North, ClockHalf::Lower);
        assert_eq!(top.len(), 7);
        assert_eq!(bottom.len(), 5);
        assert_ne!(top, bottom);
        assert_eq!(top[0], [0.25, 0.0, 0.3125, 0.75, 0.875, 0.6875]);
        assert_eq!(bottom[0], [0.25, 0.0625, 0.3125, 0.75, 1.0, 0.6875]);
        let east = clock_shape(ClockKind::Grandfather, Facing::East, ClockHalf::Upper);
        assert_eq!(east[0], [0.3125, 0.0, 0.25, 0.6875, 0.875, 0.75]);
    }

    /// `ClockBER.extractRenderState`: the hands answer the day time on a
    /// 12-hour face - half a day repeats - and the pendulum swings on a
    /// 40-tick period.
    #[test]
    fn the_hands_follow_the_day_time_and_repeat_every_half_day() {
        assert_eq!(clock_hands_rotation(0), -180.0);
        assert_eq!(clock_hands_rotation(3000), -270.0);
        assert_eq!(clock_hands_rotation(6000), 0.0);
        assert_eq!(clock_hands_rotation(9000), -90.0);
        // A 12-hour face: noon and midnight point the same way.
        assert_eq!(clock_hands_rotation(18000), clock_hands_rotation(6000));
        assert_eq!(clock_minute_rotation(-183.0), -36.0);
        assert_eq!(clock_pendulum_rotation(10), -1.0);
        assert!(clock_pendulum_rotation(30) > 0.99);
    }

    /// The wall-clock reading the readout prints: Minecraft's day starts at
    /// 06:00, so time 0 is 6, 6000 is 12 and 18000 is 0.
    #[test]
    fn the_clock_reads_a_twenty_four_hour_face_from_the_day_time() {
        assert_eq!(clock_hour_of_day(0), 6);
        assert_eq!(clock_hour_of_day(6000), 12);
        assert_eq!(clock_hour_of_day(18000), 0);
        assert_eq!(clock_hour_of_day(30000), 12);
        assert_eq!(clock_minute_of_hour(6150), 9);
    }

    /// `ClockTrigger.getInGameTime`: hour 0 is midnight (time 18000), and the
    /// in-game time wraps the day.
    #[test]
    fn a_trigger_fires_at_its_in_game_time() {
        assert_eq!(clock_trigger_time(0, 0), 18000);
        assert_eq!(clock_trigger_time(6, 0), 0);
        assert_eq!(clock_trigger_time(12, 0), 6000);
        assert_eq!(clock_trigger_time(0, 1), 18016);
        assert_eq!(clock_trigger_time(23, 59), 17983);
        assert!(clock_trigger_fires(6000, 6000));
        assert!(clock_trigger_fires(6000, 30000));
        assert!(!clock_trigger_fires(6000, 6001));
    }

    /// `ClockBlockEntity.tick`: a trigger at the current time asks for its
    /// sound and its redstone pulse; a trigger at another time asks nothing.
    #[test]
    fn a_matching_trigger_asks_for_its_sound_and_redstone() {
        assert_eq!(
            clock_trigger_effects(&[(12, 0, true, false)], 6000),
            (true, false)
        );
        assert_eq!(
            clock_trigger_effects(&[(12, 0, false, true)], 6000),
            (false, true)
        );
        assert_eq!(
            clock_trigger_effects(&[(12, 0, true, true)], 6000),
            (true, true)
        );
        assert_eq!(
            clock_trigger_effects(&[(12, 0, true, true)], 6001),
            (false, false)
        );
    }

    /// The ticking sound: every 20 ticks while time advances - the even
    /// second ticks, the odd one tocks.
    #[test]
    fn the_clock_ticks_every_second_while_time_advances() {
        assert_eq!(clock_tick_sound(6000, true, true), Some(ClockSound::Tick));
        assert_eq!(clock_tick_sound(6020, true, true), Some(ClockSound::Tock));
        assert_eq!(clock_tick_sound(6001, true, true), None);
        assert_eq!(clock_tick_sound(6000, false, true), None);
        assert_eq!(clock_tick_sound(6000, true, false), None);
    }

    /// `ClockBlockEntity.redstoneTick = 2`: a fired redstone trigger keeps the
    /// powered state for two ticks, and the comparator reads 15 while it is set.
    #[test]
    fn a_redstone_trigger_pulses_for_two_ticks() {
        assert_eq!(clock_redstone_pulse(2), (1, true));
        assert_eq!(clock_redstone_pulse(1), (0, false));
        assert_eq!(clock_redstone_pulse(0), (0, false));
        assert_eq!(clock_powered_signal(true), 15);
        assert_eq!(clock_powered_signal(false), 0);
    }

    /// `FancyClockItem.getPlacementState`: an up click places the floor form,
    /// any other face the wall form. The grandfather needs room above.
    #[test]
    fn the_clock_item_places_its_form_from_the_clicked_face() {
        assert_eq!(clock_placement_kind(true), ClockKind::Fancy);
        assert_eq!(clock_placement_kind(false), ClockKind::Wall);
        assert!(grandfather_can_place(true));
        assert!(!grandfather_can_place(false));
    }

    // ------------------------------------------------------------------
    // Slice 18: the typewriter
    // ------------------------------------------------------------------

    /// The typewriter's rules, transcribed from `TypewriterBlock`,
    /// `TypewriterBlockEntity`, `TypewriterPage` and
    /// `TypewriterPageCloningRecipe`: the paper state is the typed line over
    /// two (8 stages over 14 lines), a page completes at 14 lines, paper
    /// inserts while the input slot is empty or holds the same item under its
    /// cap, and cloning needs exactly one written page plus at least one paper.
    #[test]
    fn the_typewriter_rules_follow_the_typed_page() {
        use super::{
            TYPEWRITER_MAX_LINES, TYPEWRITER_SLOTS, typewriter_clone_copies, typewriter_ids,
            typewriter_inserts, typewriter_page_complete, typewriter_paper_state,
        };
        // `TypewriterBlockEntity.OUTPUT` beside `INPUT`: two slots.
        assert_eq!(TYPEWRITER_SLOTS, 2);
        assert_eq!(TYPEWRITER_MAX_LINES, 14);
        // `setPage`: `PAPER` = `page.line() / 2`, a 0..7 integer property.
        assert_eq!(typewriter_paper_state(0), 0);
        assert_eq!(typewriter_paper_state(1), 0);
        assert_eq!(typewriter_paper_state(2), 1);
        assert_eq!(typewriter_paper_state(13), 6);
        assert_eq!(typewriter_paper_state(14), 7);
        assert!(!typewriter_page_complete(13));
        assert!(typewriter_page_complete(14));
        // `insertPaper`: refuses a different item or a full stack.
        assert!(typewriter_inserts(true, false, 0, 64));
        assert!(typewriter_inserts(false, true, 63, 64));
        assert!(!typewriter_inserts(false, true, 64, 64));
        assert!(!typewriter_inserts(false, false, 1, 64));
        // `TypewriterPageCloningRecipe.matches`/`assemble`: one page, any paper.
        assert_eq!(typewriter_clone_copies(1, 3, 0), Some(3));
        assert_eq!(typewriter_clone_copies(1, 1, 0), Some(1));
        assert_eq!(typewriter_clone_copies(0, 3, 0), None);
        assert_eq!(typewriter_clone_copies(2, 3, 0), None);
        assert_eq!(typewriter_clone_copies(1, 0, 0), None);
        assert_eq!(typewriter_clone_copies(1, 2, 1), None);
        // One block per colour plus the clear one, all the family.
        let ids: Vec<String> = typewriter_ids().collect();
        assert_eq!(ids.len(), 17);
        assert_eq!(ids[0], "bibliocraft:typewriter");
        assert_eq!(ids[16], "bibliocraft:black_typewriter");
        for id in &ids {
            assert_eq!(Family::of(id), Some(Family::Typewriter), "{id}");
        }
    }

    // ------------------------------------------------------------------
    // Slice 19: the printing table
    // ------------------------------------------------------------------

    /// The printing table's shape, transcribed from `PrintingTableBlock`: the
    /// table top and its four rim strips, turned a quarter on the X axis
    /// facings, plus the id family (both blocks), its slots and its menu.
    #[test]
    fn the_printing_table_shape_turns_with_its_facing_axis() {
        let north = super::printing_table_shape(Facing::North);
        assert_eq!(
            north,
            vec![
                [0.0, 0.0, 0.0, 1.0, 0.9375, 1.0],
                [0.0, 0.9375, 0.0, 0.0625, 1.0, 1.0],
                [0.1875, 0.9375, 0.0, 0.25, 1.0, 1.0],
                [0.75, 0.9375, 0.0, 0.8125, 1.0, 1.0],
                [0.9375, 0.9375, 0.0, 1.0, 1.0, 1.0],
            ]
        );
        // The same on both Z axis facings: the block turns only by axis.
        assert_eq!(super::printing_table_shape(Facing::South), north);
        // East/west is `ShapeUtil.rotate(Z_SHAPE, CLOCKWISE_90)`.
        assert_eq!(
            super::printing_table_shape(Facing::East),
            vec![
                [0.0, 0.0, 0.0, 1.0, 0.9375, 1.0],
                [0.0, 0.9375, 0.0, 1.0, 1.0, 0.0625],
                [0.0, 0.9375, 0.1875, 1.0, 1.0, 0.25],
                [0.0, 0.9375, 0.75, 1.0, 1.0, 0.8125],
                [0.0, 0.9375, 0.9375, 1.0, 1.0, 1.0],
            ]
        );
        assert_eq!(
            super::printing_table_shape(Facing::West),
            super::printing_table_shape(Facing::East)
        );
        // Two blocks, one family; the 11-slot menu is theirs.
        assert_eq!(
            Family::of(super::PRINTING_TABLE),
            Some(Family::PrintingTable)
        );
        assert_eq!(
            Family::of(super::IRON_PRINTING_TABLE),
            Some(Family::PrintingTable)
        );
        assert_eq!(
            slots(super::PRINTING_TABLE),
            Some(super::PRINTING_TABLE_SLOTS)
        );
        assert_eq!(
            slots(super::IRON_PRINTING_TABLE),
            Some(super::PRINTING_TABLE_SLOTS)
        );
        assert_eq!(super::PRINTING_TABLE_SLOTS, 11);
        assert_eq!(
            menu(super::PRINTING_TABLE),
            Some(super::PRINTING_TABLE_MENU)
        );
        // The family wins over `_table`: a printing table is not a table.
        assert_ne!(Family::of(super::PRINTING_TABLE), Some(Family::Table));
    }

    /// `PrintingTableBindingTypewriterPagesRecipe.concatTypewriterPageText`:
    /// one line per row, each closed by a newline - including a full-width line
    /// (upstream compared a line's *length* with the maximum line *count*).
    #[test]
    fn a_typewriter_page_binds_one_line_per_row() {
        let lines = vec!["HELLO".to_owned(), String::new(), "WORLD".to_owned()];
        assert_eq!(super::page_text(&lines), "HELLO\n\nWORLD\n");
        let full = vec!["SIXTEEN_CHARS_AB".to_owned(), "NEXT".to_owned()];
        assert_eq!(full[0].len(), 16);
        assert_eq!(super::page_text(&full), "SIXTEEN_CHARS_AB\nNEXT\n");
    }

    /// `PrintingTableBindingTypewriterPagesRecipe.matches`: one page at least,
    /// every non-empty grid stack a page, and the right input accepted by the
    /// recipe's ingredient. Paper in the page input matches nothing.
    #[test]
    fn the_binding_recipe_needs_pages_and_an_accepted_right_input() {
        assert!(super::binding_matches(1, 1, true, true));
        assert!(super::binding_matches(9, 9, true, true));
        // A plain paper is a non-empty stack that is not a page.
        assert!(!super::binding_matches(1, 0, true, true));
        // No page, no right input, or an ingredient that refuses it.
        assert!(!super::binding_matches(0, 0, true, true));
        assert!(!super::binding_matches(1, 1, false, true));
        assert!(!super::binding_matches(1, 1, true, false));
    }

    /// `PrintingTableBlockEntity.tick`: the duration advances only while a
    /// recipe is active and the tank is full, and reaching the maximum finishes
    /// it (the duration resets).
    #[test]
    fn the_printing_table_advances_and_finishes_its_recipe() {
        assert_eq!(super::binding_advance(0, 200, true), (1, false));
        assert_eq!(super::binding_advance(0, 200, false), (0, false));
        assert_eq!(super::binding_advance(199, 200, true), (0, true));
        // No recipe: nothing advances and nothing finishes.
        assert_eq!(super::binding_advance(0, 0, true), (0, false));
    }

    /// `PrintingTableBlockEntity.calculateRecipe`: the result slot must be
    /// empty, or hold the same item with the same components under its cap.
    #[test]
    fn the_printing_table_result_must_fit_its_slot() {
        assert!(super::result_fits(true, false, false, 0, 1, 16));
        assert!(super::result_fits(false, true, true, 15, 1, 16));
        assert!(!super::result_fits(false, true, true, 16, 1, 16));
        assert!(!super::result_fits(false, false, true, 0, 1, 16));
        assert!(!super::result_fits(false, true, false, 0, 1, 16));
    }

    /// The label family covers every wood type once, in upstream's order, and
    /// each id is a label with the family's three slots and its own menu.
    #[test]
    fn every_wood_type_has_a_label_with_three_slots_and_a_menu() {
        let ids: Vec<String> = super::label_ids().collect();
        assert_eq!(ids.len(), super::WOOD_TYPES.len());
        for (id, wood) in ids.iter().zip(super::WOOD_TYPES) {
            assert_eq!(id, &format!("bibliocraft:{wood}_label"));
            assert_eq!(super::Family::of(id), Some(super::Family::Label));
            assert_eq!(super::slots(id), Some(super::LABEL_SLOTS));
            assert_eq!(super::menu(id), Some(super::LABEL_MENU));
        }
        assert_eq!(super::slots(super::LABEL), Some(3));
        assert_eq!(super::LABEL_SLOTS, 3);
    }

    /// `LabelBlock.NORTH_SHAPE` is the five upstream boxes, and each other
    /// facing is the north set turned a clockwise quarter per facing.
    #[test]
    fn the_label_shape_is_the_five_upstream_boxes_rotated() {
        let north = vec![
            [0.1875, 0.0625, 0.96875, 0.8125, 0.4375, 1.0],
            [0.78125, 0.0625, 0.9375, 0.8125, 0.4375, 0.96875],
            [0.1875, 0.0625, 0.9375, 0.21875, 0.4375, 0.96875],
            [0.21875, 0.0625, 0.9375, 0.78125, 0.09375, 0.96875],
            [0.21875, 0.40625, 0.9375, 0.78125, 0.4375, 0.96875],
        ];
        assert_eq!(super::label_shape(Facing::North), north);
        assert_eq!(
            super::label_shape(Facing::East),
            super::rotated_boxes(&super::LABEL_NORTH, 1)
        );
        assert_eq!(
            super::label_shape(Facing::South),
            super::rotated_boxes(&super::LABEL_NORTH, 2)
        );
        assert_eq!(
            super::label_shape(Facing::West),
            super::rotated_boxes(&super::LABEL_NORTH, 3)
        );
        assert_ne!(super::label_shape(Facing::East), north);
    }

    /// `LabelBlock.getLightEmission` sums the stored blocks' light and caps it
    /// at 15 (an empty label emits nothing).
    #[test]
    fn a_label_sums_the_light_of_its_stored_blocks_up_to_fifteen() {
        assert_eq!(super::label_light([0, 0, 0]), 0);
        assert_eq!(super::label_light([15, 0, 0]), 15);
        assert_eq!(super::label_light([7, 4, 0]), 11);
        assert_eq!(super::label_light([0, 8, 9]), 15, "the cap");
        assert_eq!(super::label_light([15, 15, 15]), 15);
    }

    /// `LabelBlock.useWithoutItem` forwards to the block opposite the facing:
    /// the support a label is attached to.
    #[test]
    fn a_label_forwards_to_the_block_behind_it() {
        assert_eq!(
            super::label_forward(Facing::South, [10, 64, 20]),
            [10, 64, 19],
            "a south-facing label hangs on the block to its north"
        );
        assert_eq!(
            super::label_forward(Facing::North, [10, 64, 20]),
            [10, 64, 21]
        );
        assert_eq!(
            super::label_forward(Facing::East, [10, 64, 20]),
            [9, 64, 20]
        );
        assert_eq!(
            super::label_forward(Facing::West, [10, 64, 20]),
            [11, 64, 20]
        );
        assert_eq!(super::label_forward(Facing::West, [10, 64, 20])[1], 64);
    }

    /// The facing names round-trip and step one block in each direction.
    #[test]
    fn a_facing_names_itself_and_steps_one_block() {
        for facing in Facing::ALL {
            assert_eq!(Facing::from_id(facing.id()), Some(facing));
            let step = facing.step();
            assert_eq!(step[1], 0);
            assert_eq!(step, facing.opposite().step().map(|value| -value));
        }
        assert_eq!(Facing::from_id("up"), None);
        assert_eq!(Facing::North.step(), [0, 0, -1]);
    }

    /// The stand family covers every wood type plus the iron one, in order,
    /// and each id is a stand with the family's four slots and its own menu.
    #[test]
    fn every_wood_type_and_iron_has_a_stand_with_four_slots_and_a_menu() {
        let ids: Vec<String> = super::fancy_armor_stand_ids().collect();
        assert_eq!(ids.len(), super::WOOD_TYPES.len() + 1);
        for (id, wood) in ids.iter().zip(super::WOOD_TYPES) {
            assert_eq!(id, &format!("bibliocraft:{wood}_fancy_armor_stand"));
            assert_eq!(super::Family::of(id), Some(super::Family::FancyArmorStand));
            assert_eq!(super::slots(id), Some(super::FANCY_ARMOR_STAND_SLOTS));
            assert_eq!(super::menu(id), Some(super::FANCY_ARMOR_STAND_MENU));
        }
        assert_eq!(
            ids.last().map(String::as_str),
            Some(super::IRON_FANCY_ARMOR_STAND),
            "the iron stand is the last of the family, after the wood group"
        );
        assert_eq!(
            super::Family::of(super::IRON_FANCY_ARMOR_STAND),
            Some(super::Family::FancyArmorStand)
        );
        assert_eq!(super::slots(super::FANCY_ARMOR_STAND), Some(4));
    }

    /// `FancyArmorStandBlock.getShape`: the exact upstream boxes per half, the
    /// facing's axis turning the Z set a quarter for east/west.
    #[test]
    fn the_stand_shape_reads_the_facing_axis_per_half() {
        assert_eq!(
            super::fancy_armor_stand_shape(Facing::North, "lower"),
            vec![
                [0.0, 0.0, 0.0, 1.0, 0.125, 1.0],
                [0.375, 0.125, 0.375, 0.625, 1.0, 0.625],
            ]
        );
        assert_eq!(
            super::fancy_armor_stand_shape(Facing::North, "upper"),
            vec![
                [0.375, 0.0, 0.375, 0.625, 0.875, 0.625],
                [0.0625, 0.125, 0.375, 0.9375, 0.5, 0.625],
            ]
        );
        assert_eq!(
            super::fancy_armor_stand_shape(Facing::East, "lower"),
            super::rotated_boxes(&super::FANCY_ARMOR_STAND_Z_BOTTOM, 1)
        );
        assert_eq!(
            super::fancy_armor_stand_shape(Facing::West, "upper"),
            super::rotated_boxes(&super::FANCY_ARMOR_STAND_Z_TOP, 1)
        );
        assert_eq!(
            super::fancy_armor_stand_shape(Facing::South, "lower"),
            super::fancy_armor_stand_shape(Facing::North, "lower"),
            "south is the same axis as north"
        );
        assert_eq!(
            super::fancy_armor_stand_shape(Facing::East, "lower"),
            super::fancy_armor_stand_shape(Facing::North, "lower"),
            "the plinth and the centred post are symmetric, so the bottom set reads the same on both axes"
        );
        assert_ne!(
            super::fancy_armor_stand_shape(Facing::East, "upper"),
            super::fancy_armor_stand_shape(Facing::North, "upper"),
            "the upper shoulders are wider on one axis"
        );
    }

    /// `FancyArmorStandBlock.lookingAtSlot`: the hit's height picks the menu
    /// slot - head/chest on the upper half (split 0.5), legs/feet on the lower
    /// (split 0.4375) - and each maps to the equipment slot it stores.
    #[test]
    fn the_stand_hit_height_picks_the_equipment_slot() {
        assert_eq!(super::fancy_armor_stand_slot("upper", 0.75), 0, "head");
        assert_eq!(super::fancy_armor_stand_slot("upper", 0.25), 1, "chest");
        assert_eq!(super::fancy_armor_stand_slot("lower", 0.5), 2, "legs");
        assert_eq!(super::fancy_armor_stand_slot("lower", 0.1), 3, "feet");
        assert_eq!(
            super::fancy_armor_stand_slot("upper", 0.4999),
            1,
            "just below the upper split is the chest"
        );
        assert_eq!(
            super::fancy_armor_stand_slot("lower", 0.4375),
            2,
            "the lower split itself is the legs"
        );
        for (index, half, y, expected) in [
            (0, "upper", 0.9, "head"),
            (1, "upper", 0.1, "chest"),
            (2, "lower", 0.9, "legs"),
            (3, "lower", 0.1, "feet"),
        ] {
            let slot = super::fancy_armor_stand_slot(half, y);
            assert_eq!(slot, index);
            assert_eq!(super::FANCY_ARMOR_STAND_EQUIPMENT[slot], expected);
        }
    }

    /// `FancyArmorStandBlockEntity.isValid`: each slot takes only the armour
    /// piece whose equippable slot is its own.
    #[test]
    fn a_stand_slot_takes_only_its_own_armour_piece() {
        assert!(super::fancy_armor_stand_accepts(0, Some("head")));
        assert!(super::fancy_armor_stand_accepts(1, Some("chest")));
        assert!(super::fancy_armor_stand_accepts(2, Some("legs")));
        assert!(super::fancy_armor_stand_accepts(3, Some("feet")));
        assert!(!super::fancy_armor_stand_accepts(0, Some("chest")));
        assert!(!super::fancy_armor_stand_accepts(3, Some("head")));
        assert!(!super::fancy_armor_stand_accepts(0, Some("mainhand")));
        assert!(
            !super::fancy_armor_stand_accepts(0, None),
            "a plain item is refused"
        );
        assert!(
            !super::fancy_armor_stand_accepts(4, Some("head")),
            "there is no fifth slot"
        );
    }

    /// `canAccessFromDirection` is every face but up/down, and the two-block
    /// helpers name the other half and the block entity's lower position.
    #[test]
    fn the_stand_is_reached_from_its_sides_and_names_its_halves() {
        for face in ["north", "south", "east", "west"] {
            assert!(super::fancy_armor_stand_access(face), "{face}");
        }
        assert!(!super::fancy_armor_stand_access("up"));
        assert!(!super::fancy_armor_stand_access("down"));
        assert_eq!(super::fancy_armor_stand_other_half("lower"), "upper");
        assert_eq!(super::fancy_armor_stand_other_half("upper"), "lower");
        assert_eq!(
            super::fancy_armor_stand_lower_pos("lower", [3, 64, 5]),
            [3, 64, 5]
        );
        assert_eq!(
            super::fancy_armor_stand_lower_pos("upper", [3, 64, 5]),
            [3, 63, 5]
        );
        assert!(super::fancy_armor_stand_can_place(true));
        assert!(!super::fancy_armor_stand_can_place(false), "no room above");
    }

    // ------------------------------------------------------------ the tool racks

    /// The family covers every wood type once, in upstream's order, and each id
    /// is a tool rack with the family's four slots and menu
    /// (`ToolRackBlockEntity`: `super(…, 4, 1, …)`).
    #[test]
    fn every_wood_type_has_a_tool_rack_with_four_slots_and_a_menu() {
        let ids: Vec<String> = tool_rack_ids().collect();
        assert_eq!(ids.len(), WOOD_TYPES.len());
        for (id, wood) in ids.iter().zip(WOOD_TYPES) {
            assert_eq!(id, &format!("bibliocraft:{wood}_tool_rack"));
            assert_eq!(Family::of(id), Some(Family::ToolRack), "{id}");
            assert_eq!(slots(id), Some(TOOL_RACK_SLOTS));
            assert_eq!(menu(id), Some(TOOL_RACK_MENU));
        }
        assert_eq!(TOOL_RACK, "bibliocraft:oak_tool_rack");
        assert_eq!(TOOL_RACK_SLOTS, 4);
        assert_eq!(Family::of(TOOL_RACK).map(Family::suffix), Some("tool_rack"));
    }

    /// `ToolRackBlock.canAccessFromDirection`: only the facing side reaches the
    /// rack's cells - not the back, unlike the potion shelf's default.
    #[test]
    fn the_tool_rack_is_reached_only_from_its_facing_side() {
        for facing in Facing::ALL {
            assert!(tool_rack_access(facing, facing.id()), "{facing:?}");
            for face in Facing::ALL.into_iter().filter(|other| *other != facing) {
                assert!(
                    !tool_rack_access(facing, face.id()),
                    "{facing:?} {}",
                    face.id()
                );
            }
        }
    }

    /// `ToolRackBlock.lookingAtSlot`: the hit point maps to the 2 x 2 cell grid,
    /// row-major from the top-left cell as the facing sees it (`i * 2 + j`), or
    /// no cell outside it (upstream's `-1`).
    #[test]
    fn the_tool_rack_hit_maps_to_its_cell() {
        let pos = [0, 80, 0];
        let at = |x: f64, y: f64, z: f64| [x, 80.0 + y, z];
        // Facing south reads the Z axis without mirroring (its clockwise is west).
        assert_eq!(
            tool_rack_slot(Facing::South, at(0.3, 0.8, 0.4375), pos),
            Some(0)
        );
        assert_eq!(
            tool_rack_slot(Facing::South, at(0.7, 0.8, 0.4375), pos),
            Some(1)
        );
        assert_eq!(
            tool_rack_slot(Facing::South, at(0.3, 0.2, 0.4375), pos),
            Some(2)
        );
        assert_eq!(
            tool_rack_slot(Facing::South, at(0.7, 0.2, 0.4375), pos),
            Some(3)
        );
        // Facing east mirrors the Z axis (its clockwise is south).
        assert_eq!(
            tool_rack_slot(Facing::East, at(0.4375, 0.8, 0.8), pos),
            Some(0)
        );
        assert_eq!(
            tool_rack_slot(Facing::East, at(0.4375, 0.8, 0.2), pos),
            Some(1)
        );
        // Facing north mirrors the X axis (its clockwise is east).
        assert_eq!(
            tool_rack_slot(Facing::North, at(0.7, 0.8, 0.4375), pos),
            Some(0)
        );
        assert_eq!(
            tool_rack_slot(Facing::North, at(0.3, 0.8, 0.4375), pos),
            Some(1)
        );
        // Outside the grid or between cells: no slot.
        assert_eq!(
            tool_rack_slot(Facing::South, at(0.05, 0.5, 0.4375), pos),
            None
        );
        assert_eq!(
            tool_rack_slot(Facing::South, at(0.5, 0.95, 0.4375), pos),
            None
        );
        assert_eq!(
            tool_rack_slot(Facing::South, at(0.5, 0.05, 0.4375), pos),
            None
        );
    }

    /// `ToolRackBlock.getShape`: the thirteen upstream boxes (frame, panel and
    /// eight pegs), rotated per facing.
    #[test]
    fn the_tool_rack_shape_has_thirteen_boxes_and_rotates() {
        let expected = [
            [0.0625, 0.9375, 0.5, 0.9375, 1.0, 1.0],
            [0.9375, 0.0, 0.5, 1.0, 1.0, 1.0],
            [0.0, 0.0, 0.5, 0.0625, 1.0, 1.0],
            [0.0625, 0.0, 0.5, 0.9375, 0.0625, 1.0],
            [0.0625, 0.0625, 0.5625, 0.9375, 0.9375, 1.0],
            [0.75, 0.0625, 0.5, 0.8125, 0.125, 0.5625],
            [0.625, 0.1875, 0.5, 0.6875, 0.25, 0.5625],
            [0.3125, 0.0625, 0.5, 0.375, 0.125, 0.5625],
            [0.1875, 0.1875, 0.5, 0.25, 0.25, 0.5625],
            [0.75, 0.5, 0.5, 0.8125, 0.5625, 0.5625],
            [0.625, 0.625, 0.5, 0.6875, 0.6875, 0.5625],
            [0.3125, 0.5, 0.5, 0.375, 0.5625, 0.5625],
            [0.1875, 0.625, 0.5, 0.25, 0.6875, 0.5625],
        ];
        let north = tool_rack_shape(Facing::North);
        assert_eq!(north, expected);
        for facing in Facing::ALL {
            assert_eq!(tool_rack_shape(facing).len(), 13, "{facing:?}");
        }
        // A half turn swaps the front and the back: the top frame keeps its Y.
        assert_eq!(
            tool_rack_shape(Facing::South)[0],
            [0.0625, 0.9375, 0.0, 0.9375, 1.0, 0.5]
        );
        assert_ne!(tool_rack_shape(Facing::East), north);
        assert_ne!(tool_rack_shape(Facing::West), north);
    }

    // ----------------------------------------------------------- the fancy signs

    /// The family covers every wood type once in each form, and each id is a
    /// fancy sign (`BCBlocks.FANCY_SIGN`/`WALL_FANCY_SIGN`, one
    /// `BCBlockEntities.FANCY_SIGN` type), sixteen lines a face.
    #[test]
    fn every_wood_type_has_a_fancy_sign_and_a_wall_fancy_sign() {
        let ids: Vec<String> = fancy_sign_ids().collect();
        assert_eq!(ids.len(), WOOD_TYPES.len());
        for (id, wood) in ids.iter().zip(WOOD_TYPES) {
            assert_eq!(id, &format!("bibliocraft:{wood}_fancy_sign"));
            assert_eq!(Family::of(id), Some(Family::FancySign), "{id}");
        }
        let walls: Vec<String> = wall_fancy_sign_ids().collect();
        assert_eq!(walls.len(), WOOD_TYPES.len());
        for (id, wood) in walls.iter().zip(WOOD_TYPES) {
            assert_eq!(id, &format!("bibliocraft:{wood}_wall_fancy_sign"));
            assert_eq!(Family::of(id), Some(Family::FancySign), "{id}");
        }
        assert_eq!(FANCY_SIGN, "bibliocraft:oak_fancy_sign");
        assert_eq!(WALL_FANCY_SIGN, "bibliocraft:oak_wall_fancy_sign");
        assert_eq!(FANCY_SIGN, fancy_sign_id("oak"));
        assert_eq!(WALL_FANCY_SIGN, wall_fancy_sign_id("oak"));
        assert_eq!(FANCY_SIGN_LINES, 16);
        assert_eq!(FANCY_SIGN_WAX, "bibliocraft:fancy_sign_wax");
        assert_eq!(FancySignSide::Front.key(), "front_content");
        assert_eq!(FancySignSide::Back.key(), "back_content");
        assert_eq!(FancySignSide::from_id("front"), Some(FancySignSide::Front));
        assert_eq!(FancySignSide::from_id("back"), Some(FancySignSide::Back));
        assert_eq!(FancySignSide::from_id("side"), None);
    }

    /// `FancySignBlock.getShape`: the nine upstream boxes on the Z axis, the
    /// same set on the X axis (one clockwise quarter - east and west alike),
    /// and the hanging variant's posts at the top.
    #[test]
    fn the_fancy_sign_shape_is_the_nine_upstream_boxes_turned_by_axis() {
        let north = fancy_sign_shape(Facing::North, false);
        assert_eq!(
            north,
            [
                [0.9375, 0.1875, 0.4375, 1.0, 0.8125, 0.5625],
                [0.0, 0.1875, 0.4375, 0.0625, 0.8125, 0.5625],
                [0.0625, 0.75, 0.4375, 0.9375, 0.8125, 0.5625],
                [0.0625, 0.1875, 0.4375, 0.9375, 0.25, 0.5625],
                [0.0625, 0.25, 0.46875, 0.9375, 0.75, 0.53125],
                [0.625, 0.0, 0.4375, 0.75, 0.0625, 0.5625],
                [0.65625, 0.0625, 0.46875, 0.71875, 0.1875, 0.53125],
                [0.25, 0.0, 0.4375, 0.375, 0.0625, 0.5625],
                [0.28125, 0.0625, 0.46875, 0.34375, 0.1875, 0.53125],
            ]
        );
        assert_eq!(fancy_sign_shape(Facing::South, false), north);
        assert_eq!(
            fancy_sign_shape(Facing::West, false),
            fancy_sign_shape(Facing::East, false)
        );
        assert_ne!(fancy_sign_shape(Facing::East, false), north);
        // The left post turns from the west edge to the south edge.
        assert_eq!(
            fancy_sign_shape(Facing::East, false)[1],
            [0.4375, 0.1875, 0.0, 0.5625, 0.8125, 0.0625]
        );
        let hanging = fancy_sign_shape(Facing::North, true);
        assert_eq!(hanging.len(), 9);
        assert_eq!(hanging[2], north[2], "the frame does not move");
        assert_eq!(hanging[0], north[0], "the side posts do not move");
        assert_eq!(hanging[5], [0.625, 0.9375, 0.4375, 0.75, 1.0, 0.5625]);
        assert_eq!(
            hanging[8],
            [0.28125, 0.8125, 0.46875, 0.34375, 0.9375, 0.53125]
        );
        assert_ne!(hanging[6], north[6]);
    }

    /// `WallFancySignBlock.getShape`: the five upstream boxes, rotated per
    /// facing (south is the north set half a turn away).
    #[test]
    fn the_wall_fancy_sign_shape_is_the_five_upstream_boxes_per_facing() {
        assert_eq!(
            wall_fancy_sign_shape(Facing::North),
            [
                [0.9375, 0.1875, 0.875, 1.0, 0.8125, 1.0],
                [0.0, 0.1875, 0.875, 0.0625, 0.8125, 1.0],
                [0.0625, 0.75, 0.875, 0.9375, 0.8125, 1.0],
                [0.0625, 0.1875, 0.875, 0.9375, 0.25, 1.0],
                [0.0625, 0.25, 0.90625, 0.9375, 0.75, 1.0],
            ]
        );
        assert_eq!(
            wall_fancy_sign_shape(Facing::South)[0],
            [0.0, 0.1875, 0.0, 0.0625, 0.8125, 0.125]
        );
        for facing in Facing::ALL {
            assert_eq!(wall_fancy_sign_shape(facing).len(), 5, "{facing:?}");
        }
        assert_ne!(
            wall_fancy_sign_shape(Facing::East),
            wall_fancy_sign_shape(Facing::West)
        );
    }

    /// `FancySignBlock.useWithoutItem`/`WallFancySignBlock.useWithoutItem`: the
    /// floor sign selects the face by the click's axis, the wall sign always
    /// the front.
    #[test]
    fn the_fancy_sign_side_is_the_clicked_face_on_the_floor_form() {
        for facing in Facing::ALL {
            assert_eq!(
                fancy_sign_side(false, facing, facing.id()),
                Some(FancySignSide::Front)
            );
            assert_eq!(
                fancy_sign_side(false, facing, facing.opposite().id()),
                Some(FancySignSide::Back)
            );
            for face in ["up", "down"] {
                assert_eq!(
                    fancy_sign_side(false, facing, face),
                    None,
                    "{facing:?} {face}"
                );
            }
            for other in Facing::ALL
                .into_iter()
                .filter(|other| *other != facing && *other != facing.opposite())
            {
                assert_eq!(fancy_sign_side(false, facing, other.id()), None);
            }
            for face in ["up", "down", facing.id(), facing.opposite().id()] {
                assert_eq!(
                    fancy_sign_side(true, facing, face),
                    Some(FancySignSide::Front),
                    "{facing:?} {face}"
                );
            }
        }
    }

    /// `AbstractFancySignBlock.useItemOn`: honeycomb waxes, an axe unwaxes,
    /// each only against the matching state.
    #[test]
    fn waxing_follows_the_item_and_the_state() {
        assert_eq!(fancy_sign_wax(false, true, false), Some(true));
        assert_eq!(fancy_sign_wax(false, false, true), None);
        assert_eq!(fancy_sign_wax(true, false, true), Some(false));
        assert_eq!(fancy_sign_wax(true, true, false), None);
        assert_eq!(fancy_sign_wax(false, false, false), None);
        assert_eq!(fancy_sign_wax(true, false, false), None);
    }

    /// `AbstractFancySignBlock.useItemOn`: only the exact names `Dinnerbone`
    /// and `Grumm` flip the sign.
    #[test]
    fn a_named_item_flips_the_sign() {
        assert!(fancy_sign_flips(Some("Dinnerbone")));
        assert!(fancy_sign_flips(Some("Grumm")));
        assert!(!fancy_sign_flips(Some("dinnerbone")));
        assert!(!fancy_sign_flips(Some("Oak Sign")));
        assert!(!fancy_sign_flips(None));
    }

    /// `FancySignItem.getPlacementState`: the clicked face picks the form (a
    /// horizontal face the wall one), a ceiling click hangs the floor sign.
    #[test]
    fn the_placement_picks_the_form_from_the_face() {
        assert!(!fancy_sign_wall("up"));
        assert!(!fancy_sign_wall("down"));
        for facing in Facing::ALL {
            assert!(fancy_sign_wall(facing.id()), "{facing:?}");
            assert_eq!(fancy_sign_wall_facing(facing.id()), Some(facing));
        }
        assert_eq!(fancy_sign_wall_facing("up"), None);
        assert_eq!(fancy_sign_wall_facing("down"), None);
        assert!(fancy_sign_hanging("down"));
        assert!(!fancy_sign_hanging("up"));
        assert!(!fancy_sign_hanging("north"));
    }

    /// `FancySignContent.withSize(16)`: one face always reads sixteen lines,
    /// short content is padded, long content truncated, and a write outside
    /// the sixteen is refused.
    #[test]
    fn the_content_is_sixteen_lines_per_face() {
        let lines = fancy_sign_lines(&["hello".to_owned()]);
        assert_eq!(lines.len(), FANCY_SIGN_LINES);
        assert_eq!(lines[0], "hello");
        assert_eq!(lines[15], "");
        let long: Vec<String> = (0..20).map(|index| index.to_string()).collect();
        let truncated = fancy_sign_lines(&long);
        assert_eq!(truncated.len(), FANCY_SIGN_LINES);
        assert_eq!(truncated[15], "15");

        let mut face = fancy_sign_lines(&[]);
        assert!(fancy_sign_write(&mut face, 3, "written"));
        assert_eq!(face[3], "written");
        assert_eq!(fancy_sign_line(&face, 3).as_deref(), Some("written"));
        assert!(!fancy_sign_write(&mut face, FANCY_SIGN_LINES, "refused"));
        assert_eq!(fancy_sign_line(&face, FANCY_SIGN_LINES), None);
    }

    // ------------------------------------------------------ the fancy crafter

    /// The family covers every wood type once, in upstream's order, and each
    /// id is a fancy crafter with the family's eighteen slots and menu
    /// (`FancyCrafterBlockEntity`: 9 grid + 1 result + 8 storage).
    #[test]
    fn every_wood_type_has_a_fancy_crafter_with_eighteen_slots_and_a_menu() {
        let ids: Vec<String> = fancy_crafter_ids().collect();
        assert_eq!(ids.len(), WOOD_TYPES.len());
        for (id, wood) in ids.iter().zip(WOOD_TYPES) {
            assert_eq!(id, &format!("bibliocraft:{wood}_fancy_crafter"));
            assert_eq!(Family::of(id), Some(Family::FancyCrafter), "{id}");
            assert_eq!(slots(id), Some(FANCY_CRAFTER_SLOTS));
            assert_eq!(menu(id), Some(FANCY_CRAFTER_MENU));
        }
        assert_eq!(FANCY_CRAFTER, "bibliocraft:oak_fancy_crafter");
        assert_eq!(FANCY_CRAFTER_SLOTS, 18);
        assert_eq!(FANCY_CRAFTER_GRID, 9);
        assert_eq!(FANCY_CRAFTER_RESULT, 9);
        assert_eq!(FANCY_CRAFTER_STORAGE, 8);
        assert_eq!(FANCY_CRAFTER_SIZE, 3);
    }

    /// `FancyCrafterBlock.getShape`: the seven upstream boxes (base, shelf,
    /// posts, board, frame, cap), rotated per facing.
    #[test]
    fn the_fancy_crafter_shape_has_seven_boxes_and_rotates() {
        let expected = [
            [0.0, 0.0, 0.0, 1.0, 0.25, 1.0],
            [0.0, 0.25, 0.0625, 1.0, 0.625, 1.0],
            [0.0, 0.25, 0.0, 0.125, 0.625, 0.0625],
            [0.875, 0.25, 0.0, 1.0, 0.625, 0.0625],
            [0.0, 0.625, 0.0, 1.0, 0.875, 1.0],
            [0.0625, 0.875, 0.0625, 0.9375, 0.9375, 0.9375],
            [0.0, 0.9375, 0.0, 1.0, 1.0, 1.0],
        ];
        assert_eq!(fancy_crafter_shape(Facing::North), expected);
        for facing in Facing::ALL {
            assert_eq!(fancy_crafter_shape(facing).len(), 7, "{facing:?}");
        }
        // A half turn swaps the front posts and shelf to the far side; the
        // full-square cap is unchanged by any facing.
        assert_eq!(
            fancy_crafter_shape(Facing::South)[1],
            [0.0, 0.25, 0.0, 1.0, 0.625, 0.9375]
        );
        assert_eq!(
            fancy_crafter_shape(Facing::East)[6],
            fancy_crafter_shape(Facing::North)[6]
        );
        assert_ne!(
            fancy_crafter_shape(Facing::East),
            fancy_crafter_shape(Facing::North)
        );
    }

    /// `FancyCrafterBlockEntity.getRedstoneSignal`: the number of filled (or
    /// disabled) grid slots, which a comparator reads.
    #[test]
    fn the_fancy_crafter_signal_counts_filled_grid_cells() {
        assert_eq!(fancy_crafter_signal(&[]), 0);
        assert_eq!(fancy_crafter_signal(&[false; 9]), 0);
        assert_eq!(
            fancy_crafter_signal(&[true, false, true, false, false, false, false, false, false]),
            2
        );
        assert_eq!(fancy_crafter_signal(&[true; 9]), 9);
    }

    /// Upstream counts `crafting_ticks_remaining` down from six in its tick;
    /// the port derives the cadence from game time.
    #[test]
    fn the_fancy_crafter_crafts_once_per_six_ticks() {
        assert!(fancy_crafter_crafts(0));
        for time in 1..FANCY_CRAFTER_CRAFT_TICKS {
            assert!(!fancy_crafter_crafts(time), "{time}");
        }
        assert!(fancy_crafter_crafts(6));
        assert!(fancy_crafter_crafts(12));
        assert!(
            fancy_crafter_crafts(-6),
            "game time wraps, the cadence does not"
        );
    }

    /// Upstream's post-craft loop: a storage slot holding the same item pays
    /// for the grid cell first, so the cell is refilled and the craft can go on.
    #[test]
    fn a_craft_spends_matching_storage_before_the_grid() {
        let planks = Some("minecraft:oak_planks");
        let grid = [planks, planks, planks, None, None, None, None, None, None];
        let storage = [(planks, 2), (Some("minecraft:stone"), 4)];
        let plan = fancy_crafter_consumption(&grid, &storage);
        assert_eq!(plan.storage, vec![2, 0]);
        assert_eq!(plan.grid, vec![0, 0, 1, 0, 0, 0, 0, 0, 0]);

        // No matching storage: every filled cell loses one.
        let plan = fancy_crafter_consumption(&grid, &[(Some("minecraft:stone"), 4)]);
        assert_eq!(plan.storage, vec![0]);
        assert_eq!(plan.grid, vec![1, 1, 1, 0, 0, 0, 0, 0, 0]);

        // Storage of the right item but an exhausted count pays for nothing.
        let plan = fancy_crafter_consumption(&grid[..1], &[(planks, 0)]);
        assert_eq!(plan.storage, vec![0]);
        assert_eq!(plan.grid, vec![1]);
    }

    /// `FancyCrafterBlockEntity.getItemCapability`: the down face is the
    /// output side, every other face the inputs.
    #[test]
    fn the_fancy_crafter_hands_its_inputs_to_every_face_but_down() {
        assert!(!fancy_crafter_face_inputs("down"));
        for face in ["up", "north", "south", "west", "east"] {
            assert!(fancy_crafter_face_inputs(face), "{face}");
        }
    }

    // --------------------------------------------------------- the seat backs

    /// `BCBlocks.SEAT_BACK` is a `Nested` holder over wood x colour and its five
    /// items (`BCItems.*_SEAT_BACK`) are one per `SeatBackType`: 12 x 16 blocks,
    /// 12 x 16 x 5 items, and forty states each (facing x waterlogged x type).
    #[test]
    fn the_seat_back_matrix_is_coloured_wood_with_five_type_items() {
        assert_eq!(SeatBackType::ALL.len(), 5);
        let kinds: Vec<&str> = SeatBackType::ALL.iter().map(|kind| kind.id()).collect();
        assert_eq!(kinds, ["small", "raised", "flat", "tall", "fancy"]);
        assert_eq!(SEAT_BACK, "bibliocraft:white_oak_seat_back");
        assert_eq!(SEAT_BACK_STATES, 40, "facing x waterlogged x type");

        let blocks: Vec<String> = seat_back_block_ids().collect();
        assert_eq!(blocks.len(), WOOD_TYPES.len() * SEAT_COLOURS.len());
        assert!(blocks.contains(&"bibliocraft:red_spruce_seat_back".to_owned()));
        let items: Vec<String> = seat_back_item_ids().collect();
        assert_eq!(
            items.len(),
            WOOD_TYPES.len() * SEAT_COLOURS.len() * SeatBackType::ALL.len()
        );
        assert_eq!(
            seat_back_item_id("red", "spruce", SeatBackType::Tall),
            "bibliocraft:red_spruce_tall_seat_back"
        );
        for block in &blocks {
            assert_eq!(Family::of(block), Some(Family::SeatBack), "{block}");
            assert_eq!(slots(block), None, "{block}");
            assert_eq!(menu(block), None, "{block}");
        }
        // The block id is never a type item; every type item names its type.
        assert_eq!(
            seat_back_type_of_item("bibliocraft:red_spruce_seat_back"),
            None
        );
        for kind in SeatBackType::ALL {
            let item = seat_back_item_id("red", "spruce", kind);
            assert_eq!(seat_back_type_of_item(&item), Some(kind), "{item}");
            assert_eq!(
                seat_back_item_for("bibliocraft:red_spruce_seat_back", kind),
                Some(item)
            );
        }
    }

    /// `SeatBackBlock.canSurvive`: only a seat below keeps a seat back
    /// (`instanceof SeatBlock`), never a seat back, stone or air.
    #[test]
    fn a_seat_back_survives_on_a_seat_only() {
        for wood in WOOD_TYPES {
            for colour in SEAT_COLOURS {
                let seat = format!("bibliocraft:{colour}_{wood}_seat");
                assert!(seat_back_can_survive(&seat), "{seat}");
            }
        }
        assert!(!seat_back_can_survive("minecraft:stone"));
        assert!(!seat_back_can_survive("minecraft:air"));
        assert!(!seat_back_can_survive("bibliocraft:oak_bookcase"));
        assert!(!seat_back_can_survive("bibliocraft:red_spruce_seat_back"));
    }

    /// `SeatBackBlock.getShape`: the five upstream north box sets, each turned
    /// by the facing as `ShapeUtil.rotate` turns them.
    #[test]
    fn the_seat_back_shape_is_per_type_and_rotates() {
        assert_eq!(
            seat_back_shape(SeatBackType::Small, Facing::North),
            vec![[0.125, 0.0, 0.8125, 0.875, 0.296875, 0.9375]]
        );
        assert_eq!(
            seat_back_shape(SeatBackType::Raised, Facing::North).len(),
            3
        );
        assert_eq!(seat_back_shape(SeatBackType::Flat, Facing::North).len(), 1);
        assert_eq!(seat_back_shape(SeatBackType::Tall, Facing::North).len(), 4);
        assert_eq!(
            seat_back_shape(SeatBackType::Fancy, Facing::North).len(),
            15
        );
        for kind in SeatBackType::ALL {
            let north = seat_back_shape(kind, Facing::North);
            for facing in Facing::ALL {
                assert_eq!(
                    seat_back_shape(kind, facing).len(),
                    north.len(),
                    "{kind:?} {facing:?}"
                );
            }
            // A quarter turn is the north set rotated.
            let east = seat_back_shape(kind, Facing::East);
            let turned: Vec<[f64; 6]> = north
                .iter()
                .map(|&[x1, y1, z1, x2, y2, z2]| [1.0 - z2, y1, x1, 1.0 - z1, y2, x2])
                .collect();
            assert_eq!(east, turned, "{kind:?}");
        }
        // A half turn moves the small back from +z to -z.
        assert_eq!(
            seat_back_shape(SeatBackType::Small, Facing::South),
            vec![[0.125, 0.0, 0.0625, 0.875, 0.296875, 0.1875]]
        );
    }

    use super::{
        CLIPBOARD, CLIPBOARD_MAX_LINES, CLIPBOARD_MAX_PAGES, CheckboxState, ClipboardContent,
        ClipboardPage, clipboard_shape,
    };

    /// The clipboard is one family, with no slots and no menu: its content is
    /// saved data, not a container (`ClipboardBlockEntity` extends BlockEntity).
    #[test]
    fn the_clipboard_is_a_family_with_no_slots_and_no_menu() {
        assert_eq!(Family::of(CLIPBOARD), Some(Family::Clipboard));
        assert!(Family::ALL.contains(&Family::Clipboard));
        assert_eq!(Family::Clipboard.suffix(), "clipboard");
        assert_eq!(slots(CLIPBOARD), None);
        assert_eq!(menu(CLIPBOARD), None);
        // The suffix rule still matches a prefixed name, as for every family.
        let prefixed = Family::of("bibliocraft:oak_clipboard");
        assert_eq!(prefixed, Some(Family::Clipboard));
    }

    /// A checkbox cycles empty -> check -> x -> empty, and each state names
    /// itself round-trip (`CheckboxButton`'s click).
    #[test]
    fn a_checkbox_cycles_through_its_three_states() {
        assert_eq!(CheckboxState::ALL.len(), 3);
        let mut state = CheckboxState::Empty;
        for expected in [CheckboxState::Check, CheckboxState::X, CheckboxState::Empty] {
            state = state.next();
            assert_eq!(state, expected);
        }
        for state in CheckboxState::ALL {
            assert_eq!(CheckboxState::from_id(state.id()), Some(state));
        }
        assert_eq!(CheckboxState::from_id("tick"), None);
    }

    /// A page pads to nine lines and nine checkboxes and bounds its edits to
    /// them (`ClipboardContent.MAX_LINES`); `BCUtil.extend` pads only.
    #[test]
    fn a_clipboard_page_pads_to_nine_lines_and_bounds_its_edits() {
        let page = ClipboardPage::new(vec![CheckboxState::Check], vec!["first".to_owned()]);
        assert_eq!(page.checkboxes.len(), CLIPBOARD_MAX_LINES);
        assert_eq!(page.lines.len(), CLIPBOARD_MAX_LINES);
        assert_eq!(page.checkbox(0), Some(CheckboxState::Check));
        assert_eq!(page.checkbox(1), Some(CheckboxState::Empty));
        assert_eq!(page.line(0), Some("first"));
        assert_eq!(page.line(1), Some(""));
        assert_eq!(page.line(CLIPBOARD_MAX_LINES), None);
        assert_eq!(page.checkbox(CLIPBOARD_MAX_LINES), None);

        let edited = page.with_line(8, "ninth").expect("line 8 exists");
        assert_eq!(edited.line(8), Some("ninth"));
        assert_eq!(page.with_line(CLIPBOARD_MAX_LINES, "no"), None);
        assert_eq!(page.with_checkbox_cycled(CLIPBOARD_MAX_LINES), None);
        let cycled = page.with_checkbox_cycled(0).expect("box 0 cycles");
        assert_eq!(cycled.checkbox(0), Some(CheckboxState::X));
        // A longer saved list is kept as it is, never truncated.
        let long = ClipboardPage::new(
            Vec::new(),
            (0..12).map(|index| format!("line {index}")).collect(),
        );
        assert_eq!(long.lines.len(), 12);
    }

    /// The default content is one empty page, and the page buttons walk the
    /// pages: next makes one at the end while under the cap, prev goes back.
    #[test]
    fn a_clipboard_starts_with_one_empty_page_and_navigates() {
        let content = ClipboardContent::default_content();
        assert_eq!(content.title, "");
        assert_eq!(content.active, 0);
        assert_eq!(content.pages.len(), 1);
        assert_eq!(content.page(), &ClipboardPage::default_page());
        assert!(content.can_have_new_page());

        let second = content.next_page();
        assert_eq!(second.active, 1);
        assert_eq!(second.pages.len(), 2);
        let back = second.prev_page();
        assert_eq!(back.active, 0);
        assert_eq!(back.pages.len(), 2);
        assert_eq!(back.prev_page(), back, "the first page's prev is itself");
        // Middle pages walk one step without making one.
        let at_second = second.prev_page().next_page();
        assert_eq!(at_second.active, 1);
        assert_eq!(at_second.pages.len(), 2);
    }

    /// The page cap is `MAX_PAGES`: at fifty pages the next button makes no
    /// more (`canHaveNewPage` false at the last of fifty).
    #[test]
    fn a_clipboard_keeps_at_most_fifty_pages() {
        let pages = vec![ClipboardPage::default_page(); CLIPBOARD_MAX_PAGES];
        let full = ClipboardContent::new(String::new(), CLIPBOARD_MAX_PAGES - 1, pages);
        assert_eq!(full.pages.len(), CLIPBOARD_MAX_PAGES);
        assert!(!full.can_have_new_page());
        let next = full.next_page();
        assert_eq!(next.pages.len(), CLIPBOARD_MAX_PAGES);
        assert_eq!(next.active, CLIPBOARD_MAX_PAGES - 1);
        // From an earlier page it still walks forward.
        let first = ClipboardContent::new(
            String::new(),
            0,
            vec![ClipboardPage::default_page(); CLIPBOARD_MAX_PAGES],
        );
        assert!(first.can_have_new_page());
        assert_eq!(first.next_page().active, 1);
        // An out-of-range saved active index is clamped, and no pages become one.
        let clamped = ClipboardContent::new(String::new(), 99, vec![]);
        assert_eq!(clamped.active, 0);
        assert_eq!(clamped.pages.len(), 1);
    }

    /// The edits act on the active page only: the title is shared, a line and a
    /// checkbox are the active page's, and the summary reads them back.
    #[test]
    fn a_clipboard_content_edits_the_active_page() {
        let content = ClipboardContent::default_content()
            .set_title("Notes")
            .next_page();
        assert_eq!(content.active, 1);
        let content = content.set_line(0, "hello").expect("line 0 exists");
        let content = content.cycle_checkbox(0).expect("box 0 exists");
        assert_eq!(content.title, "Notes");
        assert_eq!(content.pages[0].line(0), Some(""));
        assert_eq!(content.page().line(0), Some("hello"));
        assert_eq!(content.page().checkbox(0), Some(CheckboxState::Check));
        assert!(content.set_line(CLIPBOARD_MAX_LINES, "no").is_none());
        let summary = content.summary();
        assert!(summary.starts_with("title=Notes active=1 pages=2 filled=1"));
        assert!(summary.ends_with("line0=hello box0=check"));
        let empty = ClipboardContent::default_content();
        let summary = empty.summary();
        assert!(summary.starts_with("title=- active=0 pages=1 filled=0"));
        assert!(summary.ends_with("line0= box0=empty"));
    }

    /// `ClipboardBlock.getShape`: the board and clip exactly, turned a quarter
    /// for every facing step (`EAST_SHAPE = rotate(NORTH_SHAPE, CLOCKWISE_90)`).
    #[test]
    fn the_clipboard_shape_is_the_board_and_clip_rotated() {
        assert_eq!(
            clipboard_shape(Facing::North),
            vec![
                [0.1875, 0.125, 0.9375, 0.8125, 0.8125, 1.0],
                [0.4375, 0.8125, 0.9375, 0.5625, 0.875, 1.0],
            ]
        );
        assert_eq!(
            clipboard_shape(Facing::East),
            vec![
                [0.0, 0.125, 0.1875, 0.0625, 0.8125, 0.8125],
                [0.0, 0.8125, 0.4375, 0.0625, 0.875, 0.5625],
            ]
        );
        assert_eq!(
            clipboard_shape(Facing::South),
            vec![
                [0.1875, 0.125, 0.0, 0.8125, 0.8125, 0.0625],
                [0.4375, 0.8125, 0.0, 0.5625, 0.875, 0.0625],
            ]
        );
        // West is the north set turned the other way, the same boxes as east
        // mirrored: three quarter turns.
        assert_eq!(
            clipboard_shape(Facing::West),
            vec![
                [0.9375, 0.125, 0.1875, 1.0, 0.8125, 0.8125],
                [0.9375, 0.8125, 0.4375, 1.0, 0.875, 0.5625],
            ]
        );
    }

    use super::{
        SLOTTED_BOOK, SLOTTED_BOOK_MENU, SLOTTED_BOOK_SLOTS, slotted_book_slot_accepts,
        slotted_book_view_slot,
    };

    /// The slotted book is an item-held container, not a block: its one slot
    /// lives in the stack's `minecraft:container` component and its menu is the
    /// one `bibliocraft:slotted_book` content menu.
    #[test]
    fn the_slotted_book_is_a_one_slot_item_container_and_menu() {
        assert_eq!(SLOTTED_BOOK, "bibliocraft:slotted_book");
        assert_eq!(SLOTTED_BOOK_SLOTS, 1);
        assert_eq!(SLOTTED_BOOK_MENU, "bibliocraft:slotted_book");
        assert_eq!(slots(SLOTTED_BOOK), None);
        assert_eq!(menu(SLOTTED_BOOK), None);
    }

    /// `SlottedBookMenu.SlottedBookSlot.mayPlace`: the book's own slot refuses
    /// another slotted book and accepts any other stack; `ViewSlot` refuses both
    /// a pickup and a placement on a mirrored slotted book in the inventory.
    #[test]
    fn the_slotted_book_refuses_itself_and_views_other_books_read_only() {
        assert!(!slotted_book_slot_accepts(SLOTTED_BOOK));
        assert!(slotted_book_slot_accepts("minecraft:diamond"));
        assert!(slotted_book_slot_accepts("minecraft:book"));
        assert!(slotted_book_view_slot(true));
        assert!(!slotted_book_view_slot(false));
    }
}
