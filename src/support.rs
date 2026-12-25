//! Game-side glue for Bibliocraft's storage furniture (slice 2).
//!
//! [`crate::runtime`] holds the rules — how many slots a bookcase and a shelf have, what a
//! bookcase's comparator answers. This module is the only place that reads the game and writes it
//! back: the two block entities, their content menus, the bookcase's book-only filter, the
//! comparator reading, and the contents a broken storage block carries on its dropped item.
//!
//! Upstream's `BookcaseBlockEntity` is a 16-slot `BEMenuBlockEntity` accepting
//! `#bibliocraft:bookcase_books`; `ShelfBlockEntity` is a 4-slot one accepting anything. The
//! `[[module]]`/`[[injection]]` plan that used to carry this glue is gone with the SDK format
//! (notes.md, `## Migration to the SDK format`): a hook is a typed method now, and a moment that
//! belongs to one block or block entity is a **Part** attached to its type.

use std::collections::HashMap;
use std::sync::Mutex;

use mod_api::{
    AnalogOutputEvent, BlockClick, BlockDropsEvent, BlockEdit, BlockEntityEvent, BlockEntityPart,
    BlockEntityRef, BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent, BlockPart,
    BlockRun, BlockShapeKind, BlockState, BlockUpdateFlags, CanFitInsideContainerItemsEvent,
    CanSurviveEvent, ClientHost, Command, CommandArgumentValue, ComponentId, Compound,
    CraftingGrid, CraftingRecipeCodec, CraftingRecipeKind, Direction, EnchantPowerBonusEvent, Flow,
    GameRuleValue, Hand, HasAnalogOutputEvent, Host, HostSide, HostTransaction, InteractionResult,
    ItemKey, ItemPart, ItemResource, ItemStack, LevelHost, LevelRef, LevelSide, LevelTickPostEvent,
    LevelTicksHost, LevelWriteHost, LoopContext, MenuContainer, MenuPart, MenuReplace,
    MenuScreenEvent, MenuSlotPickupEvent, MenuSlotPlace, MenuSlotRulesEvent, ModContainer,
    NeighborChangedEvent, NeighbourUpdate, OnBlockPlacedByEvent, PlayLevelSoundAtPositionEvent,
    PlayerContainerCloseEvent, PlayerContainerOpenEvent, PlayerRef, RecipeInput,
    RegisterCommandsEvent, Registrar, RightClickBlockEvent, RunModCommandEvent, Screen,
    ScreenEvent, ServerHost, SoundSource, StateForPlacementEvent, StatefulBlockEntityEvent, Tag,
    Text, TickBlockEvent, UpdateShapeEvent, UseItemEvent,
};

use crate::runtime::model::Facing;
use crate::runtime::{
    BOOKCASE_BOOKS, BOOKCASE_SLOTS, COOKIE_JAR_COOKIES, COOKIE_JAR_SLOTS, DESK_BELL,
    DESK_BELL_SOUND, DISC_RACK_DISCS, DISC_RACK_SLOTS, DISPLAY_CASE_SLOTS, DisplayCaseAction,
    Family, LampType, POTION_SHELF_POTIONS, POTION_SHELF_SLOTS, REDSTONE_BOOK, SHELF_SLOTS,
    TYPEWRITER_INPUT, TYPEWRITER_MAX_LINE_LENGTH, TYPEWRITER_MAX_LINES, TYPEWRITER_OUTPUT,
    TYPEWRITER_PAGE, TYPEWRITER_PAPER, TYPEWRITER_SLOTS, WALL_DISC_RACK, bell_rings_on_neighbor,
    bell_rings_on_use, capacity_one_swap, cookie_jar_menu, cookie_jar_signal, disc_rack_access,
    disc_rack_placement_facing, disc_rack_slot, display_case_access, display_case_ids,
    display_case_use, enchant_power, lamp_ids, lamp_next_lit, lamp_tick_delay, lantern_ids,
    lantern_relit, lantern_use, menu, potion_shelf_access, potion_shelf_ids, potion_shelf_slot,
    signal, slots, table_state, typewriter_clone_copies, typewriter_inserts,
    typewriter_page_complete, typewriter_paper_state, wall_disc_rack_slot, wall_display_case_ids,
};

use crate::runtime::{
    CLIPBOARD, CLIPBOARD_MAX_LINES, CheckboxState, ClipboardContent, ClipboardPage,
};
use crate::runtime::{
    CLOCK_REDSTONE_TICKS, ClockKind, FANCY_ARMOR_STAND_SLOTS, GRANDFATHER_CLOCK, clock_block_ids,
    clock_hands_rotation, clock_hour_of_day, clock_minute_of_hour, clock_minute_rotation,
    clock_pendulum_rotation, clock_powered_signal, clock_redstone_pulse, clock_tick_sound,
    clock_trigger_effects, fancy_armor_stand_accepts, fancy_armor_stand_access,
    fancy_armor_stand_can_place, fancy_armor_stand_ids, fancy_armor_stand_lower_pos,
    fancy_armor_stand_slot, grandfather_can_place,
};
use crate::runtime::{DINNER_PLATE_SLOTS, DinnerPlateUse, dinner_plate_bite, dinner_plate_use};
use crate::runtime::{
    FANCY_CRAFTER_GRID, FANCY_CRAFTER_MENU, FANCY_CRAFTER_RESULT, FANCY_CRAFTER_SIZE,
    FANCY_CRAFTER_SLOTS, FANCY_CRAFTER_STORAGE, fancy_crafter_consumption, fancy_crafter_crafts,
    fancy_crafter_face_inputs, fancy_crafter_ids, fancy_crafter_signal,
};
use crate::runtime::{
    FANCY_SIGN_LINES, FANCY_SIGN_WAX, FancySignSide, fancy_sign_flips, fancy_sign_hanging,
    fancy_sign_ids, fancy_sign_lines, fancy_sign_side, fancy_sign_wall, fancy_sign_wall_facing,
    fancy_sign_wax, fancy_sign_write, wall_fancy_sign_ids,
};
use crate::runtime::{
    SLOTTED_BOOK, SLOTTED_BOOK_MENU, SLOTTED_BOOK_SLOTS, slotted_book_slot_accepts,
    slotted_book_view_slot,
};
use crate::runtime::{SWORD_PEDESTAL_SLOTS, SWORD_PEDESTAL_SWORDS};
use crate::runtime::{
    SeatBackType, seat_back_block_ids, seat_back_can_survive, seat_back_item_for,
    seat_back_item_ids, seat_back_type_of_item,
};
use crate::runtime::{TOOL_RACK_SLOTS, TOOL_RACK_TOOLS};
use crate::runtime::{sword_pedestal_access, sword_pedestal_signal};
use crate::runtime::{tool_rack_access, tool_rack_ids, tool_rack_slot};

/// The bookcase's block-entity type, in this mod's namespace (`BCBlockEntities.BOOKCASE`).
const BOOKCASE_TYPE: &str = "bookcase";
/// The shelf's block-entity type (`BCBlockEntities.SHELF`).
const SHELF_TYPE: &str = "shelf";
/// The bookcase blocks the one type covers: every wood type (`BCBlocks.BOOKCASE`).
const BOOKCASE_BLOCKS: &[&str] = &[
    "bibliocraft:oak_bookcase",
    "bibliocraft:spruce_bookcase",
    "bibliocraft:birch_bookcase",
    "bibliocraft:jungle_bookcase",
    "bibliocraft:acacia_bookcase",
    "bibliocraft:dark_oak_bookcase",
    "bibliocraft:crimson_bookcase",
    "bibliocraft:warped_bookcase",
    "bibliocraft:mangrove_bookcase",
    "bibliocraft:bamboo_bookcase",
    "bibliocraft:cherry_bookcase",
    "bibliocraft:pale_oak_bookcase",
];
/// The shelf blocks the one type covers (`BCBlocks.SHELF`).
const SHELF_BLOCKS: &[&str] = &[
    "bibliocraft:oak_shelf",
    "bibliocraft:spruce_shelf",
    "bibliocraft:birch_shelf",
    "bibliocraft:jungle_shelf",
    "bibliocraft:acacia_shelf",
    "bibliocraft:dark_oak_shelf",
    "bibliocraft:crimson_shelf",
    "bibliocraft:warped_shelf",
    "bibliocraft:mangrove_shelf",
    "bibliocraft:bamboo_shelf",
    "bibliocraft:cherry_shelf",
    "bibliocraft:pale_oak_shelf",
];
/// The table's block-entity type (`BCBlockEntities.TABLE`), and its blocks.
const TABLE_TYPE: &str = "table";
/// The display case's block-entity type (`BCBlockEntities.DISPLAY_CASE`): one type
/// covers the floor and the wall form of every wood type and colour.
const DISPLAY_CASE_TYPE: &str = "display_case";
/// The potion shelf's block-entity type (`BCBlockEntities.POTION_SHELF`): one
/// type covers every wood type.
const POTION_SHELF_TYPE: &str = "potion_shelf";
const TOOL_RACK_TYPE: &str = "tool_rack";
/// The fancy sign's block-entity type (`BCBlockEntities.FANCY_SIGN`): one type
/// covers the floor and the wall form of every wood type.
const FANCY_SIGN_TYPE: &str = "fancy_sign";
/// The fancy crafter's block-entity type (`BCBlockEntities.FANCY_CRAFTER`): one
/// type covers every wood type.
const FANCY_CRAFTER_TYPE: &str = "fancy_crafter";
/// The crafting recipe type the fancy crafter matches its grid against
/// (`RecipeType.CRAFTING`).
const CRAFTING_RECIPE_TYPE: &str = "minecraft:crafting";
/// The sound a successful craft plays (`SoundEvents.CRAFTER_CRAFT`).
const CRAFTER_CRAFT_SOUND: &str = "minecraft:block.crafter.craft";
/// The cookie jar's block-entity type (`BCBlockEntities.COOKIE_JAR`).
const COOKIE_JAR_TYPE: &str = "cookie_jar";
/// The cookie jar blocks the one type covers (`BCBlocks.COOKIE_JAR`).
const COOKIE_JAR_BLOCKS: &[&str] = &["bibliocraft:cookie_jar"];
/// The disc rack's block-entity type (`BCBlockEntities.DISC_RACK`): one type
/// covers the floor block and the wall form.
const DISC_RACK_TYPE: &str = "disc_rack";
/// The disc rack blocks the one type covers (`BCBlocks.DISC_RACK`/`WALL_DISC_RACK`).
const DISC_RACK_BLOCKS: &[&str] = &["bibliocraft:disc_rack", "bibliocraft:wall_disc_rack"];
/// The dinner plate's block-entity type (`BCBlockEntities.DINNER_PLATE`).
const DINNER_PLATE_TYPE: &str = "dinner_plate";
/// The dinner plate blocks the one type covers (`BCBlocks.DINNER_PLATE`).
const DINNER_PLATE_BLOCKS: &[&str] = &["bibliocraft:dinner_plate"];
/// The sword pedestal's block-entity type (`BCBlockEntities.SWORD_PEDESTAL`).
const SWORD_PEDESTAL_TYPE: &str = "sword_pedestal";
/// The sword pedestal blocks the one type covers (`BCBlocks.SWORD_PEDESTAL`).
const SWORD_PEDESTAL_BLOCKS: &[&str] = &["bibliocraft:sword_pedestal"];
/// The typewriter's block-entity type (`BCBlockEntities.TYPEWRITER`): one type
/// covers the clear block and all sixteen colours.
const TYPEWRITER_TYPE: &str = "typewriter";
/// The typewriter blocks the one type covers (`BCBlocks.CLEAR_TYPEWRITER` +
/// `BCBlocks.TYPEWRITER`).
const TYPEWRITER_BLOCKS: &[&str] = &[
    "bibliocraft:typewriter",
    "bibliocraft:white_typewriter",
    "bibliocraft:orange_typewriter",
    "bibliocraft:magenta_typewriter",
    "bibliocraft:light_blue_typewriter",
    "bibliocraft:yellow_typewriter",
    "bibliocraft:lime_typewriter",
    "bibliocraft:pink_typewriter",
    "bibliocraft:gray_typewriter",
    "bibliocraft:light_gray_typewriter",
    "bibliocraft:cyan_typewriter",
    "bibliocraft:purple_typewriter",
    "bibliocraft:blue_typewriter",
    "bibliocraft:brown_typewriter",
    "bibliocraft:green_typewriter",
    "bibliocraft:red_typewriter",
    "bibliocraft:black_typewriter",
];
/// The typewriter sounds (`BCSoundEvents`): the typing key, the page chime,
/// paper going in and the page being taken.
const TYPEWRITER_TYPING_SOUND: &str = "bibliocraft:typewriter_type";
const TYPEWRITER_CHIME_SOUND: &str = "bibliocraft:typewriter_chime";
const TYPEWRITER_ADD_PAPER_SOUND: &str = "bibliocraft:typewriter_add_paper";
const TYPEWRITER_TAKE_PAGE_SOUND: &str = "bibliocraft:typewriter_take_page";
/// The label's block-entity type (`BCBlockEntities.LABEL`): one type covers
/// every wood type.
const LABEL_TYPE: &str = "label";
/// The label blocks the one type covers (`BCBlocks.LABEL`).
const LABEL_BLOCKS: &[&str] = &[
    "bibliocraft:oak_label",
    "bibliocraft:spruce_label",
    "bibliocraft:birch_label",
    "bibliocraft:jungle_label",
    "bibliocraft:acacia_label",
    "bibliocraft:dark_oak_label",
    "bibliocraft:crimson_label",
    "bibliocraft:warped_label",
    "bibliocraft:mangrove_label",
    "bibliocraft:bamboo_label",
    "bibliocraft:cherry_label",
    "bibliocraft:pale_oak_label",
];
/// The fancy armour stand's block-entity type (`BCBlockEntities.FANCY_ARMOR_STAND`):
/// one type covers every wood type and the iron stand.
const FANCY_ARMOR_STAND_TYPE: &str = "fancy_armor_stand";
/// The clipboard's block-entity type (`BCBlockEntities.CLIPBOARD`).
const CLIPBOARD_TYPE: &str = "clipboard";
/// The key a clipboard's content saves under in the block entity's compound
/// (`ClipboardBlockEntity.CONTENT_KEY`).
const CLIPBOARD_CONTENT_KEY: &str = "clipboard_content";
/// The key the content rides under in an item's `minecraft:custom_data`
/// (upstream's `BCDataComponents.CLIPBOARD_CONTENT` id; a mod's own component
/// type cannot be registered at this pin, so the compound rides vanilla's
/// `custom_data`, as the typewriter page does).
const CLIPBOARD_CONTENT_DATA: &str = "bibliocraft:clipboard_content";
/// The key the page travels under in the item's `minecraft:custom_data`, and in
/// the block entity's saved compound (upstream's is the `TypewriterPage` data
/// component and the `page` NBT field; a mod's own component cannot be
/// registered at this pin, so the same compound rides vanilla `custom_data`).
const TYPEWRITER_PAGE_KEY: &str = "page";
const TYPEWRITER_PAGE_DATA: &str = "bibliocraft:typewriter_page";
/// The stack cap of the typewriter's input: its tag holds paper only, whose
/// vanilla `minecraft:max_stack_size` is 64.
const TYPEWRITER_PAPER_MAX_STACK: u32 = 64;
/// The display case's open/close sounds (`BCSoundEvents.DISPLAY_CASE_OPEN`/`_CLOSE`).
const DISPLAY_CASE_OPEN_SOUND: &str = "bibliocraft:display_case_open";
const DISPLAY_CASE_CLOSE_SOUND: &str = "bibliocraft:display_case_close";
const TABLE_BLOCKS: &[&str] = &[
    "bibliocraft:oak_table",
    "bibliocraft:spruce_table",
    "bibliocraft:birch_table",
    "bibliocraft:jungle_table",
    "bibliocraft:acacia_table",
    "bibliocraft:dark_oak_table",
    "bibliocraft:crimson_table",
    "bibliocraft:warped_table",
    "bibliocraft:mangrove_table",
    "bibliocraft:bamboo_table",
    "bibliocraft:cherry_table",
    "bibliocraft:pale_oak_table",
];
/// The table's slots (`TableBlockEntity`: `super(…, 2, …)`): 0 the displayed
/// item, 1 the cloth. Slot 1 takes wool carpets only (upstream `isValid`).
const TABLE_SLOTS: usize = 2;
const TABLE_CLOTH_SLOT: usize = 1;
/// The vanilla tag whose items a table's cloth slot takes.
const WOOL_CARPETS: &str = "minecraft:wool_carpets";
/// The item whose use relights a fancy lantern (`ItemAbilities.FIRESTARTER_LIGHT`).
const FLINT_AND_STEEL: &str = "minecraft:flint_and_steel";
/// The sound a fancy lantern plays when it is extinguished (`SoundEvents.CANDLE_EXTINGUISH`).
const CANDLE_EXTINGUISH: &str = "minecraft:block.candle.extinguish";
/// How many level ticks a comparator reading is kept without its bookcase ticking (10 s).
const SIGNAL_LIFETIME: u64 = 200;
/// The upstream panels: 176 x 166, the player's inventory under the rows at y 84.
const PANEL_WIDTH: f32 = 176.0;
const PANEL_HEIGHT: f32 = 166.0;
const INVENTORY_X: f32 = 8.0;
const INVENTORY_Y: f32 = 84.0;

/// The glue's per-session state: the comparator answers a block entity's tick last read.
///
/// `analog_output` is asked with a level host only, which cannot read a block entity, so the answer
/// is computed in the tick (which is given the slots) and read back here. Functional Storage's
/// drawer does the same at this pin.
#[derive(Default)]
pub struct Core {
    /// The last answer of each bookcase, by `(dimension, pos)`, and the tick it was read at.
    signal: HashMap<(String, [i32; 3]), Signal>,
    /// The last enchanting-table bonus of each bookcase, by `(dimension, pos)`, and the tick
    /// it was read at. `enchant_power_bonus` is asked with a read-only host that cannot read
    /// a block entity, so the tick computes it from the slots, as it does the comparator.
    enchant: HashMap<(String, [i32; 3]), EnchantReading>,
    /// `(level, pos)` whose answer changed and whose neighbours must read it again.
    output: Vec<(LevelRef, [i32; 3])>,
    /// How many desk-bell rings the server has played this session, as the
    /// `play_level_sound_at_position` sensor counted them (slice 3's readout).
    bell_rings: u64,
    /// Where the last counted desk-bell ring played, by block position.
    bell_last: Option<[i32; 3]>,
    /// How many clock chimes, ticks and tocks the server has played this
    /// session, as the same sensor counted them (the clock readout).
    clock_chimes: u64,
    clock_ticks: u64,
    clock_tocks: u64,
    /// The typewriter sounds the server has played this session, counted the
    /// same way (`typewriter_type`, `typewriter_chime`, `typewriter_add_paper`,
    /// `typewriter_take_page`).
    typewriter_types: u64,
    typewriter_chimes: u64,
    typewriter_papers: u64,
    typewriter_takes: u64,
    /// How many players have each cookie jar's menu open, by `(dimension, pos)`:
    /// upstream's `ContainerOpenersCounter` keeps the jar's `open` state true
    /// exactly while this is non-zero.
    openers: HashMap<(String, [i32; 3]), usize>,
    /// The last light a label's stored blocks summed to, by `(dimension, pos)`:
    /// `light_emission` is asked with a read-only host that cannot read a block
    /// entity, so the tick computes it from the slots first, as the bookcase's
    /// comparator answer is.
    label_light: HashMap<(String, [i32; 3]), u8>,
    /// `(level, pos)` whose light answer changed and whose cell must be checked
    /// again (`LevelLightEngine.checkBlock`) after the tick pass: a block
    /// entity's own tick writes are reverted, so the check is made from
    /// `level_tick_post`, as the comparator's neighbour update is.
    light_output: Vec<(LevelRef, [i32; 3])>,
    /// The last level tick, which ages the readings.
    tick: u64,
}

/// One bookcase's last comparator answer.
#[derive(Clone, Copy)]
struct Signal {
    value: i32,
    seen: u64,
}

/// One bookcase's last enchanting-table bonus.
#[derive(Clone, Copy)]
struct EnchantReading {
    value: f32,
    seen: u64,
}

static STATE: Mutex<Option<Core>> = Mutex::new(None);

/// The shared state; a poisoned lock is fatal, never silently recovered.
fn core() -> std::sync::MutexGuard<'static, Option<Core>> {
    STATE
        .lock()
        .expect("the bibliocraft storage state lock is never held across a panic")
}

// ---------------------------------------------------------------------------
// Declarations
// ---------------------------------------------------------------------------

/// Declare the block entities, the Part that answers their moments, and the container each
/// block opens: every face reaches every slot (a hopper may both fill and empty), and the block's
/// use opens the content menu the carried `menu/` files declare. Every wood type of a family
/// shares one block-entity type and one menu.
pub fn declare(r: &mut dyn Registrar) {
    let kind = r
        .block_entity_type(BOOKCASE_TYPE)
        .blocks(BOOKCASE_BLOCKS)
        .build();
    r.block_entity_part(&kind, BookcasePart)
        .expect("the bookcase Part attaches to the type this mod just declared");
    for &block in BOOKCASE_BLOCKS {
        let key = r.block_key(block);
        r.block_container(&key, container_of(block));
    }

    let kind = r.block_entity_type(SHELF_TYPE).blocks(SHELF_BLOCKS).build();
    r.block_entity_part(&kind, ShelfPart)
        .expect("the shelf Part attaches to the type this mod just declared");
    for &block in SHELF_BLOCKS {
        let key = r.block_key(block);
        r.block_container(&key, container_of(block));
    }

    // The desk bell has no block entity: its Part answers the block's own
    // moments (a neighbour change from a powered block below, then the tick).
    let bell = r.block_key(DESK_BELL);
    r.block_part(bell, DeskBellPart);

    // The table: a two-slot block entity (display slot, cloth slot) whose
    // Part also recomputes its connection type from table neighbours.
    let kind = r.block_entity_type(TABLE_TYPE).blocks(TABLE_BLOCKS).build();
    r.block_entity_part(&kind, TablePart)
        .expect("the table Part attaches to the type this mod just declared");
    for &block in TABLE_BLOCKS {
        let key = r.block_key(block);
        r.block_container(&key, table_container());
    }

    // The fancy lamps: one block Part per lamp (2 metals x (clear + 16
    // colours)), answering the mounting type at placement and the lit state
    // on redstone changes (`BCBlocks.FANCY_GOLD_LAMP`/`FANCY_IRON_LAMP`).
    for block in lamp_ids() {
        let key = r.block_key(&block);
        r.block_part(key, LampPart);
    }

    // The fancy lanterns: one block Part per lantern (2 metals x (clear + 16
    // colours)), answering the mounting type at placement; its lit state is
    // the use click's, not redstone's (`FancyLanternBlock`).
    for block in lantern_ids() {
        let key = r.block_key(&block);
        r.block_part(key, LanternPart);
    }

    // The display cases: one block-entity type for the floor and the wall form
    // of every wood type and colour (`BCBlockEntities.DISPLAY_CASE` merges both
    // holders), a one-slot container on every face, and the Part that sizes it.
    let display_blocks: Vec<String> = display_case_ids().chain(wall_display_case_ids()).collect();
    let display_refs: Vec<&str> = display_blocks.iter().map(String::as_str).collect();
    let kind = r
        .block_entity_type(DISPLAY_CASE_TYPE)
        .blocks(&display_refs)
        .build();
    r.block_entity_part(&kind, DisplayCasePart)
        .expect("the display case Part attaches to the type this mod just declared");
    for block in &display_blocks {
        let key = r.block_key(block);
        r.block_container(&key, display_case_container());
    }

    // The potion shelves: one block-entity type for every wood type
    // (`BCBlockEntities.POTION_SHELF`), a 12-slot potion-only container on
    // every face, and the menu a click opens.
    let potion_blocks: Vec<String> = potion_shelf_ids().collect();
    let potion_refs: Vec<&str> = potion_blocks.iter().map(String::as_str).collect();
    let kind = r
        .block_entity_type(POTION_SHELF_TYPE)
        .blocks(&potion_refs)
        .build();
    r.block_entity_part(&kind, PotionShelfPart)
        .expect("the potion shelf Part attaches to the type this mod just declared");
    for block in &potion_blocks {
        let key = r.block_key(block);
        r.block_container(&key, container_of(block));
    }

    // The tool racks: one block-entity type for every wood type
    // (`BCBlockEntities.TOOL_RACK`), a four-slot tool-only container on every
    // face, and the menu a click opens (`ToolRackMenu`).
    let tool_blocks: Vec<String> = tool_rack_ids().collect();
    let tool_refs: Vec<&str> = tool_blocks.iter().map(String::as_str).collect();
    let kind = r
        .block_entity_type(TOOL_RACK_TYPE)
        .blocks(&tool_refs)
        .build();
    r.block_entity_part(&kind, ToolRackPart)
        .expect("the tool rack Part attaches to the type this mod just declared");
    for block in &tool_blocks {
        let key = r.block_key(block);
        r.block_container(&key, container_of(block));
    }

    // The fancy signs: one block-entity type over the floor and the wall form
    // of every wood type (`BCBlockEntities.FANCY_SIGN` merges both holders),
    // holding the two faces' sixteen lines as saved data (no container: the
    // lines are not slots), and the Part that places the form and answers the
    // click.
    let sign_blocks: Vec<String> = fancy_sign_ids().chain(wall_fancy_sign_ids()).collect();
    let sign_refs: Vec<&str> = sign_blocks.iter().map(String::as_str).collect();
    let kind = r
        .block_entity_type(FANCY_SIGN_TYPE)
        .blocks(&sign_refs)
        .build();
    r.block_entity_part(&kind, FancySignPart)
        .expect("the fancy sign Part attaches to the type this mod just declared");

    // The cookie jar: one block-entity type (`BCBlockEntities.COOKIE_JAR`),
    // an 8-slot cookie-only container on every face, and the menu its use
    // opens.
    let kind = r
        .block_entity_type(COOKIE_JAR_TYPE)
        .blocks(COOKIE_JAR_BLOCKS)
        .build();
    r.block_entity_part(&kind, CookieJarPart)
        .expect("the cookie jar Part attaches to the type this mod just declared");
    for &block in COOKIE_JAR_BLOCKS {
        let key = r.block_key(block);
        r.block_container(&key, container_of(block));
    }

    // The disc rack: one block-entity type over the floor block and its wall
    // form (`BCBlockEntities.DISC_RACK`), a nine-slot disc-only container on
    // every face, and the menu its use opens.
    let kind = r
        .block_entity_type(DISC_RACK_TYPE)
        .blocks(DISC_RACK_BLOCKS)
        .build();
    r.block_entity_part(&kind, DiscRackPart)
        .expect("the disc rack Part attaches to the type this mod just declared");
    for &block in DISC_RACK_BLOCKS {
        let key = r.block_key(block);
        r.block_container(&key, container_of(block));
    }

    // The dinner plate: one block-entity type (`BCBlockEntities.DINNER_PLATE`),
    // a one-slot food-only container on every face (no menu: its click is the
    // interface), and the Part that sizes it.
    let kind = r
        .block_entity_type(DINNER_PLATE_TYPE)
        .blocks(DINNER_PLATE_BLOCKS)
        .build();
    r.block_entity_part(&kind, DinnerPlatePart)
        .expect("the dinner plate Part attaches to the type this mod just declared");
    for &block in DINNER_PLATE_BLOCKS {
        let key = r.block_key(block);
        r.block_container(&key, one_slot_container());
    }

    // The sword pedestal: one block-entity type (`BCBlockEntities.SWORD_PEDESTAL`),
    // a one-slot sword-only container on every face (no menu: the click is the
    // interface), and the Part that sizes it and notes its comparator answer.
    let kind = r
        .block_entity_type(SWORD_PEDESTAL_TYPE)
        .blocks(SWORD_PEDESTAL_BLOCKS)
        .build();
    r.block_entity_part(&kind, SwordPedestalPart)
        .expect("the sword pedestal Part attaches to the type this mod just declared");
    for &block in SWORD_PEDESTAL_BLOCKS {
        let key = r.block_key(block);
        r.block_container(&key, one_slot_container());
    }

    // The clock family: one block-entity type over every fancy, wall and
    // grandfather clock (`BCBlockEntities.CLOCK` merges all three holders).
    // Only the grandfather's upper half carries it (`stateful_block_entity`),
    // and the Part runs the time, the triggers and the ticking sound.
    let clock_blocks: Vec<String> = clock_block_ids().collect();
    let clock_refs: Vec<&str> = clock_blocks.iter().map(String::as_str).collect();
    let kind = r.block_entity_type(CLOCK_TYPE).blocks(&clock_refs).build();
    r.block_entity_part(&kind, ClockPart)
        .expect("the clock Part attaches to the type this mod just declared");
    // The grandfather clock's item is a `DoubleHighBlockItem`: its placement
    // writes the upper half above the lower one.
    let item = r.item_key(GRANDFATHER_CLOCK);
    r.item_part(item, GrandfatherClockItemPart);

    // The typewriters: one block-entity type over the clear block and every
    // colour (`BCBlockEntities.TYPEWRITER`), the Part that keeps the paper input
    // and the page output legal, and the container whose down face is the
    // output and every other face the input.
    let kind = r
        .block_entity_type(TYPEWRITER_TYPE)
        .blocks(TYPEWRITER_BLOCKS)
        .build();
    r.block_entity_part(&kind, TypewriterPart)
        .expect("the typewriter Part attaches to the type this mod just declared");
    for &block in TYPEWRITER_BLOCKS {
        let key = r.block_key(block);
        r.block_container(&key, typewriter_container());
    }
    // The page-cloning recipe (`TypewriterPageCloningRecipe`): a custom
    // crafting kind in this mod's namespace, matching one written page plus
    // paper and assembling one copy per paper stack.
    let page = r.item_key(TYPEWRITER_PAGE);
    let paper = r.item_key("minecraft:paper");
    r.register_crafting_recipe_serializer(
        "typewriter_page_cloning",
        TypewriterPageCloning { page, paper },
    );

    // The printing tables: their own recipe type and raw serializer, the block
    // entity over both blocks, the 11-slot menu (`src/printing.rs`).
    crate::printing::declare(r);

    // The labels: one block-entity type over every wood type
    // (`BCBlockEntities.LABEL`), a three-slot container on every face with the
    // menu a sneak click opens, and the Part that forwards a plain click and
    // answers the light of the stored blocks.
    let kind = r.block_entity_type(LABEL_TYPE).blocks(LABEL_BLOCKS).build();
    r.block_entity_part(&kind, LabelPart)
        .expect("the label Part attaches to the type this mod just declared");
    for &block in LABEL_BLOCKS {
        let key = r.block_key(block);
        r.block_container(&key, container_of(block));
    }

    // The fancy armour stands: one block-entity type over every wood type and
    // the iron stand (`BCBlockEntities.FANCY_ARMOR_STAND` merges both holders),
    // a four-slot equipment container on every face with its menu, the
    // two-block Part, and the item that writes the upper half on placement.
    let stand_blocks: Vec<String> = fancy_armor_stand_ids().collect();
    let stand_refs: Vec<&str> = stand_blocks.iter().map(String::as_str).collect();
    let kind = r
        .block_entity_type(FANCY_ARMOR_STAND_TYPE)
        .blocks(&stand_refs)
        .build();
    r.block_entity_part(&kind, FancyArmorStandPart)
        .expect("the fancy armour stand Part attaches to the type this mod just declared");
    for block in &stand_blocks {
        let key = r.block_key(block);
        r.block_container(&key, container_of(block));
        let item = r.item_key(block);
        r.item_part(item, FancyArmorStandItemPart);
    }

    // The fancy crafters: one block-entity type over every wood type
    // (`BCBlockEntities.FANCY_CRAFTER`), the 3 x 3 grid with its result and the
    // eight storage slots behind one menu (`FancyCrafterMenu`), and the Part
    // that binds the powered state, answers the comparator and crafts.
    let crafter_blocks: Vec<String> = fancy_crafter_ids().collect();
    let crafter_refs: Vec<&str> = crafter_blocks.iter().map(String::as_str).collect();
    let kind = r
        .block_entity_type(FANCY_CRAFTER_TYPE)
        .blocks(&crafter_refs)
        .build();
    r.block_entity_part(&kind, FancyCrafterPart)
        .expect("the fancy crafter Part attaches to the type this mod just declared");
    for block in &crafter_blocks {
        let key = r.block_key(block);
        r.block_container(&key, fancy_crafter_container());
        let item = r.item_key(block);
        r.item_part(item, FancyCrafterItemPart);
    }

    // The seat backs: one block Part over all 12 x 16 blocks (the seat-only
    // survival, the facing and the type item pick-block gives) and one item
    // Part over the five type items of each (the type the placement writes).
    for block in seat_back_block_ids() {
        let key = r.block_key(&block);
        r.block_part(key, SeatBackPart);
    }
    for item in seat_back_item_ids() {
        let key = r.item_key(&item);
        r.item_part(key, SeatBackItemPart);
    }

    // The clipboard: one block-entity type (`BCBlockEntities.CLIPBOARD`) over
    // its facing block, holding the pages as saved data - no container and no
    // menu (ClipboardBlockEntity extends BlockEntity; the editor is a client
    // screen, replaced here by /bibliocraft clipboard) - and the item Part that
    // copies the item's content into the placed block.
    let kind = r
        .block_entity_type(CLIPBOARD_TYPE)
        .blocks(&[CLIPBOARD])
        .build();
    r.block_entity_part(&kind, ClipboardPart)
        .expect("the clipboard Part attaches to the type this mod just declared");
    let item = r.item_key(CLIPBOARD);
    r.item_part(item, ClipboardItemPart);

    // The slotted book: an item-held one-slot container (`SlottedBookContainer`)
    // whose contents live in the stack's `minecraft:container` component, and
    // the blockless menu its use opens (`SlottedBookMenu`/`SlottedBookScreen`).
    let book = r.item_key(SLOTTED_BOOK);
    let _ = SLOTTED_BOOK_KEY.set(book);
    r.item_container(&book, |_: &dyn Host| u32::try_from(SLOTTED_BOOK_SLOTS).ok());
    r.item_part(book, SlottedBookItemPart);
    r.menu_part(SLOTTED_BOOK_MENU, SlottedBookMenuPart);
}

/// `block`'s container: the slots and the menu `runtime` declares for it, reachable and both
/// fillable and emptyable from every face.
fn container_of(block: &str) -> ModContainer {
    let slots = slots(block).expect("a storage block declares its slots in runtime.rs");
    let menu = menu(block).expect("a storage block declares its menu in runtime.rs");
    container(slots, menu)
}

/// The table's container: two slots reachable from every face, with no menu —
/// upstream swaps its contents by click, never by screen.
fn table_container() -> ModContainer {
    let all: Vec<usize> = (0..TABLE_SLOTS).collect();
    ModContainer {
        slots: TABLE_SLOTS,
        faces: std::array::from_fn(|_| all.clone()),
        inputs: all.clone(),
        outputs: all,
        menu: None,
    }
}

/// The fancy crafter's container: eighteen slots behind its menu, with the
/// down face on the output side and every other face reaching the inputs
/// (`FancyCrafterBlockEntity.getItemCapability`: down answers the output
/// handler, which upstream leaves empty; every other side answers the inputs,
/// the result slot excluded).
fn fancy_crafter_container() -> ModContainer {
    let inputs: Vec<usize> = (0..FANCY_CRAFTER_SLOTS)
        .filter(|&slot| slot != FANCY_CRAFTER_RESULT)
        .collect();
    // Faces are by `Direction` number: down, up, north, south, west, east.
    const FACES: [&str; 6] = ["down", "up", "north", "south", "west", "east"];
    let faces = std::array::from_fn(|face| {
        if fancy_crafter_face_inputs(FACES[face]) {
            inputs.clone()
        } else {
            Vec::new()
        }
    });
    // `..Default::default()` keeps a field a later game build adds from breaking this literal.
    #[expect(
        clippy::needless_update,
        reason = "the update is for a field a later game build may add"
    )]
    ModContainer {
        slots: FANCY_CRAFTER_SLOTS,
        faces,
        inputs: inputs.clone(),
        outputs: Vec::new(),
        menu: Some(FANCY_CRAFTER_MENU.to_owned()),
        ..ModContainer::default()
    }
}

/// One container of `slots` slots, every face reaching all of them, with the content menu
/// `menu` the block opens.
fn container(slots: usize, menu: &str) -> ModContainer {
    let all: Vec<usize> = (0..slots).collect();
    // `..Default::default()` keeps a field a later game build adds from breaking this literal.
    #[expect(
        clippy::needless_update,
        reason = "the update is for a field a later game build may add"
    )]
    ModContainer {
        slots,
        faces: std::array::from_fn(|_| all.clone()),
        inputs: all.clone(),
        outputs: all,
        menu: Some(menu.to_owned()),
        ..ModContainer::default()
    }
}

/// The display case's container: its one display slot, reachable from every face
/// (`BCBlockEntity.getItemCapability` answers on any side), and no menu - upstream
/// swaps the slot by click, never by screen.
fn display_case_container() -> ModContainer {
    let all = vec![0usize];
    // `..Default::default()` keeps a field a later game build adds from breaking this literal.
    #[expect(
        clippy::needless_update,
        reason = "the update is for a field a later game build may add"
    )]
    ModContainer {
        slots: DISPLAY_CASE_SLOTS,
        faces: std::array::from_fn(|_| all.clone()),
        inputs: all.clone(),
        outputs: all,
        menu: None,
        ..ModContainer::default()
    }
}

/// A one-slot container, reachable from every face, with no menu: the dinner
/// plate and the sword pedestal swap their slot by click, never by screen
/// (`DinnerPlateBlock.useItemOn`, `BCFacingInteractibleBlock.useItemOn`).
fn one_slot_container() -> ModContainer {
    let all = vec![0usize];
    // `..Default::default()` keeps a field a later game build adds from breaking this literal.
    #[expect(
        clippy::needless_update,
        reason = "the update is for a field a later game build may add"
    )]
    ModContainer {
        slots: 1,
        faces: std::array::from_fn(|_| all.clone()),
        inputs: all.clone(),
        outputs: all,
        menu: None,
        ..ModContainer::default()
    }
}

/// The typewriter's container: two slots with a per-face capability
/// (`TypewriterBlockEntity.getItemCapability` hands the output to a hopper
/// below and the paper input to every other side), and no menu - its screen is
/// client-only and replaced by `/bibliocraft typewriter`.
fn typewriter_container() -> ModContainer {
    // Faces are by `Direction` number: down, up, north, south, west, east.
    let faces = std::array::from_fn(|face| {
        if face == 0 {
            vec![TYPEWRITER_OUTPUT]
        } else {
            vec![TYPEWRITER_INPUT]
        }
    });
    // `..Default::default()` keeps a field a later game build adds from breaking this literal.
    #[expect(
        clippy::needless_update,
        reason = "the update is for a field a later game build may add"
    )]
    ModContainer {
        slots: TYPEWRITER_SLOTS,
        faces,
        inputs: vec![TYPEWRITER_INPUT],
        outputs: vec![TYPEWRITER_OUTPUT],
        menu: None,
        ..ModContainer::default()
    }
}

// ---------------------------------------------------------------------------
// The Parts
// ---------------------------------------------------------------------------

/// The bookcase's block half: a comparator reads the redstone book it holds.
pub struct BookcasePart;

/// The shelf's block half: a plain container, so no block moment of its own.
pub struct ShelfPart;

#[mod_api::horizon_part]
impl BlockPart for BookcasePart {
    /// `BlockBehaviour.hasAnalogOutputSignal`: a bookcase answers a comparator.
    fn has_analog_output(&self, level: &dyn LevelHost, event: &mut HasAnalogOutputEvent) {
        if is_family(level, event.state, Family::Bookcase) {
            event.output = true;
        }
    }

    /// `BlockBehaviour.getAnalogOutputSignal`: the slot index of the highest slot holding a
    /// redstone book, as the book entity's tick last read it (upstream `BookcaseBlock:57-66`).
    fn analog_output(&self, level: &dyn LevelHost, event: &mut AnalogOutputEvent) {
        if !is_family(level, event.state, Family::Bookcase) {
            return;
        }
        let dimension = event.dimension.key().id().to_owned();
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let guard = core();
        if let Some(reading) = guard
            .as_ref()
            .and_then(|state| state.signal.get(&(dimension, pos)))
        {
            event.output = reading.value;
        }
    }

    /// `IBlockExtension.getEnchantPowerBonus` (`BookcaseBlock`): 0.125 per non-empty slot,
    /// as the book entity's tick last counted them. The part is attached to the bookcase
    /// block alone, so the game only asks it for this block's states; a reading the tick
    /// has not taken yet (client particles are asked at the origin) leaves the game's
    /// own answer — 0.0, the bookcase not being in the provider tag — untouched.
    fn enchant_power_bonus(&self, host: &dyn Host, event: &mut EnchantPowerBonusEvent) {
        let dimension = host.dimension().to_owned();
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let guard = core();
        if let Some(reading) = guard
            .as_ref()
            .and_then(|state| state.enchant.get(&(dimension, pos)))
        {
            event.power = reading.value;
        }
    }
}

#[mod_api::horizon_part]
impl BlockPart for ShelfPart {}

/// The desk bell's block half: a redstone signal below rings it.
pub struct DeskBellPart;

#[mod_api::horizon_part]
impl BlockPart for DeskBellPart {
    /// `DeskBellBlock.neighborChanged`: while the block below carries a signal
    /// the bell rings. The neighbour host reads signals and schedules ticks but
    /// cannot play a sound, so the ring itself lands one tick later in
    /// `tick_block`, still gated on the signal below (upstream rings in the
    /// neighbour change itself; the one-tick deferral is the visible seam).
    fn neighbor_changed(&self, level: &mut dyn LevelTicksHost, event: &mut NeighborChangedEvent) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let below = [pos[0], pos[1] - 1, pos[2]];
        if bell_rings_on_neighbor(level.best_neighbor_signal(below)) {
            level.schedule_block_tick(pos, event.state.block(), 1);
        }
    }

    /// The deferred ring from `neighbor_changed`, played only if the signal
    /// below still stands (`Level.playSound(null, pos, DESK_BELL, BLOCKS, 1, 1)`).
    fn tick_block(&self, level: &mut dyn LevelWriteHost, event: &mut TickBlockEvent) -> Flow {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let below = [pos[0], pos[1] - 1, pos[2]];
        if bell_rings_on_neighbor(level.best_neighbor_signal(below)) {
            level.play_sound(
                DESK_BELL_SOUND,
                bell_center(pos),
                SoundSource::Blocks as usize,
                1.0,
                1.0,
            );
        }
        Flow::Continue
    }
}

/// The centre of block `pos`, where a bell's sound is played.
fn bell_center(pos: [i32; 3]) -> [f64; 3] {
    [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]) + 0.5,
        f64::from(pos[2]) + 0.5,
    ]
}

/// The table's two halves share one Part: the block-entity slots and the
/// connection type the block recomputes from its table neighbours.
pub struct TablePart;

#[mod_api::horizon_part]
impl BlockPart for TablePart {
    /// `TableBlock.getStateForPlacement`: the placed table already takes the
    /// type its neighbours imply, facing included.
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let pos = [
            event.context.pos.x,
            event.context.pos.y,
            event.context.pos.z,
        ];
        let placed = facing_of(level, event.state);
        let (kind, facing) = table_state(table_neighbours(level, pos), placed);
        let mut state = event.state;
        if let Some(next) = level.state_with_property(state, "type", kind.id()) {
            state = next;
        }
        if let Some(next) = level.state_with_property(state, "facing", facing.id()) {
            state = next;
        }
        Some(Some(state))
    }

    /// `TableBlock.updateShape` recomputes the type on neighbour changes;
    /// the neighbour host cannot write block state, so the recompute lands
    /// in `tick_block` one tick later.
    fn neighbor_changed(&self, level: &mut dyn LevelTicksHost, event: &mut NeighborChangedEvent) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        level.schedule_block_tick(pos, event.state.block(), 1);
    }

    /// The deferred recompute: `getNewState` against the current neighbours.
    fn tick_block(&self, level: &mut dyn LevelWriteHost, event: &mut TickBlockEvent) -> Flow {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let placed = facing_of(level, event.state);
        let (kind, facing) = table_state(table_neighbours(level, pos), placed);
        level.set_block_property(pos, "type", kind.id(), BlockUpdateFlags::CLIENTS.bits());
        level.set_block_property(pos, "facing", facing.id(), BlockUpdateFlags::CLIENTS.bits());
        Flow::Continue
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for TablePart {
    /// `EntityBlock.getTicker`: a table ticks to size its slots and to keep
    /// only a wool carpet in the cloth slot.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One table tick: size the two slots once, and hand back anything in
    /// the cloth slot that is not a wool carpet (upstream's `isValid`
    /// refuses it at insert; the tick hands it back one tick later).
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let mut changed = false;
        if event.entity.items.len() != TABLE_SLOTS {
            event.entity.items.resize(TABLE_SLOTS, None);
            changed = true;
        }
        if let Some(stack) = event.entity.items[TABLE_CLOTH_SLOT].as_ref()
            && !item_in_tag(&*host, stack.item(), WOOL_CARPETS)
        {
            let stack = event.entity.items[TABLE_CLOTH_SLOT].take();
            if let (Some(stack), Some(level)) = (stack, level_in_place(&*host)) {
                eject(host, level, pos, stack);
            }
            changed = true;
        }
        if changed {
            *event.reply = BlockEntityTickReply::Changed;
        }
    }
}

/// The fancy lamp's block half: the mounting type at placement and the lit
/// state on redstone changes (`FancyLampBlock`).
pub struct LampPart;

#[mod_api::horizon_part]
impl BlockPart for LampPart {
    /// `AbstractFancyLightBlock.getStateForPlacement`: the clicked face decides
    /// the mounting type and the player's yaw the facing (the hook runs before
    /// the template applies facing, so it writes both). Upstream also sets `lit`
    /// from `!hasNeighborSignal(pos)` here, but this host cannot read a signal
    /// (it is a `LevelHost`, not a `LevelTicksHost`), so the declared default
    /// (lit) holds until the first neighbour update corrects it - a recorded
    /// deviation.
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        fancy_light_placement(level, event)
    }

    /// `FancyLampBlock.neighborChanged`: when the signal state and the lit state
    /// disagree the state flips. The neighbour host cannot write the state, so
    /// the flip lands in `tick_block` at upstream's delay (4 for the relight,
    /// 1 for the darkening upstream does at once).
    fn neighbor_changed(&self, level: &mut dyn LevelTicksHost, event: &mut NeighborChangedEvent) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let lit = level.state_property(event.state, "lit") == Some("true");
        let powered = level.has_neighbor_signal(pos);
        if lamp_next_lit(lit, powered).is_some() {
            level.schedule_block_tick(pos, event.state.block(), lamp_tick_delay(lit));
        }
    }

    /// The deferred flip: re-read both and write the new lit state
    /// (`FancyLampBlock.tick` relights; the darkening is upstream's immediate write).
    fn tick_block(&self, level: &mut dyn LevelWriteHost, event: &mut TickBlockEvent) -> Flow {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let lit = level.state_property(event.state, "lit") == Some("true");
        let powered = level.has_neighbor_signal(pos);
        if let Some(next) = lamp_next_lit(lit, powered) {
            let value = if next { "true" } else { "false" };
            level.set_block_property(pos, "lit", value, BlockUpdateFlags::CLIENTS.bits());
        }
        Flow::Continue
    }
}

/// The fancy lantern's block half: the mounting type at placement
/// (`FancyLanternBlock`). Its lit state is the use click's (see
/// [`right_click_block`]), never redstone's.
pub struct LanternPart;

#[mod_api::horizon_part]
impl BlockPart for LanternPart {
    /// `AbstractFancyLightBlock.getStateForPlacement`: the clicked face decides
    /// the mounting type and the player's yaw the facing, as for the lamp.
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        fancy_light_placement(level, event)
    }
}

/// The display case's block-entity half: its one display slot, sized on the
/// first tick (`DisplayCaseBlockEntity` is a one-slot [`BCBlockEntity`]).
pub struct DisplayCasePart;

#[mod_api::horizon_part]
impl BlockPart for DisplayCasePart {}

#[mod_api::horizon_part]
impl BlockEntityPart for DisplayCasePart {
    /// `EntityBlock.getTicker`: a display case ticks only to size its one slot.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: materialise the display slot.
    fn block_entity_tick(&self, _host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        if event.entity.items.len() != DISPLAY_CASE_SLOTS {
            event.entity.items.resize(DISPLAY_CASE_SLOTS, None);
            *event.reply = BlockEntityTickReply::Changed;
        }
    }
}

/// The potion shelf's block-entity half: twelve one-capacity potion slots
/// (`PotionShelfBlockEntity` is a 12-slot [`BCMenuBlockEntity`] whose
/// `isValid` is the potion tag), and the 3 x 4 menu layout.
pub struct PotionShelfPart;

#[mod_api::horizon_part]
impl BlockPart for PotionShelfPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for PotionShelfPart {
    /// `EntityBlock.getTicker`: a potion shelf ticks to keep its slots legal.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: materialise the twelve slots, hand back a non-potion,
    /// and keep at most one item per slot (the pin's container has no per-slot
    /// filter or limit, so the tick is where upstream's `isValid` and
    /// `slotCapacity` are enforced).
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        potion_shelf_tick(host, event);
    }

    /// The potion shelf's menu layout: upstream's 3 x 4 grid, the player's
    /// inventory beneath (`PotionShelfMenu.addSlots`).
    fn screen(&self, _host: &dyn Host, event: &mut ScreenEvent<'_>) -> Option<Screen> {
        slots(event.block)?;
        let mut positions = Vec::with_capacity(POTION_SHELF_SLOTS);
        for row in 0..3 {
            for column in 0..4 {
                positions.push(Some([
                    53.0 + column as f32 * 18.0,
                    15.0 + row as f32 * 19.0,
                ]));
            }
        }
        Some(panel(positions))
    }
}

/// The tool racks: a four-slot, tool-only container of capacity one
/// (`ToolRackBlockEntity` is a 4-slot [`BCMenuBlockEntity`] whose `isValid` is
/// the tool tag), the 2 x 2 menu layout, and the click that swaps the hand with
/// the hit cell from the rack's facing side only (`ToolRackBlock`).
pub struct ToolRackPart;

#[mod_api::horizon_part]
impl BlockPart for ToolRackPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for ToolRackPart {
    /// `EntityBlock.getTicker`: a tool rack ticks to keep its slots legal.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: materialise the four slots, hand back a non-tool, and
    /// keep at most one item per slot (the pin's container has no per-slot
    /// filter or limit, so the tick is where upstream's `isValid` and
    /// `slotCapacity` are enforced).
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        tool_rack_tick(host, event);
    }

    /// The tool rack's menu layout: upstream's 2 x 2 grid, the player's
    /// inventory beneath (`ToolRackMenu.addSlots`).
    fn screen(&self, _host: &dyn Host, event: &mut ScreenEvent<'_>) -> Option<Screen> {
        slots(event.block)?;
        let mut positions = Vec::with_capacity(TOOL_RACK_SLOTS);
        for row in 0..2 {
            for column in 0..2 {
                positions.push(Some([
                    53.0 + column as f32 * 54.0,
                    15.0 + row as f32 * 38.0,
                ]));
            }
        }
        Some(panel(positions))
    }
}

/// The fancy signs' halves: the placement that picks the hanging state and
/// the wall facing, the two faces' default content a new sign starts with, and
/// the saved lines the command reads and writes (`FancySignBlock`/
/// `WallFancySignBlock`/`FancySignBlockEntity`).
pub struct FancySignPart;

#[mod_api::horizon_part]
impl BlockPart for FancySignPart {
    /// `FancySignItem.getPlacementState`: a ceiling click hangs the floor
    /// form, a side click places the wall form facing the face it is mounted
    /// on; every form faces the look's opposite on the floor.
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        fancy_sign_placement(level, event)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for FancySignPart {
    /// `EntityBlock.newBlockEntity`: a sign starts with sixteen empty lines on
    /// each face (`FancySignContent.withSize(16)`).
    fn block_entity(
        &self,
        _level: LevelSide,
        event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        if Family::of(event.block) != Some(Family::FancySign) {
            return None;
        }
        Some(fancy_sign_content_tag(
            &fancy_sign_lines(&[]),
            &fancy_sign_lines(&[]),
        ))
    }
}

/// The fancy crafters: the `powered` state a neighbour change binds, the
/// comparator answer of the grid, the 3 x 3 crafting menu and the auto-craft
/// that pushes its result out of the front (`FancyCrafterBlock`/
/// `FancyCrafterBlockEntity`/`FancyCrafterMenu`).
pub struct FancyCrafterPart;

#[mod_api::horizon_part]
impl BlockPart for FancyCrafterPart {
    /// `FancyCrafterBlock.neighborChanged`: `powered` follows the neighbours'
    /// signal. The neighbour host cannot write the state, so the write lands
    /// one tick later in `tick_block`.
    fn neighbor_changed(&self, level: &mut dyn LevelTicksHost, event: &mut NeighborChangedEvent) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        level.schedule_block_tick(pos, event.state.block(), 1);
    }

    /// The deferred powered write (`level.setBlock(pos, state.setValue(POWERED,
    /// level.hasNeighborSignal(pos)), UPDATE_CLIENTS)`).
    fn tick_block(&self, level: &mut dyn LevelWriteHost, event: &mut TickBlockEvent) -> Flow {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let powered = level.has_neighbor_signal(pos);
        let current = level.state_property(event.state, "powered") == Some("true");
        if powered != current {
            level.set_block_property(
                pos,
                "powered",
                bool_id(powered),
                BlockUpdateFlags::CLIENTS.bits(),
            );
        }
        Flow::Continue
    }

    /// `BlockBehaviour.hasAnalogOutputSignal`: a crafter answers a comparator.
    fn has_analog_output(&self, level: &dyn LevelHost, event: &mut HasAnalogOutputEvent) {
        if is_family(level, event.state, Family::FancyCrafter) {
            event.output = true;
        }
    }

    /// `FancyCrafterBlock.getAnalogOutputSignal`: the number of filled grid
    /// cells, as the block entity's tick last counted them.
    fn analog_output(&self, level: &dyn LevelHost, event: &mut AnalogOutputEvent) {
        if !is_family(level, event.state, Family::FancyCrafter) {
            return;
        }
        let dimension = event.dimension.key().id().to_owned();
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let guard = core();
        if let Some(reading) = guard
            .as_ref()
            .and_then(|state| state.signal.get(&(dimension, pos)))
        {
            event.output = reading.value;
        }
    }
}

/// The fancy crafter's item: `FancyCrafterBlock.getStateForPlacement` reads the
/// neighbour signal at placement, which a `LevelHost` cannot (the item's
/// `on_block_placed_by` gets the whole server host).
pub struct FancyCrafterItemPart;

#[mod_api::horizon_part]
impl ItemPart for FancyCrafterItemPart {
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        let pos = event.pos;
        let Some(level) = level_in_place(&*host) else {
            return;
        };
        let powered = level.has_neighbor_signal(&*host, pos);
        let _ = host.set_block_property(pos, "powered", bool_id(powered));
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for FancyCrafterPart {
    /// `EntityBlock.getTicker`: a crafter ticks to keep its grid and storage
    /// legal and to craft while powered.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: size the slots, note the comparator answer, and craft
    /// once per six ticks while powered.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        fancy_crafter_tick(host, event);
    }

    /// `FancyCrafterMenu.addSlots`: the 3 x 3 grid, the result, the eight
    /// storage slots and the player's inventory below them.
    fn screen(&self, _host: &dyn Host, event: &mut ScreenEvent<'_>) -> Option<Screen> {
        if Family::of(event.block) != Some(Family::FancyCrafter) {
            return None;
        }
        let mut positions = Vec::with_capacity(FANCY_CRAFTER_SLOTS);
        for row in 0..3 {
            for column in 0..3 {
                positions.push(Some([
                    30.0 + column as f32 * 18.0,
                    17.0 + row as f32 * 18.0,
                ]));
            }
        }
        positions.push(Some([124.0, 35.0]));
        for index in 0..FANCY_CRAFTER_STORAGE {
            positions.push(Some([17.0 + index as f32 * 18.0, 78.0]));
        }
        Some(Screen {
            width: PANEL_WIDTH,
            height: 192.0,
            slots: positions,
            inventory_x: INVENTORY_X,
            inventory_y: 110.0,
            ..Screen::default()
        })
    }
}

/// The seat backs: the seat-only survival rule, the facing at placement and
/// the type item a picked block gives back (`SeatBackBlock`).
pub struct SeatBackPart;

#[mod_api::horizon_part]
impl BlockPart for SeatBackPart {
    /// `BCFacingBlock.getStateForPlacement` for the facing, and
    /// `SeatBackItem.getPlacementState`'s `canPlace`: a spot whose support is
    /// not a seat is refused (the item is not consumed).
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = Facing::from_yaw(event.context.yaw);
        let state = level
            .state_with_property(event.state, "facing", facing.id())
            .unwrap_or(event.state);
        let below = [
            event.context.pos.x,
            event.context.pos.y - 1,
            event.context.pos.z,
        ];
        let support = level
            .block_state(below)
            .and_then(|below_state| level.state_block(below_state));
        if !support.is_some_and(seat_back_can_survive) {
            return Some(None);
        }
        Some(Some(state))
    }

    /// `SeatBackBlock.canSurvive`: the block below is a seat (`instanceof
    /// SeatBlock`).
    fn can_survive(&self, level: &dyn LevelHost, event: &mut CanSurviveEvent) -> Option<bool> {
        let below = [event.pos.x, event.pos.y - 1, event.pos.z];
        let support = level
            .block_state(below)
            .and_then(|below_state| level.state_block(below_state));
        Some(support.is_some_and(seat_back_can_survive))
    }

    /// The neighbour update's shape: a seat back whose seat went is removed
    /// (vanilla's default `updateShape` asks `canSurvive`).
    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        if event.direction != Direction::Down {
            return None;
        }
        if level
            .state_block(event.neighbour)
            .is_some_and(seat_back_can_survive)
        {
            return None;
        }
        level.block_state_id("minecraft:air")
    }

    /// `SeatBackBlock.getCloneItemStack`: the type item this block's `type`
    /// names.
    fn clone_item_stack(
        &self,
        host: &dyn Host,
        event: &mut mod_api::CloneItemStackEvent<'_>,
    ) -> Option<ItemStack> {
        use mod_api::HostBlockStates;
        let metadata = host.block_states();
        let kind = event.state.property(&metadata, "type").ok()??;
        let item = seat_back_item_for(event.block, SeatBackType::from_id(kind)?)?;
        let id = mod_api::Identifier::parse(&item).ok()?;
        Some(ItemStack::of(host.item_key(&id)?))
    }
}

/// A seat back item: `SeatBackItem.getPlacementState` writes its own
/// `SeatBackType` into the placed block's `type`.
pub struct SeatBackItemPart;

#[mod_api::horizon_part]
impl ItemPart for SeatBackItemPart {
    /// The item id names the type (`<colour>_<wood>_<type>_seat_back`); the
    /// placed block starts at the default `small`, so the type is written here.
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        let item = event.stack.item().id(&*host);
        let Some(kind) = seat_back_type_of_item(&item) else {
            return;
        };
        let _ = host.set_block_property(event.pos, "type", kind.id());
    }
}

/// The clipboard's block-entity half: it starts as `ClipboardContent.DEFAULT`
/// and keeps what a placed item writes (the BER that draws the page is
/// client-only and not ported).
pub struct ClipboardPart;

#[mod_api::horizon_part]
impl BlockPart for ClipboardPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for ClipboardPart {
    /// `EntityBlock.newBlockEntity`: an empty clipboard (`ClipboardContent.DEFAULT`).
    fn block_entity(
        &self,
        _level: LevelSide,
        event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        if Family::of(event.block) != Some(Family::Clipboard) {
            return None;
        }
        Some(clipboard_content_tag(&ClipboardContent::default_content()))
    }
}

/// The clipboard item: `ClipboardBlock.setPlacedBy` copies the stack's content
/// and components into the block entity.
pub struct ClipboardItemPart;

#[mod_api::horizon_part]
impl ItemPart for ClipboardItemPart {
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        let Some(content) = clipboard_content_on(event.stack) else {
            return;
        };
        let Some(level) = level_in_place(&*host) else {
            return;
        };
        let Some(entity) = host.block_entity(level, event.pos) else {
            return;
        };
        let _ = entity.merge_data(host, clipboard_content_tag(&content));
    }
}

/// The item key of `bibliocraft:slotted_book`, captured at registration so the
/// loop-context hooks can identify it without a `Host`.
static SLOTTED_BOOK_KEY: std::sync::OnceLock<ItemKey> = std::sync::OnceLock::new();

/// The slotted book item (`SlottedBookItem`): a use opens the one-slot menu
/// backed by the stack's `minecraft:container` component, and a slotted book
/// stack refuses to nest inside an item container (`SlottedBookSlot.mayPlace`).
pub struct SlottedBookItemPart;

#[mod_api::horizon_part]
impl ItemPart for SlottedBookItemPart {
    fn use_item(
        &self,
        host: HostSide<'_>,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        slotted_book_use(host, event)
    }

    fn can_fit_inside_container_items(
        &self,
        _context: &dyn LoopContext,
        event: &mut CanFitInsideContainerItemsEvent<'_>,
    ) {
        if SLOTTED_BOOK_KEY.get() == Some(&event.stack.item())
            && !slotted_book_slot_accepts(SLOTTED_BOOK)
        {
            event.fits = false;
        }
    }
}

/// Opens `SlottedBookMenu` from the held stack and backs its container slot 0
/// with `MenuSlotPlace::HeldItem`, so every click writes through the stack's
/// `ITEM_ITEMS` handler (`minecraft:container`) and persists across menu opens.
fn slotted_book_use(host: HostSide<'_>, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
    let HostSide::Server(host) = host else {
        return None;
    };
    if event.stack.item().id(&*host) != SLOTTED_BOOK {
        return None;
    }
    let player = host.player(event.player)?;
    let menu = host
        .menu_keys()
        .into_iter()
        .find(|&key| key.id(&*host) == SLOTTED_BOOK_MENU)?;
    match player.open_mod_menu(
        host,
        menu,
        Text::literal("Slotted Book"),
        Vec::new(),
        None,
        MenuReplace::CloseFirst,
    ) {
        Ok(Some(window)) => {
            let places = vec![MenuSlotPlace::HeldItem {
                hand: event.hand,
                slot: 0,
            }];
            let _ = player.back_mod_menu_slots(host, window, places);
            Some(InteractionResult::Consume)
        }
        _ => Some(InteractionResult::Fail),
    }
}

/// The slotted book's menu rules (`SlottedBookMenu`): the one container slot
/// refuses another slotted book, and any slotted book in the player's inventory
/// is a view-only slot (`ViewSlot`, neither pickup nor placement).
pub struct SlottedBookMenuPart;

#[mod_api::horizon_part]
impl MenuPart for SlottedBookMenuPart {
    fn menu_screen(
        &self,
        _host: &dyn ClientHost,
        event: &mut MenuScreenEvent<'_>,
    ) -> Option<Screen> {
        (event.menu == SLOTTED_BOOK_MENU).then(|| Screen {
            width: 176.0,
            height: 223.0,
            slots: vec![Some([80.0, 34.0])],
            inventory_y: 141.0,
            inventory_x: 8.0,
            ..Screen::default()
        })
    }

    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.menu != SLOTTED_BOOK_MENU
            || event.container != MenuContainer::Main
            || event.slot != 0
        {
            return;
        }
        event.may_place = slotted_book_slot_accepts(&event.stack.item().id(host));
    }

    fn menu_slot_pickup(&self, host: &dyn Host, event: &mut MenuSlotPickupEvent<'_>) {
        if event.menu != SLOTTED_BOOK_MENU || event.container != MenuContainer::Player {
            return;
        }
        if slotted_book_view_slot(event.stack.item().id(host) == SLOTTED_BOOK) {
            event.may_pickup = false;
        }
    }
}

/// The fancy sign's placement: the wall form faces the clicked face and refuses
/// a vertical click (a wall sign hangs on a wall only; refusing lets the paired
/// item fall through to the floor form), the floor form faces the look's
/// opposite (`BCFacingBlock`) and hangs from a ceiling.
fn fancy_sign_placement(
    level: &dyn LevelHost,
    event: &mut StateForPlacementEvent<'_>,
) -> Option<Option<BlockState>> {
    let face = direction_id(event.context.face);
    let mut state = event.state;
    // The floor form is the one with the `hanging` property.
    let wall_form = level
        .state_with_property(state, "hanging", "false")
        .is_none();
    if wall_form {
        if !fancy_sign_wall(face) {
            return Some(None);
        }
        if let Some(facing) = fancy_sign_wall_facing(face)
            && let Some(next) = level.state_with_property(state, "facing", facing.id())
        {
            state = next;
        }
        return Some(Some(state));
    }
    let facing = Facing::from_yaw(event.context.yaw);
    if let Some(next) = level.state_with_property(state, "facing", facing.id()) {
        state = next;
    }
    let hanging = if fancy_sign_hanging(face) {
        "true"
    } else {
        "false"
    };
    if let Some(next) = level.state_with_property(state, "hanging", hanging) {
        state = next;
    }
    Some(Some(state))
}

/// One face's saved content: `{lines: [string x 16]}`.
fn fancy_sign_face_of(nbt: &Compound, side: FancySignSide) -> Vec<String> {
    let Some(Tag::Compound(face)) = nbt_get(nbt, side.key()) else {
        return fancy_sign_lines(&[]);
    };
    let mut stored = Vec::new();
    if let Some(Tag::List(entries)) = nbt_get(face, "lines") {
        for entry in entries {
            if let Tag::String(text) = entry {
                stored.push(text.to_string_lossy().to_string());
            }
        }
    }
    fancy_sign_lines(&stored)
}

/// Both faces of a sign's saved compound.
fn fancy_sign_faces_of(nbt: &Compound) -> (Vec<String>, Vec<String>) {
    (
        fancy_sign_face_of(nbt, FancySignSide::Front),
        fancy_sign_face_of(nbt, FancySignSide::Back),
    )
}

/// The saved content of both faces: upstream's two keys, each `{lines: [...]}`
/// (`FancySignContent.CODEC`; the per-line style/size/mode/alignment are the
/// client renderer's and not carried).
fn fancy_sign_content_tag(front: &[String], back: &[String]) -> Compound {
    Compound::from([
        (
            FancySignSide::Front.key().into(),
            fancy_sign_face_tag(front),
        ),
        (FancySignSide::Back.key().into(), fancy_sign_face_tag(back)),
    ])
}

/// One face's tag: its lines as strings.
fn fancy_sign_face_tag(lines: &[String]) -> Tag {
    Tag::Compound(Compound::from([(
        "lines".into(),
        Tag::List(
            lines
                .iter()
                .map(|text| Tag::String(text.as_str().into()))
                .collect(),
        ),
    )]))
}

/// The non-empty lines of a face, joined for the readout.
fn fancy_sign_summary(lines: &[String]) -> String {
    let filled: Vec<&str> = lines
        .iter()
        .filter(|line| !line.is_empty())
        .map(String::as_str)
        .collect();
    if filled.is_empty() {
        "none".to_owned()
    } else {
        filled.join("|")
    }
}

/// The label's halves: the light its three stored blocks sum to, its three-slot
/// capacity-one container, and the menu its sneak click opens
/// (`LabelBlock`/`LabelBlockEntity`/`LabelMenu`).
pub struct LabelPart;
#[mod_api::horizon_part]
impl BlockPart for LabelPart {
    /// `LabelBlock.getLightEmission`: the light of the stored blocks, from the
    /// tick's own reading - the light host cannot reach a block entity.
    fn light_emission(
        &self,
        _host: &dyn Host,
        event: &mut mod_api::LightEmissionEvent,
    ) -> Option<u8> {
        let dimension = event.dimension.key().id().to_owned();
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let guard = core();
        let state = guard.as_ref()?;
        state.label_light.get(&(dimension, pos)).copied()
    }

    /// `LabelBlock.canSurvive` (`WallTorchBlock.canSurvive`): the block opposite
    /// the facing is the support. The pin gives `can_survive` no face-sturdiness
    /// query (only a `LevelHost`), so a present, non-air support is the closest
    /// reading; `notes.md` records the difference (a non-sturdy support passes).
    fn can_survive(&self, level: &dyn LevelHost, event: &mut CanSurviveEvent) -> Option<bool> {
        let facing = facing_of(level, event.state);
        let support =
            crate::runtime::label_forward(facing, [event.pos.x, event.pos.y, event.pos.z]);
        let support_id = level
            .block_state(support)
            .and_then(|state| level.state_block(state));
        Some(support_id.is_some_and(|id| id != "minecraft:air"))
    }

    /// `LabelBlock.updateShape` (vanilla's `WallTorchBlock.updateShape`): when
    /// the support changes to air, the label is removed with it.
    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        let facing = facing_of(level, event.state);
        let support =
            crate::runtime::label_forward(facing, [event.pos.x, event.pos.y, event.pos.z]);
        let changed = [
            event.neighbour_pos.x,
            event.neighbour_pos.y,
            event.neighbour_pos.z,
        ];
        if changed != support {
            return None;
        }
        if level.state_block(event.neighbour) == Some("minecraft:air") {
            level.block_state_id("minecraft:air")
        } else {
            None
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for LabelPart {
    /// `EntityBlock.getTicker`: a label ticks to keep its slots legal and its
    /// light answer current.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: keep one item per slot (upstream's `slotCapacity` is
    /// one; its filter is the default, any item), then read the light the three
    /// slots emit and queue a light check of the cell (made by
    /// `level_tick_post`) when it changed.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        label_tick(host, event);
    }

    /// The label's menu layout: upstream's three slots, the player's inventory
    /// beneath (`LabelMenu.addSlots`: (80,45), (35,26), (125,26)).
    fn screen(&self, _host: &dyn Host, event: &mut ScreenEvent<'_>) -> Option<Screen> {
        slots(event.block)?;
        Some(panel(vec![
            Some([80.0, 45.0]),
            Some([35.0, 26.0]),
            Some([125.0, 26.0]),
        ]))
    }
}

/// The fancy armour stand's halves: the two-block placement and survival, and
/// the block entity that lives on the lower half - four equipment slots and
/// their menu (`FancyArmorStandBlock`/`FancyArmorStandBlockEntity`).
pub struct FancyArmorStandPart;

#[mod_api::horizon_part]
impl BlockPart for FancyArmorStandPart {
    /// `FancyArmorStandBlock.getStateForPlacement`: the stand needs room above
    /// and places its lower half facing the player's look (upstream overrides
    /// `BCFacingBlock`'s opposite-facing rule).
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        fancy_armor_stand_placement(level, event)
    }

    /// `FancyArmorStandBlock.canSurvive`: the upper half needs its lower half
    /// directly below (the lower half's own `super.canSurvive` is vanilla's
    /// always-true default).
    fn can_survive(&self, level: &dyn LevelHost, event: &mut CanSurviveEvent) -> Option<bool> {
        let half = level.state_property(event.state, "half")?;
        if half != "upper" {
            return Some(true);
        }
        let below = [event.pos.x, event.pos.y - 1, event.pos.z];
        let below_state = level.block_state(below)?;
        let same_family =
            level.state_block(below_state).and_then(Family::of) == Some(Family::FancyArmorStand);
        Some(same_family && level.state_property(below_state, "half") == Some("lower"))
    }

    /// `FancyArmorStandBlock.updateShape` (vanilla's `DoublePlantBlock` rule): a
    /// half whose other half is gone is removed.
    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        let half = level.state_property(event.state, "half")?;
        let neighbour_is_stand = level.state_block(event.neighbour).and_then(Family::of)
            == Some(Family::FancyArmorStand);
        let neighbour_half = level.state_property(event.neighbour, "half");
        let orphaned = match event.direction {
            Direction::Up if half == "lower" => {
                !neighbour_is_stand || neighbour_half != Some("upper")
            }
            Direction::Down if half == "upper" => {
                !neighbour_is_stand || neighbour_half != Some("lower")
            }
            _ => false,
        };
        if orphaned {
            level.block_state_id("minecraft:air")
        } else {
            None
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for FancyArmorStandPart {
    /// `FancyArmorStandBlock.newBlockEntity`: only the lower half carries the
    /// stand entity, so the engine must ask per state.
    fn stateful_block_entity(&self, _host: &dyn Host, event: &mut StatefulBlockEntityEvent<'_>) {
        event.stateful = true;
    }

    /// The stand entity's initial data: none on the upper half.
    fn block_entity(
        &self,
        level: LevelSide<'_>,
        event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        let half = match level {
            LevelSide::Server(level) | LevelSide::Client(level) => {
                level.state_property(event.state, "half")
            }
        };
        if half == Some("upper") {
            return None;
        }
        Some(Compound::new())
    }

    /// `EntityBlock.getTicker`: a stand ticks to keep its slots legal.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: four equipment slots, one item each, filtered by the
    /// slot's own equipment type.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        fancy_armor_stand_tick(host, event);
    }

    /// The stand's menu layout: upstream's four equipment slots in a column,
    /// the player's inventory beneath (`FancyArmorStandMenu.addSlots`:
    /// (80, 8/26/44/62)).
    fn screen(&self, _host: &dyn Host, event: &mut ScreenEvent<'_>) -> Option<Screen> {
        slots(event.block)?;
        Some(panel(vec![
            Some([80.0, 8.0]),
            Some([80.0, 26.0]),
            Some([80.0, 44.0]),
            Some([80.0, 62.0]),
        ]))
    }
}

/// The cookie jar's halves: a comparator answers its `open` state, and its
/// block entity is an 8-slot cookie-only container with a 4 x 2 menu
/// (`CookieJarBlockEntity` is an 8-slot `BCMenuBlockEntity`, capacity one).
pub struct CookieJarPart;
#[mod_api::horizon_part]
impl BlockPart for CookieJarPart {
    /// `BlockBehaviour.hasAnalogOutputSignal`: a cookie jar answers a comparator.
    fn has_analog_output(&self, level: &dyn LevelHost, event: &mut HasAnalogOutputEvent) {
        if is_family(level, event.state, Family::CookieJar) {
            event.output = true;
        }
    }

    /// `CookieJarBlock.getAnalogOutputSignal`: 15 while open, 0 closed.
    fn analog_output(&self, level: &dyn LevelHost, event: &mut AnalogOutputEvent) {
        if !is_family(level, event.state, Family::CookieJar) {
            return;
        }
        let open = level.state_property(event.state, "open") == Some("true");
        event.output = cookie_jar_signal(open);
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for CookieJarPart {
    /// `EntityBlock.getTicker`: a cookie jar ticks to keep its slots legal.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: materialise the eight slots, hand back a non-cookie,
    /// and keep at most one item per slot (the pin's container has no per-slot
    /// filter or limit, so the tick is where upstream's `isValid` and
    /// `slotCapacity` are enforced).
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        cookie_jar_tick(host, event);
    }

    /// The cookie jar's menu layout: upstream's 4 x 2 grid, the player's
    /// inventory beneath (`CookieJarMenu.addSlots`).
    fn screen(&self, _host: &dyn Host, event: &mut ScreenEvent<'_>) -> Option<Screen> {
        slots(event.block)?;
        let mut positions = Vec::with_capacity(COOKIE_JAR_SLOTS);
        for row in 0..2 {
            for column in 0..4 {
                positions.push(Some([
                    32.0 + column as f32 * 32.0,
                    22.0 + row as f32 * 29.0,
                ]));
            }
        }
        Some(panel(positions))
    }
}

/// The disc rack's halves: the placement that picks the form and the facing,
/// and the nine-slot disc-only container with its menu and screen
/// (`DiscRackBlockEntity` is a nine-slot `BCMenuBlockEntity`, capacity one).
pub struct DiscRackPart;

#[mod_api::horizon_part]
impl BlockPart for DiscRackPart {
    /// `DiscRackItem.getPlacementState` + `BCFacingBlock`: an up click places
    /// the floor form facing the look clockwise, a side click the wall form
    /// facing the clicked face (the template's own placement is overridden
    /// because it faces the look's opposite).
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        disc_rack_placement(level, event)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for DiscRackPart {
    /// `EntityBlock.getTicker`: a disc rack ticks to keep its slots legal.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: materialise the nine slots, hand back a non-disc, and
    /// keep at most one item per slot (the pin's container has no per-slot
    /// filter or limit, so the tick is where upstream's `isValid` and
    /// `slotCapacity` are enforced).
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        disc_rack_tick(host, event);
    }

    /// The disc rack's menu layout: nine slots in one row, the player's
    /// inventory beneath (`DiscRackMenu.addSlots`).
    fn screen(&self, _host: &dyn Host, event: &mut ScreenEvent<'_>) -> Option<Screen> {
        slots(event.block)?;
        let positions = (0..DISC_RACK_SLOTS)
            .map(|index| Some([8.0 + index as f32 * 18.0, 34.0]))
            .collect();
        Some(panel(positions))
    }
}

/// The dinner plate's halves: its one-slot, food-only container (upstream's
/// `isValid` is "the stack has a `FOOD` component") and the click that fills,
/// bites and eats it (`DinnerPlateBlock.useItemOn`).
pub struct DinnerPlatePart;

#[mod_api::horizon_part]
impl BlockPart for DinnerPlatePart {}

#[mod_api::horizon_part]
impl BlockEntityPart for DinnerPlatePart {
    /// `EntityBlock.getTicker`: a dinner plate ticks to keep its slot legal.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: size the slot and hand back anything that is not food
    /// (the pin's container has no slot filter, so the tick is where upstream's
    /// `isValid` is enforced).
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        filtered_tick(
            host,
            event,
            DINNER_PLATE_SLOTS,
            SlotLimit::Stack,
            |host, _, stack| stack_is_food(host, stack),
        );
    }
}

/// The sword pedestal's halves: its one-slot, sword-only container
/// (`SwordPedestalBlockEntity.isValid` is `#bibliocraft:sword_pedestal_swords`)
/// and the comparator answer its tick notes.
pub struct SwordPedestalPart;

#[mod_api::horizon_part]
impl BlockPart for SwordPedestalPart {
    /// `BlockBehaviour.hasAnalogOutputSignal`: a sword pedestal answers a comparator.
    fn has_analog_output(&self, level: &dyn LevelHost, event: &mut HasAnalogOutputEvent) {
        if is_family(level, event.state, Family::SwordPedestal) {
            event.output = true;
        }
    }

    /// `BlockBehaviour.getAnalogOutputSignal`: 15 while the slot holds a sword,
    /// as the pedestal's tick last read it. The level host cannot read a block
    /// entity, so the tick notes the answer and this reads it back.
    fn analog_output(&self, level: &dyn LevelHost, event: &mut AnalogOutputEvent) {
        if !is_family(level, event.state, Family::SwordPedestal) {
            return;
        }
        let dimension = event.dimension.key().id().to_owned();
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let guard = core();
        if let Some(reading) = guard
            .as_ref()
            .and_then(|state| state.signal.get(&(dimension, pos)))
        {
            event.output = reading.value;
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for SwordPedestalPart {
    /// `EntityBlock.getTicker`: a sword pedestal ticks to keep its slot legal
    /// and to note its comparator answer.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: size the slot, hand back anything that is not a sword,
    /// keep one item, and note the comparator answer for the block half
    /// (`SwordPedestalBlockEntity.isValid` and `SwordPedestalBlock.getAnalogOutputSignal`).
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        filtered_tick(
            host,
            event,
            SWORD_PEDESTAL_SLOTS,
            SlotLimit::One,
            |host, _, stack| item_in_tag(host, stack.item(), SWORD_PEDESTAL_SWORDS),
        );
        let filled = event
            .entity
            .items
            .first()
            .is_some_and(|slot| slot.is_some());
        note_signal(host, event.pos, sword_pedestal_signal(filled));
    }
}

// ---------------------------------------------------------------------------
// The typewriter (`TypewriterBlock`, `TypewriterBlockEntity`)
// ---------------------------------------------------------------------------

/// The typewriter's halves: a two-slot block entity (the paper input and the
/// page output) with a per-face capability and a `paper` state the typed page
/// drives. Its screen is client-only, so `/bibliocraft typewriter` is its
/// interface, as `/bibliocraft clock` is the clock's.
pub struct TypewriterPart;

#[mod_api::horizon_part]
impl BlockPart for TypewriterPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for TypewriterPart {
    /// `EntityBlock.getTicker`: a typewriter ticks to keep its two slots legal.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: the input takes paper only and the output holds one
    /// page (`TypewriterBlockEntity.isValid`; the pin's container has no slot
    /// filter or limit, so the tick is where they are enforced).
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        typewriter_tick(host, event);
    }
}

// ---------------------------------------------------------------------------
// The clock family (`ClockBlockEntity`, `AbstractClockBlock` and its forms)
// ---------------------------------------------------------------------------

/// The clock family's block-entity type (`BCBlockEntities.CLOCK`): one type
/// over the fancy, wall fancy and grandfather clocks of every wood type.
const CLOCK_TYPE: &str = "clock";
/// The clock's chime (`BCSoundEvents.CLOCK_CHIME`); the tick and tock are
/// `ClockSound::id`.
const CLOCK_CHIME_SOUND: &str = "bibliocraft:clock_chime";

/// The clock family's one block entity: the day time its hands follow, the
/// triggers it keeps, its ticking sound and the redstone pulse a trigger
/// raises. `ClockBlockEntity` has no container; the clock screen that edits it
/// is client-only and not ported, so `/bibliocraft clock` is its interface.
pub struct ClockPart;

#[mod_api::horizon_part]
impl BlockPart for ClockPart {
    /// `AbstractClockBlock.hasAnalogOutputSignal`: a clock answers a comparator
    /// exactly while it is `powered`.
    fn has_analog_output(&self, level: &dyn LevelHost, event: &mut HasAnalogOutputEvent) {
        if is_family(level, event.state, Family::Clock) {
            event.output = level.state_property(event.state, "powered") == Some("true");
        }
    }

    /// `AbstractClockBlock.getAnalogOutputSignal`: 15 while the block is
    /// `powered` (a trigger raised it), 0 otherwise.
    fn analog_output(&self, level: &dyn LevelHost, event: &mut AnalogOutputEvent) {
        if !is_family(level, event.state, Family::Clock) {
            return;
        }
        let powered = level.state_property(event.state, "powered") == Some("true");
        event.output = clock_powered_signal(powered);
    }

    /// `GrandfatherClockBlock.getStateForPlacement`: the two-block clock
    /// refuses a placement with no room above it.
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let block = level.state_block(event.state)?;
        if ClockKind::of(block) != Some(ClockKind::Grandfather) {
            return None;
        }
        let above = [
            event.context.pos.x,
            event.context.pos.y + 1,
            event.context.pos.z,
        ];
        let space_above = level
            .block_state(above)
            .and_then(|state| level.state_block(state))
            .is_none_or(|id| id == "minecraft:air");
        if grandfather_can_place(space_above) {
            None
        } else {
            Some(None)
        }
    }

    /// `GrandfatherClockBlock.updateShape` (vanilla's `DoublePlantBlock`
    /// rule): a half whose other half is gone is removed.
    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        let half = level.state_property(event.state, "half")?;
        let neighbour_is_clock = level.state_block(event.neighbour).and_then(ClockKind::of)
            == Some(ClockKind::Grandfather);
        let neighbour_half = level.state_property(event.neighbour, "half");
        let orphaned = match event.direction {
            Direction::Up if half == "lower" => {
                !neighbour_is_clock || neighbour_half != Some("upper")
            }
            Direction::Down if half == "upper" => {
                !neighbour_is_clock || neighbour_half != Some("lower")
            }
            _ => false,
        };
        if orphaned {
            level.block_state_id("minecraft:air")
        } else {
            None
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for ClockPart {
    /// `GrandfatherClockBlock.newBlockEntity`: the two-block grandfather clock
    /// is state-aware - only its upper half has the clock entity.
    fn stateful_block_entity(&self, _host: &dyn Host, event: &mut StatefulBlockEntityEvent<'_>) {
        if ClockKind::of(event.block) == Some(ClockKind::Grandfather) {
            event.stateful = true;
        }
    }

    /// The clock entity's initial data: none for a grandfather's lower half.
    fn block_entity(
        &self,
        level: LevelSide<'_>,
        event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        if ClockKind::of(event.block) == Some(ClockKind::Grandfather) {
            let half = match level {
                LevelSide::Server(level) | LevelSide::Client(level) => {
                    level.state_property(event.state, "half")
                }
            };
            if half == Some("lower") {
                return None;
            }
        }
        Some(Compound::new())
    }

    /// `EntityBlock.getTicker`: every clock block ticks.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick of `ClockBlockEntity.tick`: read the day time, run the
    /// triggers (chime, redstone pulse), count down a pulse, and play the
    /// ticking sound while time advances.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        clock_tick(host, event);
    }
}

/// `ClockBlockEntity.tick`: the day time drives the hands, the triggers and
/// the temporaries the readout reports.
fn clock_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let Some(level) = level_in_place(host) else {
        return;
    };
    let pos = event.pos;
    let Some(block) = level.block(&*host, pos) else {
        return;
    };
    let Some(kind) = ClockKind::of(&block.id(&*host)) else {
        return;
    };
    let upper_half = !kind.is_grandfather()
        || level.block_property(&*host, pos, "half").as_deref() == Some("upper");
    if !upper_half {
        return;
    }
    let day_time = level
        .clock_time(&*host)
        .or_else(|| level.day_time(&*host))
        .unwrap_or(0);
    let nbt = &mut event.entity.nbt;
    // The readout's time field: what this clock last saw (upstream derives the
    // hands from the level each frame instead; the field is what a command
    // can read back).
    nbt.insert("last_time".into(), Tag::Long(day_time));
    let triggers = clock_triggers(nbt);
    let (chime, redstone) = clock_trigger_effects(&triggers, day_time);
    if chime {
        let _ = level.play_sound(
            host,
            CLOCK_CHIME_SOUND,
            bell_center(pos),
            SoundSource::Blocks,
            1.0,
            1.0,
        );
    }
    if redstone {
        nbt.insert("redstone_tick".into(), Tag::Int(CLOCK_REDSTONE_TICKS));
        set_clock_powered(host, pos, kind, true);
    } else {
        let powered = level.block_property(&*host, pos, "powered");
        if powered.as_deref() == Some("true") {
            let left = nbt_int(nbt, "redstone_tick", 0);
            let (next, still_powered) = clock_redstone_pulse(left);
            nbt.insert("redstone_tick".into(), Tag::Int(next));
            if !still_powered {
                set_clock_powered(host, pos, kind, false);
            }
        }
    }
    let advance_time = matches!(
        level.game_rule(&*host, "advance_time"),
        Ok(Some(GameRuleValue::Bool(true)))
    );
    let tick_sound = nbt_bool(nbt, "tick", true);
    if let Some(sound) = clock_tick_sound(day_time, tick_sound, advance_time) {
        let _ = level.play_sound(
            host,
            sound.id(),
            bell_center(pos),
            SoundSource::Blocks,
            1.0,
            1.0,
        );
    }
}

/// `ClockBlockEntity.setPowered`: the block and, for a grandfather, the lower
/// half below it.
fn set_clock_powered(host: &mut dyn ServerHost, pos: [i32; 3], kind: ClockKind, powered: bool) {
    let value = if powered { "true" } else { "false" };
    let _ = host.set_block_property(pos, "powered", value);
    if kind.is_grandfather() {
        let _ = host.set_block_property([pos[0], pos[1] - 1, pos[2]], "powered", value);
    }
}

/// The saved trigger rows, `(hour, minute, sound, redstone)` (`ClockTrigger`).
fn clock_triggers(nbt: &Compound) -> Vec<(i32, i32, bool, bool)> {
    let Some(Tag::List(entries)) = nbt_get(nbt, "triggers") else {
        return Vec::new();
    };
    entries
        .iter()
        .filter_map(|entry| {
            let Tag::Compound(trigger) = entry else {
                return None;
            };
            Some((
                nbt_int(trigger, "hour", 0),
                nbt_int(trigger, "minute", 0),
                nbt_bool(trigger, "sound", false),
                nbt_bool(trigger, "redstone", false),
            ))
        })
        .collect()
}

/// One trigger row as the saved NBT the codec writes: `hour`/`minute` ints,
/// `sound`/`redstone` bytes.
fn trigger_tag(hour: i32, minute: i32, sound: bool, redstone: bool) -> Tag {
    let flag = |value: bool| Tag::Byte(if value { 1 } else { 0 });
    Tag::Compound(Compound::from([
        ("hour".into(), Tag::Int(hour)),
        ("minute".into(), Tag::Int(minute)),
        ("sound".into(), flag(sound)),
        ("redstone".into(), flag(redstone)),
    ]))
}

/// A compound's value under `key`, the key being plain text (`Compound` keys
/// are Java strings, which have no `Borrow<str>`; the conversion is inferred).
pub(crate) fn nbt_get<'a>(nbt: &'a Compound, key: &str) -> Option<&'a Tag> {
    nbt.get(&key.into())
}

/// An int-valued tag, with a default for a missing or mistyped one.
pub(crate) fn nbt_int(nbt: &Compound, key: &str, default: i32) -> i32 {
    match nbt_get(nbt, key) {
        Some(Tag::Int(value)) => *value,
        Some(Tag::Byte(value)) => i32::from(*value),
        Some(Tag::Short(value)) => i32::from(*value),
        _ => default,
    }
}

/// A boolean-valued tag (NBT booleans are bytes), with a default.
fn nbt_bool(nbt: &Compound, key: &str, default: bool) -> bool {
    match nbt_get(nbt, key) {
        Some(Tag::Byte(value)) => *value != 0,
        _ => default,
    }
}

/// `GrandfatherClockItem` is a `DoubleHighBlockItem`: after its lower half
/// places, the upper half is written above it with the same facing and
/// waterlogged state (`GrandfatherClockBlock.setPlacedBy`).
pub struct GrandfatherClockItemPart;

#[mod_api::horizon_part]
impl ItemPart for GrandfatherClockItemPart {
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        let Some(text) = host.block_state_string(event.state) else {
            return;
        };
        if !text.contains("half=lower") {
            return;
        }
        let block = text.split('[').next().unwrap_or(&text);
        if ClockKind::of(block) != Some(ClockKind::Grandfather) {
            return;
        }
        let upper = text.replace("half=lower", "half=upper");
        let Some(upper_state) = host.block_state_id(&upper) else {
            return;
        };
        let Some(level) = level_in_place(host) else {
            return;
        };
        let Some(dimension) = level.dimension().id(host) else {
            return;
        };
        let pos = event.pos;
        let edit = BlockEdit {
            palette: vec![upper_state],
            filters: Vec::new(),
            runs: vec![BlockRun {
                x: pos[0],
                z: pos[2],
                y: pos[1] + 1,
                height: 1,
                surface: None,
                block: 0,
                only: None,
            }],
        };
        if host.edit_blocks(&dimension, &edit).is_err() {
            return;
        }
        let _ = level.update_neighbors(
            host,
            [pos[0], pos[1] + 1, pos[2]],
            upper_state,
            NeighbourUpdate::Neighbours,
        );
    }
}

/// `FancyArmorStandBlock.setPlacedBy` (the item is a `DoubleHighBlockItem`):
/// after the lower half places, the upper half is written above it with the
/// same facing and waterlogged state.
fn fancy_armor_stand_placed(host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
    let Some(text) = host.block_state_string(event.state) else {
        return;
    };
    if !text.contains("half=lower") {
        return;
    }
    let block = text.split('[').next().unwrap_or(&text);
    if Family::of(block) != Some(Family::FancyArmorStand) {
        return;
    }
    let upper = text.replace("half=lower", "half=upper");
    let Some(upper_state) = host.block_state_id(&upper) else {
        return;
    };
    let Some(level) = level_in_place(host) else {
        return;
    };
    let Some(dimension) = level.dimension().id(host) else {
        return;
    };
    let pos = event.pos;
    let edit = BlockEdit {
        palette: vec![upper_state],
        filters: Vec::new(),
        runs: vec![BlockRun {
            x: pos[0],
            z: pos[2],
            y: pos[1] + 1,
            height: 1,
            surface: None,
            block: 0,
            only: None,
        }],
    };
    if host.edit_blocks(&dimension, &edit).is_err() {
        return;
    }
    let _ = level.update_neighbors(
        host,
        [pos[0], pos[1] + 1, pos[2]],
        upper_state,
        NeighbourUpdate::Neighbours,
    );
}

/// The fancy armour stand's item: its placement writes the upper half.
pub struct FancyArmorStandItemPart;

#[mod_api::horizon_part]
impl ItemPart for FancyArmorStandItemPart {
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        fancy_armor_stand_placed(host, event);
    }
}

/// The form and facing a placed disc rack gets (`DiscRackItem.getPlacementState`):
/// an up click is the floor form, every other face the wall form; the floor
/// faces the look clockwise (`getHorizontalDirection().getClockWise()`), the
/// wall the clicked face.
fn disc_rack_placement(
    level: &dyn LevelHost,
    event: &mut StateForPlacementEvent<'_>,
) -> Option<Option<BlockState>> {
    let face = direction_id(event.context.face);
    let wanted = if face == "up" {
        disc_rack_placement_facing(event.context.yaw)
    } else {
        match face {
            "east" => Facing::East,
            "south" => Facing::South,
            "west" => Facing::West,
            _ => Facing::North,
        }
    };
    let mut state = event.state;
    if let Some(next) = level.state_with_property(state, "facing", wanted.id()) {
        state = next;
    }
    Some(Some(state))
}
/// `FancyArmorStandBlock.getStateForPlacement`: the two-block stand refuses a
/// placement with no room above (as the grandfather clock does) and places its
/// lower half facing the player's look - upstream sets `getHorizontalDirection()`
/// where `BCFacingBlock` sets its opposite, so the template's own placement is
/// overridden (`Facing::from_yaw` is already the look's opposite).
fn fancy_armor_stand_placement(
    level: &dyn LevelHost,
    event: &mut StateForPlacementEvent<'_>,
) -> Option<Option<BlockState>> {
    let above = [
        event.context.pos.x,
        event.context.pos.y + 1,
        event.context.pos.z,
    ];
    let space_above = level
        .block_state(above)
        .and_then(|state| level.state_block(state))
        .is_none_or(|id| id == "minecraft:air");
    if !fancy_armor_stand_can_place(space_above) {
        return Some(None);
    }
    let mut state = event.state;
    let facing = Facing::from_yaw(event.context.yaw).opposite();
    if let Some(next) = level.state_with_property(state, "facing", facing.id()) {
        state = next;
    }
    if let Some(next) = level.state_with_property(state, "half", "lower") {
        state = next;
    }
    Some(Some(state))
}

/// (`AbstractFancyLightBlock.getStateForPlacement` + `BCFacingBlock`): the hook
/// runs before the template applies facing, so it writes both.
fn fancy_light_placement(
    level: &dyn LevelHost,
    event: &mut StateForPlacementEvent<'_>,
) -> Option<Option<BlockState>> {
    let kind = LampType::from_face(direction_id(event.context.face));
    let facing = Facing::from_yaw(event.context.yaw);
    let mut state = event.state;
    if let Some(next) = level.state_with_property(state, "type", kind.id()) {
        state = next;
    }
    if let Some(next) = level.state_with_property(state, "facing", facing.id()) {
        state = next;
    }
    Some(Some(state))
}

/// The state-property spelling of a direction (`up`, `north`, ...).
fn direction_id(direction: Direction) -> &'static str {
    match direction {
        Direction::Up => "up",
        Direction::Down => "down",
        Direction::North => "north",
        Direction::South => "south",
        Direction::East => "east",
        Direction::West => "west",
    }
}

/// Whether each horizontal neighbour of `pos` is a table, `[N, E, S, W]`; any wood type's
/// table connects, as upstream's `instanceof TableBlock` does.
fn table_neighbours(level: &dyn LevelHost, pos: [i32; 3]) -> [bool; 4] {
    [[0, -1], [1, 0], [0, 1], [-1, 0]].map(|[dx, dz]| {
        level
            .block_state([pos[0] + dx, pos[1], pos[2] + dz])
            .and_then(|state| level.state_block(state))
            .and_then(Family::of)
            == Some(Family::Table)
    })
}

/// The `facing` a state carries, defaulting north when it has none.
fn facing_of(level: &dyn LevelHost, state: BlockState) -> Facing {
    match level.state_property(state, "facing") {
        Some("east") => Facing::East,
        Some("south") => Facing::South,
        Some("west") => Facing::West,
        _ => Facing::North,
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for BookcasePart {
    /// `EntityBlock.getTicker`: a bookcase ticks, to keep only books and to read its comparator.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: materialise the slots, hand back anything that is not a book, and note the
    /// comparator answer.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        bookcase_tick(host, event);
    }

    /// The bookcase's menu layout: upstream's two rows of eight, the player's inventory beneath.
    fn screen(&self, _host: &dyn Host, event: &mut ScreenEvent<'_>) -> Option<Screen> {
        let slots = slots(event.block)?;
        let positions = (0..slots)
            .map(|index| {
                let column = index % 8;
                let row = index / 8;
                Some([17.0 + column as f32 * 18.0, 17.0 + row as f32 * 25.0])
            })
            .collect();
        Some(panel(positions))
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for ShelfPart {
    /// `EntityBlock.getTicker`: the shelf ticks only to materialise its slots.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: materialise the four slots; the shelf keeps anything.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        shelf_tick(host, event);
    }

    /// The shelf's menu layout: upstream's 2 x 2 grid (`ShelfMenu.addSlots`).
    fn screen(&self, _host: &dyn Host, event: &mut ScreenEvent<'_>) -> Option<Screen> {
        slots(event.block)?;
        let positions = vec![
            Some([53.0, 15.0]),
            Some([107.0, 15.0]),
            Some([53.0, 53.0]),
            Some([107.0, 53.0]),
        ];
        Some(panel(positions))
    }
}

/// A container panel of the given slot positions, with the player's inventory beneath it.
pub(crate) fn panel(positions: Vec<Option<[f32; 2]>>) -> Screen {
    Screen {
        width: PANEL_WIDTH,
        height: PANEL_HEIGHT,
        slots: positions,
        inventory_x: INVENTORY_X,
        inventory_y: INVENTORY_Y,
        ..Screen::default()
    }
}

// ---------------------------------------------------------------------------
// The ticks
// ---------------------------------------------------------------------------

/// A bookcase's tick: size the slots once, hand back anything that is not a book, and note the
/// comparator answer. Only a real change asks the game to save, so an idle bookcase does not dirty
/// its chunk every tick.
fn bookcase_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let pos = event.pos;
    let mut changed = false;
    if event.entity.items.len() != BOOKCASE_SLOTS {
        event.entity.items.resize(BOOKCASE_SLOTS, None);
        changed = true;
    }
    let level = level_in_place(&*host);
    let mut redstone = vec![false; BOOKCASE_SLOTS];
    for (index, has_redstone) in redstone.iter_mut().enumerate() {
        let Some(stack) = event.entity.items[index].as_ref() else {
            continue;
        };
        let is_book = item_in_tag(&*host, stack.item(), BOOKCASE_BOOKS);
        *has_redstone = is_book && stack.item().id(&*host) == REDSTONE_BOOK;
        if is_book {
            continue;
        }
        // Upstream's `isValid` refuses a non-book on insert; the pin's container has no slot
        // filter, so the tick hands it back instead (notes.md, deviation).
        let stack = event.entity.items[index].take();
        if let (Some(stack), Some(level)) = (stack, level) {
            eject(host, level, pos, stack);
        }
        changed = true;
    }
    let filled = event
        .entity
        .items
        .iter()
        .filter(|stack| stack.is_some())
        .count();
    note_enchant(host, pos, enchant_power(filled));
    note_signal(host, pos, signal(&redstone));
    if changed {
        *event.reply = BlockEntityTickReply::Changed;
    }
}

/// A shelf's tick: size the four slots once; anything may sit in them (upstream has no filter).
fn shelf_tick(_host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    if event.entity.items.len() != SHELF_SLOTS {
        event.entity.items.resize(SHELF_SLOTS, None);
        *event.reply = BlockEntityTickReply::Changed;
    }
}

/// A potion shelf's tick: size the twelve slots once, hand back a non-potion
/// (upstream's `isValid` refuses it at insert time), and keep one item per slot
/// (upstream's `slotCapacity` is 1; the pin's container has no per-slot limit).
fn potion_shelf_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    filtered_tick(
        host,
        event,
        POTION_SHELF_SLOTS,
        SlotLimit::One,
        |host, _, stack| item_in_tag(host, stack.item(), POTION_SHELF_POTIONS),
    );
}

/// A tool rack's tick: the same four-slot, capacity-one, tagged container as
/// the potion shelf's, with the tool tag.
fn tool_rack_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    filtered_tick(
        host,
        event,
        TOOL_RACK_SLOTS,
        SlotLimit::One,
        |host, _, stack| item_in_tag(host, stack.item(), TOOL_RACK_TOOLS),
    );
}

/// A fancy crafter's tick: size the eighteen slots once, note the comparator
/// answer of its grid (`getRedstoneSignal`), and while powered craft once per
/// six ticks (`FancyCrafterBlock.getTicker` ticks only a powered one).
fn fancy_crafter_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let pos = event.pos;
    let mut changed = false;
    if event.entity.items.len() != FANCY_CRAFTER_SLOTS {
        event.entity.items.resize(FANCY_CRAFTER_SLOTS, None);
        changed = true;
    }
    let filled: Vec<bool> = event.entity.items[..FANCY_CRAFTER_GRID]
        .iter()
        .map(Option::is_some)
        .collect();
    note_signal(host, pos, fancy_crafter_signal(&filled));
    let Some(level) = level_in_place(&*host) else {
        if changed {
            *event.reply = BlockEntityTickReply::Changed;
        }
        return;
    };
    let powered = level.block_property(&*host, pos, "powered").as_deref() == Some("true");
    if powered
        && fancy_crafter_crafts(level.game_time(&*host).unwrap_or(0))
        && craft_once(host, level, pos, &mut event.entity.items)
    {
        changed = true;
    }
    if changed {
        *event.reply = BlockEntityTickReply::Changed;
    }
}

/// One auto-craft: match the 3 x 3 grid against the crafting recipes, push the
/// whole result out of the front (or drop it above), then consume one item per
/// filled cell (storage first) and put the remainders back.
///
/// Upstream inserts **one** item of the result per pass and only consumes the
/// grid once the result stack is empty, so a result of two or more inserts one
/// item per tick forever from an intact grid (a dupe). The port moves the whole
/// result and consumes the grid in the same pass (notes.md, upstream defect
/// fixed).
fn craft_once(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    items: &mut [Option<ItemStack>],
) -> bool {
    let grid: Vec<Option<ItemStack>> = items[..FANCY_CRAFTER_GRID].to_vec();
    if grid.iter().all(Option::is_none) {
        return false;
    }
    let Ok(crafting) = mod_api::Identifier::parse(CRAFTING_RECIPE_TYPE) else {
        return false;
    };
    let input = RecipeInput::Crafting {
        width: FANCY_CRAFTER_SIZE,
        height: FANCY_CRAFTER_SIZE,
        slots: grid.clone(),
    };
    let Ok(Some(matched)) = level.recipe_for(&*host, &crafting, &input) else {
        return false;
    };
    if matched.output.count() == 0 || !dispense(host, level, pos, matched.output.clone()) {
        return false;
    }
    // Upstream's post-craft loop: matching storage pays for a cell before the
    // cell loses its own item (the cell is refilled from storage).
    let grid_keys: Vec<Option<ItemKey>> = grid
        .iter()
        .map(|cell| cell.as_ref().map(ItemStack::item))
        .collect();
    let storage: Vec<(Option<ItemKey>, u32)> = items[FANCY_CRAFTER_RESULT + 1..]
        .iter()
        .map(|cell| {
            cell.as_ref()
                .map_or((None, 0), |stack| (Some(stack.item()), stack.count()))
        })
        .collect();
    let plan = fancy_crafter_consumption(&grid_keys, &storage);
    for (cell, count) in plan.grid.iter().enumerate() {
        shrink(&mut items[cell], *count);
    }
    for (slot, count) in plan.storage.iter().enumerate() {
        shrink(&mut items[FANCY_CRAFTER_RESULT + 1 + slot], *count);
    }
    // Remainders (a bucket after a cake, say): back into the emptied cell,
    // else out of the front, else above.
    for (cell, remainder) in matched.remainders.iter().enumerate() {
        let Some(remainder) = remainder else {
            continue;
        };
        if items.get(cell).is_some_and(Option::is_none) {
            items[cell] = Some(remainder.clone());
        } else if !dispense(host, level, pos, remainder.clone()) {
            drop_above(host, level, pos, remainder.clone());
        }
    }
    true
}

/// Remove `count` from the stack in `cell`, emptying it when it runs out.
fn shrink(cell: &mut Option<ItemStack>, count: u32) {
    if count == 0 {
        return;
    }
    if let Some(stack) = cell.take() {
        *cell = stack.shrink(count);
    }
}

/// Push `stack` into the container the crafter faces
/// (`BCUtil.getItemHandler(level, pos.relative(facing), facing.getOpposite())`),
/// or drop it above when that takes nothing and the space above is free. True
/// when the whole stack left the crafter.
fn dispense(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], stack: ItemStack) -> bool {
    if stack.count() == 0 {
        return true;
    }
    let facing = level
        .block_property(&*host, pos, "facing")
        .and_then(|id| Facing::from_id(&id))
        .unwrap_or(Facing::North);
    let [dx, dy, dz] = facing.step();
    let front = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
    let side = direction_of(facing.opposite());
    let handler = level.capability(&mut *host, &mod_api::ITEMS, front, Some(side));
    if let Some(handler) = handler {
        let resource = ItemResource::of(&stack);
        let count = stack.count();
        let moved = host
            .transaction(|host, tx| -> Result<u32, ()> {
                let moved = handler.insert_any(host, tx, &resource, count);
                if moved == count { Ok(moved) } else { Err(()) }
            })
            .unwrap_or(0);
        if moved == count {
            return true;
        }
    }
    drop_above(host, level, pos, stack)
}

/// Drop `stack` above `pos` when there is room there (upstream's
/// `getCollisionShape(...).isEmpty()` branch), playing the craft sound.
fn drop_above(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], stack: ItemStack) -> bool {
    let above = [pos[0], pos[1] + 1, pos[2]];
    let free = level.block_state(&*host, above).is_some_and(|state| {
        level
            .block_shape(&*host, state, above, BlockShapeKind::Collision)
            .is_some_and(|boxes| boxes.is_empty())
    });
    if !free {
        return false;
    }
    let spawned = level
        .spawn_item(
            host,
            f64::from(pos[0]) + 0.5,
            f64::from(pos[1]) + 1.0,
            f64::from(pos[2]) + 0.5,
            stack,
            10,
        )
        .is_ok();
    if spawned {
        let _ = level.play_sound(
            host,
            CRAFTER_CRAFT_SOUND,
            bell_center(above),
            SoundSource::Blocks,
            1.0,
            1.0,
        );
    }
    spawned
}

/// The `Direction` a horizontal facing names.
fn direction_of(facing: Facing) -> Direction {
    match facing {
        Facing::North => Direction::North,
        Facing::South => Direction::South,
        Facing::East => Direction::East,
        Facing::West => Direction::West,
    }
}

/// The state-property value of a boolean.
fn bool_id(value: bool) -> &'static str {
    if value { "true" } else { "false" }
}

/// A cookie jar's tick: the same eight-slot, capacity-one, tagged container
/// as the potion shelf's, with the cookie tag.
fn cookie_jar_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    filtered_tick(
        host,
        event,
        COOKIE_JAR_SLOTS,
        SlotLimit::One,
        |host, _, stack| item_in_tag(host, stack.item(), COOKIE_JAR_COOKIES),
    );
}

/// A disc rack's tick: the same nine-slot, capacity-one, tagged container as
/// the potion shelf's, with the disc tag.
fn disc_rack_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    filtered_tick(
        host,
        event,
        DISC_RACK_SLOTS,
        SlotLimit::One,
        |host, _, stack| item_in_tag(host, stack.item(), DISC_RACK_DISCS),
    );
}

/// A fancy armour stand's tick: four equipment slots, one item each, each
/// taking only the armour piece of its own equipment slot
/// (`FancyArmorStandBlockEntity.isValid`; the pin's container has no per-slot
/// filter or limit, so the tick is where both are enforced).
fn fancy_armor_stand_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    filtered_tick(
        host,
        event,
        FANCY_ARMOR_STAND_SLOTS,
        SlotLimit::One,
        |host, index, stack| {
            fancy_armor_stand_accepts(
                index,
                ItemResource::of(stack).equippable_slot(host).as_deref(),
            )
        },
    );
}

/// What a filtered slot does with an accepted stack of more than one item.
#[derive(Clone, Copy)]
enum SlotLimit {
    /// Keep one item and hand the rest back (upstream's `slotCapacity` 1).
    One,
    /// Keep the whole stack: the slot's capacity is the item's own maximum
    /// (upstream `BCBlockEntity`'s default, as the dinner plate's is).
    Stack,
}

/// A filtered container's tick, shared by every family whose slot rules the pin
/// cannot declare: size the slots once, hand back anything `accepted` refuses
/// (upstream's `isValid` refuses it at insert time), and apply `limit` to what
/// stays (the pin's container has no per-slot limit). The dinner plate passes
/// its `FOOD`-component test instead of a tag, and keeps a whole stack.
fn filtered_tick(
    host: &mut dyn ServerHost,
    event: &mut BlockEntityTickEvent<'_>,
    slots: usize,
    limit: SlotLimit,
    accepted: impl Fn(&dyn Host, usize, &ItemStack) -> bool,
) {
    let pos = event.pos;
    let mut changed = false;
    if event.entity.items.len() != slots {
        event.entity.items.resize(slots, None);
        changed = true;
    }
    let level = level_in_place(&*host);
    for index in 0..slots {
        let Some(stack) = event.entity.items[index].as_ref() else {
            continue;
        };
        if !accepted(&*host, index, stack) {
            let stack = event.entity.items[index].take();
            if let (Some(stack), Some(level)) = (stack, level) {
                eject(host, level, pos, stack);
            }
            changed = true;
            continue;
        }
        if matches!(limit, SlotLimit::One) && stack.count() > 1 {
            let Some(stack) = event.entity.items[index].take() else {
                continue;
            };
            let split = stack.split(1);
            event.entity.items[index] = split.taken;
            if let (Some(rest), Some(level)) = (split.remainder, level) {
                eject(host, level, pos, rest);
            }
            changed = true;
        }
    }
    if changed {
        *event.reply = BlockEntityTickReply::Changed;
    }
}

/// A label's tick: keep one item per slot (its block entity is three slots of
/// capacity one, any item), then note the light the stored blocks emit and ask
/// the light engine to re-read the cell when it changed
/// (`LabelBlock.getLightEmission` reads the block entity).
fn label_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    filtered_tick(
        host,
        event,
        crate::runtime::LABEL_SLOTS,
        SlotLimit::One,
        |_, _, _| true,
    );
    let mut levels = [0u8; crate::runtime::LABEL_SLOTS];
    for (index, stack) in event.entity.items.iter().take(levels.len()).enumerate() {
        if let Some(stack) = stack {
            levels[index] = stored_block_light(&*host, stack);
        }
    }
    note_label_light(host, event.pos, crate::runtime::label_light(levels));
}

/// The light one stored stack's block emits: its placed block's default state's
/// own light (`BlockState.getLightEmission`), 0 for a stack that places no block.
///
/// A stored label is 0 too: its state's own light is 0 (only its Part answers
/// more, and that answer is never read here, so there is no recursion).
fn stored_block_light(host: &dyn Host, stack: &ItemStack) -> u8 {
    use mod_api::HostBlockStates;

    let Some(block) = host.item_block(stack.item()) else {
        return 0;
    };
    let Some(state) = host.block_state_default(block) else {
        return 0;
    };
    host.block_states().light_emission(state).unwrap_or(0)
}

/// Notes a label's light, as its tick read it, and queues a light check of the
/// cell for `level_tick_post` when the answer changed (a check made inside the
/// block entity's own tick is reverted with the rest of its writes).
fn note_label_light(host: &mut dyn ServerHost, pos: [i32; 3], value: u8) {
    let dimension = host.dimension().to_owned();
    let Some(level) = host.level(&dimension) else {
        return;
    };
    let mut guard = core();
    let state = guard.get_or_insert_with(Core::default);
    let previous = state.label_light.insert((dimension, pos), value);
    if previous != Some(value) && !state.light_output.contains(&(level, pos)) {
        state.light_output.push((level, pos));
    }
}

// ---------------------------------------------------------------------------
// Opening the menu
// ---------------------------------------------------------------------------

/// A click on a bookcase or shelf opens its menu, as a chest's use does.
///
/// The engine's own plain-click path (`game.rs::open_menu` → `open_mod_menu`) does not
/// open a mod block's content menu at this pin — measured on this package: a vanilla
/// barrel beside a bookcase opens 27 slots from the same click and the bookcase opened
/// none. The proven route (`rftoolsstorage`, `functionalstorage`, both green in game) is
/// the mod asking for its own menu: `Player::open_menu` against the block entity
/// (`Player.openMenu(provider)`, what a block's `getMenuProvider` would do). Both sides
/// consume the click, so the held item's use is not predicted behind it; only the server
/// opens anything, and a refused open leaves the click to the game.
pub fn right_click_block(host: HostSide<'_>, event: &mut RightClickBlockEvent<'_>) -> Flow {
    if event.cancelled {
        return Flow::Continue;
    }
    let click = event.click;
    let HostSide::Server(server) = host else {
        // The client consumes it too, so a held item is not used behind the menu.
        *event.cancellation_result = InteractionResult::Success;
        return Flow::Cancel;
    };
    if click.hand != Hand::Main {
        return Flow::Continue;
    }
    let Some(level) = server.level(server.dimension()) else {
        return Flow::Continue;
    };
    let Some(block) = level.block(&*server, click.pos) else {
        return Flow::Continue;
    };
    // The display cases answer the use click with their open state and their
    // one slot (`AbstractDisplayCaseBlock.useItemOn` + `BCFacingInteractibleBlock`).
    if Family::of(&block.id(&*server)) == Some(Family::DisplayCase) {
        return display_case_click(server, level, click, event);
    }
    // The desk bell rings on an empty-hand use (`DeskBellBlock.useWithoutItem`)
    // and consumes the click, as upstream's SUCCESS does; with an item in hand
    // the item's own use runs and the click is left alone.
    if block.id(&*server) == DESK_BELL {
        let hand_empty = click.stack.is_none_or(|stack| stack.count() == 0);
        if !bell_rings_on_use(hand_empty) {
            return Flow::Continue;
        }
        let _ = level.play_sound(
            server,
            DESK_BELL_SOUND,
            bell_center(click.pos),
            SoundSource::Blocks,
            1.0,
            1.0,
        );
        *event.cancellation_result = InteractionResult::Success;
        return Flow::Cancel;
    }
    // The fancy lanterns answer the use click, never redstone
    // (`FancyLanternBlock`): an empty hand extinguishes a lit one
    // (`useItemOn`), and a firestarter relights an unlit one
    // (`getToolModifiedState` with `ItemAbilities.FIRESTARTER_LIGHT`).
    if Family::of(&block.id(&*server)) == Some(Family::Lantern) {
        let lit = level.block_property(&*server, click.pos, "lit").as_deref() == Some("true");
        let igniting = click
            .stack
            .is_some_and(|stack| stack.item().id(&*server) == FLINT_AND_STEEL);
        let next = if igniting {
            lantern_relit(lit)
        } else if click.stack.is_none_or(|stack| stack.count() == 0) {
            lantern_use(true, lit)
        } else {
            None
        };
        let Some(next) = next else {
            return Flow::Continue;
        };
        let value = if next { "true" } else { "false" };
        if !server.set_block_property(click.pos, "lit", value) {
            return Flow::Continue;
        }
        if !next {
            let _ = level.play_sound(
                server,
                CANDLE_EXTINGUISH,
                bell_center(click.pos),
                SoundSource::Blocks,
                1.0,
                1.0,
            );
        }
        *event.cancellation_result = InteractionResult::Success;
        return Flow::Cancel;
    }
    // The potion shelf answers a click on one of its cells with a swap of the
    // hand and that slot (`BCFacingInteractibleBlock.useItemOn`); an
    // inaccessible face, a miss between cells or a refused swap falls through
    // to the menu its use opens.
    if Family::of(&block.id(&*server)) == Some(Family::PotionShelf)
        && let Some(flow) = potion_shelf_click(server, level, click, event)
    {
        return flow;
    }
    // The disc rack answers a click on one of its nine slots the same way.
    if Family::of(&block.id(&*server)) == Some(Family::DiscRack)
        && let Some(flow) = disc_rack_click(server, level, click, event)
    {
        return flow;
    }
    // The tool racks answer a click on one of their four cells the same way,
    // but only from the face they face (`ToolRackBlock.canAccessFromDirection`).
    if Family::of(&block.id(&*server)) == Some(Family::ToolRack)
        && let Some(flow) = tool_rack_click(server, level, click, event)
    {
        return flow;
    }
    // The fancy signs: honeycomb waxes, an axe unwaxes, a named item flips,
    // and a click on a face the sign shows is accepted (the editor it opens
    // upstream is a client screen; the command replaces it).
    if Family::of(&block.id(&*server)) == Some(Family::FancySign)
        && let Some(flow) = fancy_sign_click(server, level, click, event)
    {
        return flow;
    }
    // The dinner plate answers a click with its one slot and its progress
    // (`DinnerPlateBlock.useItemOn`): food fills an empty plate, a filled one
    // is bitten, and the third bite eats the stored food. It opens no menu.
    if Family::of(&block.id(&*server)) == Some(Family::DinnerPlate) {
        return dinner_plate_click(server, level, click, event);
    }
    // The sword pedestal answers a click from any face but the bottom with a
    // swap of the hand and its one slot (`BCFacingInteractibleBlock.useItemOn`
    // + `BCUtil.swapItem`); it opens no menu.
    if Family::of(&block.id(&*server)) == Some(Family::SwordPedestal) {
        if !sword_pedestal_access(face_id(click.hit.face)) {
            return Flow::Continue;
        }
        let Some(entity) = server.block_entity(level, click.pos) else {
            return Flow::Continue;
        };
        if swap_filtered_slot(server, entity, click, 0, SWORD_PEDESTAL_SWORDS) {
            *event.cancellation_result = InteractionResult::Success;
            return Flow::Cancel;
        }
        return Flow::Continue;
    }
    // The typewriter answers a click: paper goes in, the finished page comes
    // out, and its client screen is replaced by the command.
    if Family::of(&block.id(&*server)) == Some(Family::Typewriter) {
        return typewriter_click(server, level, click, event);
    }
    // The labels: sneak opens the label's own menu; a plain click is forwarded
    // to the block behind it (`LabelBlock.useWithoutItem` forwards
    // `level.getBlockState(pos.offset(facing.getOpposite())).useWithoutItem(...)`).
    // The pin can forward a click only to a block entity's menu, so a block
    // behind without one gets nothing (notes.md, deviation).
    if Family::of(&block.id(&*server)) == Some(Family::Label) {
        let Some(player) = server.player(click.player) else {
            return Flow::Continue;
        };
        let sneaking = player.is_secondary_use_active(&*server).unwrap_or(false);
        if !sneaking {
            let facing = level
                .block_property(&*server, click.pos, "facing")
                .and_then(|id| Facing::from_id(&id));
            let Some(facing) = facing else {
                return Flow::Continue;
            };
            let behind = crate::runtime::label_forward(facing, click.pos);
            if let Some(entity) = server.block_entity(level, behind)
                && player.open_menu(server, entity).unwrap_or(false)
            {
                *event.cancellation_result = InteractionResult::Success;
                return Flow::Cancel;
            }
            // Upstream forwards the click to the block behind: when that
            // block answers PASS (stone, a block with no menu) nothing else
            // happens. Leaving `use_block` Default here would reach the
            // engine's own use of the label, which at `ee172b7` opens its
            // declared content menu (`world/items/use_hand.rs` opens a
            // content block's mod menu when its use returns Pass) - so deny
            // the block's use only: the label's menu stays shut while the
            // held item's own use (and a block item's placement) still runs,
            // as upstream's PASS does.
            *event.use_block = mod_api::TriState::False;
            return Flow::Continue;
        }
        // Sneaking: the menu below opens the label's own container.
    }
    // The fancy armour stands: the block entity lives on the lower half, so
    // every click (menu or equipment swap) resolves there
    // (`FancyArmorStandBlock.useWithoutItem`/`useItemOn`).
    if Family::of(&block.id(&*server)) == Some(Family::FancyArmorStand) {
        return fancy_armor_stand_click(server, level, click, event);
    }
    if slots(&block.id(&*server)).is_none() {
        return Flow::Continue;
    }
    // The printing table credits the book it binds to the player who opened it
    // (`PrintingTableBlock.useWithoutItem`), then opens its menu.
    crate::printing::note_opener(server, level, click);
    let Some(entity) = server.block_entity(level, click.pos) else {
        return Flow::Continue;
    };
    let Some(player) = server.player(click.player) else {
        return Flow::Continue;
    };
    if !player.open_menu(server, entity).unwrap_or(false) {
        return Flow::Continue;
    }
    *event.cancellation_result = InteractionResult::Success;
    Flow::Cancel
}

// ---------------------------------------------------------------------------
// The jar's open state
// ---------------------------------------------------------------------------

/// `CookieJarBlockEntity.startOpen`: a player's menu opened on the jar.
pub fn player_container_open(host: &mut dyn ServerHost, event: &mut PlayerContainerOpenEvent<'_>) {
    cookie_jar_opened(host, event.pos, event.dimension, event.menu, 1);
}

/// `CookieJarBlockEntity.stopOpen`: the menu closed.
pub fn player_container_close(
    host: &mut dyn ServerHost,
    event: &mut PlayerContainerCloseEvent<'_>,
) {
    cookie_jar_opened(host, event.pos, event.dimension, event.menu, -1);
}

/// Upstream's `ContainerOpenersCounter` for the cookie jar: the block's `open`
/// state is true exactly while at least one player has its menu open, and a
/// comparator beside it then answers 15 (`CookieJarBlock.getAnalogOutputSignal`).
/// The count is kept per `(dimension, pos)` so one player closing leaves it open
/// for another.
fn cookie_jar_opened(
    host: &mut dyn ServerHost,
    pos: Option<[i32; 3]>,
    dimension: &str,
    menu: &str,
    delta: isize,
) {
    let Some(pos) = pos else {
        return;
    };
    if !cookie_jar_menu(menu) {
        return;
    }
    let key = (dimension.to_owned(), pos);
    let count = {
        let mut guard = core();
        let state = guard.get_or_insert_with(Core::default);
        let count = state.openers.entry(key.clone()).or_insert(0);
        if delta >= 0 {
            *count += delta as usize;
        } else {
            *count = count.saturating_sub((-delta) as usize);
        }
        let count = *count;
        if count == 0 {
            state.openers.remove(&key);
        }
        count
    };
    let value = if count > 0 { "true" } else { "false" };
    let _ = host.set_block_property(pos, "open", value);
}

// ---------------------------------------------------------------------------
// The display case's click
// ---------------------------------------------------------------------------

/// A click on a display case, as upstream's `AbstractDisplayCaseBlock.useItemOn`
/// (open/close) then `BCFacingInteractibleBlock.useItemOn` (the slot swap) do it.
fn display_case_click(
    server: &mut dyn ServerHost,
    level: LevelRef,
    click: &BlockClick<'_>,
    event: &mut RightClickBlockEvent<'_>,
) -> Flow {
    let pos = click.pos;
    let wall = level
        .block(&*server, pos)
        .is_some_and(|block| block.id(&*server).contains("_wall_display_case"));
    let open = level.block_property(&*server, pos, "open").as_deref() == Some("true");
    let facing = match level.block_property(&*server, pos, "facing").as_deref() {
        Some("east") => Facing::East,
        Some("south") => Facing::South,
        Some("west") => Facing::West,
        _ => Facing::North,
    };
    let Some(player) = server.player(click.player) else {
        return Flow::Continue;
    };
    let sneaking = player.is_secondary_use_active(&*server).unwrap_or(false);
    let hand_empty = click.stack.is_none_or(|stack| stack.count() == 0);
    let entity = server.block_entity(level, pos);
    let slot_empty = entity
        .and_then(|entity| entity.item_slot(&*server, 0).ok().flatten())
        .is_none();
    let access = display_case_access(wall, facing, face_id(click.hit.face));
    match display_case_use(open, sneaking, hand_empty, slot_empty, access) {
        DisplayCaseAction::Toggle | DisplayCaseAction::Open | DisplayCaseAction::Close => {
            let next = !open;
            let value = if next { "true" } else { "false" };
            if !server.set_block_property(pos, "open", value) {
                return Flow::Continue;
            }
            let sound = if next {
                DISPLAY_CASE_OPEN_SOUND
            } else {
                DISPLAY_CASE_CLOSE_SOUND
            };
            let _ = level.play_sound(
                server,
                sound,
                bell_center(pos),
                SoundSource::Blocks,
                1.0,
                1.0,
            );
            *event.cancellation_result = InteractionResult::Success;
            Flow::Cancel
        }
        DisplayCaseAction::Swap => {
            let Some(entity) = entity else {
                return Flow::Continue;
            };
            if swap_display_case(server, entity, player, click) {
                *event.cancellation_result = InteractionResult::Success;
                Flow::Cancel
            } else {
                Flow::Continue
            }
        }
        DisplayCaseAction::Pass => Flow::Continue,
    }
}

/// The state-property spelling of a clicked face (`[0, 1, 0]` is `up`).
fn face_id(face: [i32; 3]) -> &'static str {
    match face {
        [0, 1, 0] => "up",
        [0, -1, 0] => "down",
        [0, 0, -1] => "north",
        [1, 0, 0] => "east",
        [0, 0, 1] => "south",
        _ => "west",
    }
}

/// Exchange the clicked hand with the display slot in one transaction
/// (`BCUtil.swapItem`): both writes land or neither does.
fn swap_display_case(
    server: &mut dyn ServerHost,
    entity: BlockEntityRef,
    player: PlayerRef,
    click: &BlockClick<'_>,
) -> bool {
    let hand_slot = match click.hand {
        Hand::Main => player.selected_slot(&*server).map(|slot| slot as u32),
        Hand::Off => Some(40),
    };
    let Some(hand_slot) = hand_slot else {
        return false;
    };
    let hand_stack = click.stack.cloned();
    let Ok(slot_stack) = entity.item_slot(&*server, 0) else {
        return false;
    };
    if hand_stack.is_none() && slot_stack.is_none() {
        return false;
    }
    server
        .transaction(|host, tx| -> Result<(), ()> {
            entity
                .set_item_slot(host, tx, 0, hand_stack.clone())
                .map_err(|_| ())?;
            player
                .set_inventory_slot(host, hand_slot, slot_stack.clone())
                .map_err(|_| ())?;
            Ok(())
        })
        .is_ok()
}

// ---------------------------------------------------------------------------
// The potion shelf's click
// ---------------------------------------------------------------------------

/// A click on a potion shelf cell, as `BCFacingInteractibleBlock.useItemOn`
/// does it: on an accessible face and a cell, the hand and that slot exchange.
/// Returns `None` when the click is not the shelf's (the menu then opens).
fn potion_shelf_click(
    server: &mut dyn ServerHost,
    level: LevelRef,
    click: &BlockClick<'_>,
    event: &mut RightClickBlockEvent<'_>,
) -> Option<Flow> {
    let facing = match level
        .block_property(&*server, click.pos, "facing")
        .as_deref()
    {
        Some("east") => Facing::East,
        Some("south") => Facing::South,
        Some("west") => Facing::West,
        _ => Facing::North,
    };
    if !potion_shelf_access(facing, face_id(click.hit.face)) {
        return None;
    }
    let slot = potion_shelf_slot(facing, click.hit.point, click.pos)?;
    let entity = server.block_entity(level, click.pos)?;
    if swap_filtered_slot(server, entity, click, slot, POTION_SHELF_POTIONS) {
        *event.cancellation_result = InteractionResult::Success;
        Some(Flow::Cancel)
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// The disc rack's click
// ---------------------------------------------------------------------------

/// A click on a disc rack slot, as `BCFacingInteractibleBlock.useItemOn` does
/// it: on an accessible face and a slot, the hand and that slot exchange.
/// Returns `None` when the click is not the rack's (the menu then opens).
fn disc_rack_click(
    server: &mut dyn ServerHost,
    level: LevelRef,
    click: &BlockClick<'_>,
    event: &mut RightClickBlockEvent<'_>,
) -> Option<Flow> {
    let wall = level
        .block(&*server, click.pos)
        .is_some_and(|block| block.id(&*server) == WALL_DISC_RACK);
    let facing = match level
        .block_property(&*server, click.pos, "facing")
        .as_deref()
    {
        Some("east") => Facing::East,
        Some("south") => Facing::South,
        Some("west") => Facing::West,
        _ => Facing::North,
    };
    if !disc_rack_access(wall, facing, face_id(click.hit.face)) {
        return None;
    }
    let slot = if wall {
        wall_disc_rack_slot(click.hit.point, click.pos)?
    } else {
        disc_rack_slot(facing, click.hit.point, click.pos)?
    };
    let entity = server.block_entity(level, click.pos)?;
    if swap_filtered_slot(server, entity, click, slot, DISC_RACK_DISCS) {
        *event.cancellation_result = InteractionResult::Success;
        Some(Flow::Cancel)
    } else {
        None
    }
}

/// A click on a fancy armour stand (`FancyArmorStandBlock.useWithoutItem`/
/// `useItemOn` over `BCFacingInteractibleBlock`): an empty-hand plain click
/// opens the lower half's menu, and a click carrying an item on a side face
/// swaps the hand with the equipment slot the hit height names. The upper
/// half's clicks resolve to the lower half, where the block entity lives.
fn fancy_armor_stand_click(
    server: &mut dyn ServerHost,
    level: LevelRef,
    click: &BlockClick<'_>,
    event: &mut RightClickBlockEvent<'_>,
) -> Flow {
    let half = level
        .block_property(&*server, click.pos, "half")
        .unwrap_or_else(|| "lower".to_owned());
    let lower = fancy_armor_stand_lower_pos(&half, click.pos);
    let face = face_id(click.hit.face);
    let hand_empty = click.stack.is_none_or(|stack| stack.count() == 0);
    if hand_empty {
        // A sneak click swaps the player's worn armour upstream (`BCFacingEntityBlock`
        // passes on a sneak); that half is not ported (notes.md), so it does nothing here.
        let sneaking = server
            .player(click.player)
            .and_then(|player| player.is_secondary_use_active(&*server))
            .unwrap_or(false);
        if sneaking {
            return Flow::Continue;
        }
        let Some(entity) = server.block_entity(level, lower) else {
            return Flow::Continue;
        };
        let Some(player) = server.player(click.player) else {
            return Flow::Continue;
        };
        if !player.open_menu(server, entity).unwrap_or(false) {
            return Flow::Continue;
        }
        *event.cancellation_result = InteractionResult::Success;
        return Flow::Cancel;
    }
    if !fancy_armor_stand_access(face) {
        return Flow::Continue;
    }
    let hit_y = click.hit.point[1] - f64::from(click.pos[1]);
    let slot = fancy_armor_stand_slot(&half, hit_y);
    let Some(entity) = server.block_entity(level, lower) else {
        return Flow::Continue;
    };
    if swap_equipment_slot(server, entity, click, slot) {
        *event.cancellation_result = InteractionResult::Success;
        return Flow::Cancel;
    }
    Flow::Continue
}

/// Exchange the clicked hand with the stand's equipment slot `slot` in one
/// transaction when the slot's rule allows it ([`capacity_one_swap`] against
/// a slotCapacity-1 handler whose `isValid` is the equipment type): both
/// writes land or neither does. `true` when swapped.
fn swap_equipment_slot(
    server: &mut dyn ServerHost,
    entity: BlockEntityRef,
    click: &BlockClick<'_>,
    slot: usize,
) -> bool {
    let Some(player) = server.player(click.player) else {
        return false;
    };
    let hand_slot = match click.hand {
        Hand::Main => player.selected_slot(&*server).map(|slot| slot as u32),
        Hand::Off => Some(40),
    };
    let Some(hand_slot) = hand_slot else {
        return false;
    };
    let hand_stack = click.stack.cloned();
    let hand_count = hand_stack.as_ref().map_or(0, ItemStack::count);
    let hand_allowed = match hand_stack.as_ref() {
        None => true,
        Some(stack) => {
            let equippable = ItemResource::of(stack).equippable_slot(&*server);
            fancy_armor_stand_accepts(slot, equippable.as_deref())
        }
    };
    let Ok(slot_stack) = entity.item_slot(&*server, slot as u32) else {
        return false;
    };
    if !capacity_one_swap(hand_count, hand_allowed, slot_stack.is_some()) {
        return false;
    }
    server
        .transaction(|host, tx| -> Result<(), ()> {
            entity
                .set_item_slot(host, tx, slot as u32, hand_stack.clone())
                .map_err(|_| ())?;
            player
                .set_inventory_slot(host, hand_slot, slot_stack.clone())
                .map_err(|_| ())?;
            Ok(())
        })
        .is_ok()
}

/// Exchange the clicked hand with `slot` in one transaction when
/// [`capacity_one_swap`] allows it (`BCUtil.swapItem` against a slotCapacity-1
/// filtered handler): both writes land or neither does. `true` when swapped.
fn swap_filtered_slot(
    server: &mut dyn ServerHost,
    entity: BlockEntityRef,
    click: &BlockClick<'_>,
    slot: usize,
    allowed: &str,
) -> bool {
    let Some(player) = server.player(click.player) else {
        return false;
    };
    let hand_slot = match click.hand {
        Hand::Main => player.selected_slot(&*server).map(|slot| slot as u32),
        Hand::Off => Some(40),
    };
    let Some(hand_slot) = hand_slot else {
        return false;
    };
    let hand_stack = click.stack.cloned();
    let hand_count = hand_stack.as_ref().map_or(0, ItemStack::count);
    let hand_allowed = hand_stack
        .as_ref()
        .is_none_or(|stack| item_in_tag(&*server, stack.item(), allowed));
    let Ok(slot_stack) = entity.item_slot(&*server, slot as u32) else {
        return false;
    };
    if !capacity_one_swap(hand_count, hand_allowed, slot_stack.is_some()) {
        return false;
    }
    server
        .transaction(|host, tx| -> Result<(), ()> {
            entity
                .set_item_slot(host, tx, slot as u32, hand_stack.clone())
                .map_err(|_| ())?;
            player
                .set_inventory_slot(host, hand_slot, slot_stack.clone())
                .map_err(|_| ())?;
            Ok(())
        })
        .is_ok()
}

// ---------------------------------------------------------------------------
// The tool rack's click
// ---------------------------------------------------------------------------

/// A click on a tool rack cell, as `BCFacingInteractibleBlock.useItemOn` does
/// it: on the facing side and a cell, the hand and that slot exchange.
/// Returns `None` when the click is not the rack's (the menu then opens).
fn tool_rack_click(
    server: &mut dyn ServerHost,
    level: LevelRef,
    click: &BlockClick<'_>,
    event: &mut RightClickBlockEvent<'_>,
) -> Option<Flow> {
    let facing = match level
        .block_property(&*server, click.pos, "facing")
        .as_deref()
    {
        Some("east") => Facing::East,
        Some("south") => Facing::South,
        Some("west") => Facing::West,
        _ => Facing::North,
    };
    if !tool_rack_access(facing, face_id(click.hit.face)) {
        return None;
    }
    let slot = tool_rack_slot(facing, click.hit.point, click.pos)?;
    let entity = server.block_entity(level, click.pos)?;
    if swap_filtered_slot(server, entity, click, slot, TOOL_RACK_TOOLS) {
        *event.cancellation_result = InteractionResult::Success;
        Some(Flow::Cancel)
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// The fancy sign's click
// ---------------------------------------------------------------------------

/// A click on a fancy sign, as `AbstractFancySignBlock.useItemOn` does it:
/// honeycomb waxes, an axe unwaxes, an item named `Dinnerbone`/`Grumm` flips it.
/// Upstream's empty-hand click opens the client screen; the command replaces
/// it here, so the click only accepts the face it would edit.
fn fancy_sign_click(
    server: &mut dyn ServerHost,
    level: LevelRef,
    click: &BlockClick<'_>,
    event: &mut RightClickBlockEvent<'_>,
) -> Option<Flow> {
    let waxed = level
        .block_property(&*server, click.pos, "waxed")
        .as_deref()
        == Some("true");
    let (honeycomb, axe) = match click.stack {
        Some(stack) => (
            item_in_tag(&*server, stack.item(), FANCY_SIGN_WAX),
            item_in_tag(&*server, stack.item(), "minecraft:axes"),
        ),
        None => (false, false),
    };
    if let Some(wax) = fancy_sign_wax(waxed, honeycomb, axe) {
        let value = if wax { "true" } else { "false" };
        if !server.set_block_property(click.pos, "waxed", value) {
            return None;
        }
        wear_wax_item(server, click, wax);
        *event.cancellation_result = InteractionResult::Success;
        return Some(Flow::Cancel);
    }
    let name = click
        .stack
        .and_then(|stack| stack.display_name_plain(&*server));
    if fancy_sign_flips(name.as_deref()) {
        let upside = level
            .block_property(&*server, click.pos, "upside_down")
            .as_deref()
            == Some("true");
        let value = if upside { "false" } else { "true" };
        server.set_block_property(click.pos, "upside_down", value);
        *event.cancellation_result = InteractionResult::Success;
        return Some(Flow::Cancel);
    }
    // The click on a face the sign shows: upstream opens the editor here
    // (client-side only, and not while waxed or sneaking); the command is the
    // port's editor.
    if click.stack.is_some_and(|stack| stack.count() > 0) {
        return None;
    }
    let sneaking = server
        .player(click.player)
        .and_then(|player| player.is_secondary_use_active(&*server))
        .unwrap_or(false);
    if waxed || sneaking {
        return None;
    }
    let wall = level
        .block_property(&*server, click.pos, "hanging")
        .is_none();
    let facing = level
        .block_property(&*server, click.pos, "facing")
        .and_then(|id| Facing::from_id(&id))?;
    fancy_sign_side(wall, facing, face_id(click.hit.face))?;
    *event.cancellation_result = InteractionResult::Success;
    Some(Flow::Cancel)
}

/// The item a waxing click spends: honeycomb shrinks by one, the axe takes one
/// damage (the pin exposes no maximum-damage read, so it does not break here).
fn wear_wax_item(server: &mut dyn ServerHost, click: &BlockClick<'_>, waxing: bool) {
    let Some(player) = server.player(click.player) else {
        return;
    };
    let hand_slot = match click.hand {
        Hand::Main => player.selected_slot(&*server).map(|slot| slot as u32),
        Hand::Off => Some(40),
    };
    let (Some(hand_slot), Some(stack)) = (hand_slot, click.stack.cloned()) else {
        return;
    };
    let next = if waxing {
        stack.shrink(1)
    } else {
        let mut damaged = stack;
        damaged.set_damage(damaged.damage() + 1);
        Some(damaged)
    };
    let _ = server.transaction(|host, _tx| -> Result<(), ()> {
        player
            .set_inventory_slot(host, hand_slot, next.clone())
            .map_err(|_| ())?;
        Ok(())
    });
}

// ---------------------------------------------------------------------------
// The dinner plate's click
// ---------------------------------------------------------------------------

/// A click on a dinner plate, as `DinnerPlateBlock.useItemOn` does it: a food
/// click fills an empty plate, any click on a filled one bites it, and the
/// third bite eats the stored food (feeding the player its nutrition) and
/// empties the plate. The `progress` state is the plate's readout, written
/// beside the slot.
fn dinner_plate_click(
    server: &mut dyn ServerHost,
    level: LevelRef,
    click: &BlockClick<'_>,
    event: &mut RightClickBlockEvent<'_>,
) -> Flow {
    let Some(entity) = server.block_entity(level, click.pos) else {
        return Flow::Continue;
    };
    let progress = level
        .block_property(&*server, click.pos, "progress")
        .and_then(|value| value.parse::<u8>().ok())
        .unwrap_or(0);
    let hand_food = click.stack.is_some_and(|stack| {
        has_component(&*server, stack, "minecraft:food")
            && has_component(&*server, stack, "minecraft:consumable")
    });
    let slot_stack = entity.item_slot(&*server, 0).ok().flatten();
    match dinner_plate_use(hand_food, slot_stack.is_some()) {
        DinnerPlateUse::Pass => Flow::Continue,
        DinnerPlateUse::Fill => {
            let Some(hand_stack) = click.stack.cloned() else {
                return Flow::Continue;
            };
            let Some(player) = server.player(click.player) else {
                return Flow::Continue;
            };
            let hand_slot = match click.hand {
                Hand::Main => player.selected_slot(&*server).map(|slot| slot as u32),
                Hand::Off => Some(40),
            };
            let Some(hand_slot) = hand_slot else {
                return Flow::Continue;
            };
            let split = hand_stack.split(1);
            let (Some(taken), remainder) = (split.taken, split.remainder) else {
                return Flow::Continue;
            };
            if server
                .transaction(|host, tx| -> Result<(), ()> {
                    entity
                        .set_item_slot(host, tx, 0, Some(taken.clone()))
                        .map_err(|_| ())?;
                    player
                        .set_inventory_slot(host, hand_slot, remainder)
                        .map_err(|_| ())?;
                    Ok(())
                })
                .is_err()
            {
                return Flow::Continue;
            }
            let _ = server.set_block_property(click.pos, "progress", "0");
            *event.cancellation_result = InteractionResult::Success;
            Flow::Cancel
        }
        DinnerPlateUse::Bite => {
            let (next, eaten) = dinner_plate_bite(progress);
            if eaten {
                if let Some(stack) = &slot_stack {
                    feed_player(server, click.player, stack);
                }
                if server
                    .transaction(|host, tx| -> Result<(), ()> {
                        entity.set_item_slot(host, tx, 0, None).map_err(|_| ())?;
                        Ok(())
                    })
                    .is_err()
                {
                    return Flow::Continue;
                }
            }
            let next = next.to_string();
            let _ = server.set_block_property(click.pos, "progress", &next);
            *event.cancellation_result = InteractionResult::Success;
            Flow::Cancel
        }
    }
}

/// `ItemStack.finishUsingItem`'s food half: the stored stack's `minecraft:food`
/// nutrition and saturation modifier reach the player's food data
/// (`FoodData.eat`), as eating it would. The consumable's effects, sound and
/// particles are not applied (notes.md, deviation).
fn feed_player(host: &mut dyn ServerHost, player_id: u128, stack: &ItemStack) {
    let Some(player) = host.player(player_id) else {
        return;
    };
    let Some((nutrition, saturation)) = food_of(&*host, stack) else {
        return;
    };
    if player.needs_food(&*host).unwrap_or(true) {
        player.feed(host, nutrition, saturation);
    }
}

/// A stack's effective `minecraft:food` component (the item's default or the
/// stack's own): its `nutrition` and `saturation` modifier.
fn food_of(host: &dyn Host, stack: &ItemStack) -> Option<(i32, f32)> {
    let id = ComponentId::new("minecraft:food")?;
    let food = ItemResource::of(stack).value(host, &id)?;
    let nutrition = match food.get("nutrition") {
        Some(Tag::Int(value)) => *value,
        Some(Tag::Byte(value)) => i32::from(*value),
        Some(Tag::Short(value)) => i32::from(*value),
        Some(Tag::Long(value)) => i32::try_from(*value).ok()?,
        _ => return None,
    };
    let saturation = match food.get("saturation") {
        Some(Tag::Float(bits)) => f32::from_bits(*bits),
        Some(Tag::Double(bits)) => f64::from_bits(*bits) as f32,
        Some(Tag::Int(value)) => *value as f32,
        _ => return None,
    };
    Some((nutrition, saturation))
}

/// Whether `stack` carries component `id` (its own or the item's default).
fn has_component(host: &dyn Host, stack: &ItemStack, id: &str) -> bool {
    let Some(id) = ComponentId::new(id) else {
        return false;
    };
    ItemResource::of(stack).value(host, &id).is_some()
}

/// Whether `stack` carries a `minecraft:food` component
/// (`DinnerPlateBlockEntity.isValid`).
fn stack_is_food(host: &dyn Host, stack: &ItemStack) -> bool {
    has_component(host, stack, "minecraft:food")
}

// ---------------------------------------------------------------------------
// The comparator reading
// ---------------------------------------------------------------------------

/// Notes a bookcase's comparator answer, and queues one neighbour refresh when it differs from the
/// last one (a load, a menu, a hopper).
fn note_signal(host: &mut dyn ServerHost, pos: [i32; 3], value: i32) {
    let dimension = host.dimension().to_owned();
    let Some(level) = host.level(&dimension) else {
        return;
    };
    let mut guard = core();
    let state = guard.get_or_insert_with(Core::default);
    let tick = state.tick;
    let previous = state
        .signal
        .insert((dimension, pos), Signal { value, seen: tick });
    if previous.map(|reading| reading.value) != Some(value) && !state.output.contains(&(level, pos))
    {
        state.output.push((level, pos));
    }
}

/// Notes a bookcase's enchanting-table bonus, as counted from its slots by its tick.
fn note_enchant(host: &mut dyn ServerHost, pos: [i32; 3], value: f32) {
    let dimension = host.dimension().to_owned();
    let mut guard = core();
    let state = guard.get_or_insert_with(Core::default);
    let tick = state.tick;
    state
        .enchant
        .insert((dimension, pos), EnchantReading { value, seen: tick });
}

/// After a level's tick pass: tell the neighbours of every bookcase whose answer changed to read it
/// again (`Level.updateNeighbourForOutputSignal`).
pub fn level_tick_post(host: HostSide<'_>, event: &mut LevelTickPostEvent) {
    let HostSide::Server(server) = host else {
        return;
    };
    let level = event.level;
    let positions = {
        let mut guard = core();
        let state = guard.get_or_insert_with(Core::default);
        let mut keep = Vec::new();
        let mut mine = Vec::new();
        for (entry_level, pos) in std::mem::take(&mut state.output) {
            if entry_level == level {
                mine.push(pos);
            } else {
                keep.push((entry_level, pos));
            }
        }
        state.output = keep;
        mine
    };
    for pos in positions {
        let Some(state) = level.block_state(&*server, pos) else {
            continue;
        };
        let _ = level.update_neighbors(server, pos, state, NeighbourUpdate::OutputSignal);
    }
    // The same pass for a label whose light answer changed: the check queues the
    // cell with the level's light edits, which a block entity's own tick cannot.
    let light_positions = {
        let mut guard = core();
        let state = guard.get_or_insert_with(Core::default);
        let mut keep = Vec::new();
        let mut mine = Vec::new();
        for (entry_level, pos) in std::mem::take(&mut state.light_output) {
            if entry_level == level {
                mine.push(pos);
            } else {
                keep.push((entry_level, pos));
            }
        }
        state.light_output = keep;
        mine
    };
    for pos in light_positions {
        let _ = level.check_light(server, pos);
    }
    // Age the comparator readings: the map is keyed by position, so it must not outlive the
    // bookcases that refresh it (a chunk unloaded for a while reads 0 anyway).
    let mut guard = core();
    let state = guard.get_or_insert_with(Core::default);
    state.tick = state.tick.wrapping_add(1);
    let tick = state.tick;
    state
        .signal
        .retain(|_, reading| tick.saturating_sub(reading.seen) < SIGNAL_LIFETIME);
    state
        .enchant
        .retain(|_, reading| tick.saturating_sub(reading.seen) < SIGNAL_LIFETIME);
}

// ---------------------------------------------------------------------------
// The desk bell's ring-out readout
// ---------------------------------------------------------------------------

/// Count the desk bell's own rings as the server sends them out.
///
/// `ctl events` reports no sound kinds, so the bell's emission is observed at
/// the game's own `PlayLevelSoundEvent`: every server sound not bound to an
/// entity is asked here before it goes out, ours included. The client asks
/// the same hook for the incoming packet, so only the server side counts —
/// that is the emission this mod asked for, counted once.
pub fn play_level_sound_at_position(
    host: HostSide<'_>,
    event: &mut PlayLevelSoundAtPositionEvent<'_>,
) -> Flow {
    if !matches!(host, HostSide::Server(_)) {
        return Flow::Continue;
    }
    if event.sound.namespace() != "bibliocraft" {
        return Flow::Continue;
    }
    let at = [
        event.position[0].floor() as i32,
        event.position[1].floor() as i32,
        event.position[2].floor() as i32,
    ];
    let mut guard = core();
    let state = guard.get_or_insert_with(Core::default);
    match event.sound.path() {
        "desk_bell" => {
            state.bell_rings += 1;
            state.bell_last = Some(at);
        }
        "clock_chime" => state.clock_chimes += 1,
        "clock_tick" => state.clock_ticks += 1,
        "clock_tock" => state.clock_tocks += 1,
        "typewriter_type" => state.typewriter_types += 1,
        "typewriter_chime" => state.typewriter_chimes += 1,
        "typewriter_add_paper" => state.typewriter_papers += 1,
        "typewriter_take_page" => state.typewriter_takes += 1,
        _ => {}
    }
    Flow::Continue
}

/// Register `/bibliocraft bell`, the ring-out readout's one command.
pub fn declare_bell_command(event: &mut RegisterCommandsEvent<'_>) {
    event.commands.push(Command::new("bibliocraft bell"));
}

/// Answer `/bibliocraft bell` with the counted rings: `BIBLIO_BELL rings=<n> last=<x>,<y>,<z>`.
pub fn run_bell_command(host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
    let mut literals = event.command.literals.iter().map(String::as_str);
    if literals.next() != Some("bibliocraft") || literals.next() != Some("bell") {
        return Flow::Continue;
    }
    let (rings, last) = {
        let guard = core();
        match guard.as_ref() {
            Some(state) => (state.bell_rings, state.bell_last),
            None => (0, None),
        }
    };
    let last = match last {
        Some([x, y, z]) => format!("{x},{y},{z}"),
        None => "none".to_owned(),
    };
    let _ = host.commands().feedback(Text::literal(format!(
        "BIBLIO_BELL rings={rings} last={last}"
    )));
    Flow::Cancel
}

// ---------------------------------------------------------------------------
// The clock's readout and trigger command
// ---------------------------------------------------------------------------

/// Register `/bibliocraft clock ...`: the clock's readout, and the trigger and
/// ticking-sound edits the client-only clock screen would make.
pub fn declare_clock_command(event: &mut RegisterCommandsEvent<'_>) {
    event
        .commands
        .push(Command::new("bibliocraft clock <pos:block_pos>"));
    event.commands.push(Command::new(
        "bibliocraft clock <pos:block_pos> trigger <hour:integer> <minute:integer> <sound:boolean> <redstone:boolean>",
    ));
    event.commands.push(Command::new(
        "bibliocraft clock <pos:block_pos> tick <enabled:boolean>",
    ));
    event
        .commands
        .push(Command::new("bibliocraft clock <pos:block_pos> clear"));
}

/// Answer `/bibliocraft clock ...`:
///
/// - plain: `BIBLIO_CLOCK pos=… time=… hour=… minute=… hands=… … triggers=… powered=… sounds=<tick>/<tock>/<chime>`
///   (the block entity's own time field, the hands computed from it, and the sounds the server played);
/// - `trigger h m sound redstone`: append a trigger row (the screen's add button);
/// - `tick <enabled>`: set the ticking sound (the screen's checkbox);
/// - `clear`: remove every trigger.
pub fn run_clock_command(host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
    let mut literals = event.command.literals.iter().map(String::as_str);
    if literals.next() != Some("bibliocraft") || literals.next() != Some("clock") {
        return Flow::Continue;
    }
    let sub = literals.next();
    let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
        return Flow::Cancel;
    };
    let mut pos = *pos;
    let dimension = event.command.dimension.id(host);
    let Some(dimension) = dimension else {
        return feedback(host, "BIBLIO_CLOCK error=unknown-dimension");
    };
    let Some(level) = host.level(&dimension) else {
        return feedback(host, "BIBLIO_CLOCK error=level-not-loaded");
    };
    let block = level
        .block(&*host, pos)
        .map(|block| block.id(&*host))
        .unwrap_or_default();
    let Some(kind) = ClockKind::of(&block) else {
        return feedback(
            host,
            &format!("BIBLIO_CLOCK error=not-a-clock block={block}"),
        );
    };
    // A grandfather's clock lives on its upper half; the lower redirects to it.
    let lower_half = kind.is_grandfather()
        && level.block_property(&*host, pos, "half").as_deref() == Some("lower");
    if lower_half {
        pos = [pos[0], pos[1] + 1, pos[2]];
    }
    match sub {
        Some("trigger") => {
            let hour = integer_argument(event, "hour").unwrap_or(-1);
            let minute = integer_argument(event, "minute").unwrap_or(-1);
            let sound = boolean_argument(event, "sound").unwrap_or(false);
            let redstone = boolean_argument(event, "redstone").unwrap_or(false);
            if !(0..24).contains(&hour) || !(0..60).contains(&minute) {
                return feedback(
                    host,
                    &format!("BIBLIO_CLOCK error=bad-time hour={hour} minute={minute}"),
                );
            }
            let Some(entity) = host.block_entity(level, pos) else {
                return feedback(host, "BIBLIO_CLOCK error=no-block-entity");
            };
            let data = entity.data(&*host).unwrap_or_default();
            let mut triggers = clock_triggers(&data);
            triggers.push((hour, minute, sound, redstone));
            triggers.sort_by_key(|&(h, m, _, _)| (h, m));
            let rows: Vec<Tag> = triggers
                .iter()
                .map(|&(h, m, s, r)| trigger_tag(h, m, s, r))
                .collect();
            let mut patch = Compound::new();
            patch.insert("triggers".into(), Tag::List(rows));
            match entity.merge_data(host, patch) {
                Ok(_) => feedback(
                    host,
                    &format!(
                        "BIBLIO_CLOCK trigger-added hour={hour} minute={minute} sound={sound} redstone={redstone} triggers={}",
                        triggers.len()
                    ),
                ),
                Err(_) => feedback(host, "BIBLIO_CLOCK error=write-refused"),
            }
        }
        Some("tick") => {
            let Some(enabled) = boolean_argument(event, "enabled") else {
                return Flow::Cancel;
            };
            let Some(entity) = host.block_entity(level, pos) else {
                return feedback(host, "BIBLIO_CLOCK error=no-block-entity");
            };
            let mut patch = Compound::new();
            patch.insert("tick".into(), Tag::Byte(if enabled { 1 } else { 0 }));
            match entity.merge_data(host, patch) {
                Ok(_) => feedback(host, &format!("BIBLIO_CLOCK tick={enabled}")),
                Err(_) => feedback(host, "BIBLIO_CLOCK error=write-refused"),
            }
        }
        Some("clear") => {
            let Some(entity) = host.block_entity(level, pos) else {
                return feedback(host, "BIBLIO_CLOCK error=no-block-entity");
            };
            let mut patch = Compound::new();
            patch.insert("triggers".into(), Tag::List(Vec::new()));
            match entity.merge_data(host, patch) {
                Ok(_) => feedback(host, "BIBLIO_CLOCK triggers=0"),
                Err(_) => feedback(host, "BIBLIO_CLOCK error=write-refused"),
            }
        }
        _ => {
            let Some(entity) = host.block_entity(level, pos) else {
                return feedback(host, "BIBLIO_CLOCK error=no-block-entity");
            };
            let data = entity.data(&*host).unwrap_or_default();
            let time = match nbt_get(&data, "last_time") {
                Some(Tag::Long(value)) => *value,
                _ => level
                    .clock_time(&*host)
                    .or_else(|| level.day_time(&*host))
                    .unwrap_or(0),
            };
            let powered = level.block_property(&*host, pos, "powered");
            let powered = powered.as_deref() == Some("true");
            let tick = nbt_bool(&data, "tick", true);
            let triggers = clock_triggers(&data);
            let hands = clock_hands_rotation(time);
            let (ticks, tocks, chimes) = {
                let guard = core();
                guard.as_ref().map_or((0, 0, 0), |state| {
                    (state.clock_ticks, state.clock_tocks, state.clock_chimes)
                })
            };
            feedback(
                host,
                &format!(
                    "BIBLIO_CLOCK pos={},{},{} block={block} time={time} hour={} minute={} hands={hands:.2} minute_hand={:.2} pendulum={:.2} tick={tick} triggers={} powered={powered} sounds={ticks}/{tocks}/{chimes}",
                    pos[0],
                    pos[1],
                    pos[2],
                    clock_hour_of_day(time),
                    clock_minute_of_hour(time),
                    clock_minute_rotation(hands),
                    clock_pendulum_rotation(time),
                    triggers.len()
                ),
            )
        }
    }
}

/// Send one feedback line and stop the command.
pub(crate) fn feedback(host: &mut dyn ServerHost, line: &str) -> Flow {
    let _ = host.commands().feedback(Text::literal(line));
    Flow::Cancel
}

/// An `integer` argument's value.
fn integer_argument(event: &RunModCommandEvent<'_>, name: &str) -> Option<i32> {
    match event.command.argument(name) {
        Some(CommandArgumentValue::Integer(value)) => Some(*value),
        _ => None,
    }
}

/// A `boolean` argument's value.
fn boolean_argument(event: &RunModCommandEvent<'_>, name: &str) -> Option<bool> {
    match event.command.argument(name) {
        Some(CommandArgumentValue::Boolean(value)) => Some(*value),
        _ => None,
    }
}

/// A `text` argument's value.
fn string_argument(event: &RunModCommandEvent<'_>, name: &str) -> Option<String> {
    match event.command.argument(name) {
        Some(CommandArgumentValue::String(value)) => Some(value.clone()),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// The typewriter's page, click and command
// ---------------------------------------------------------------------------

/// A typewriter's tick: the input takes paper only and the output holds one
/// page (`TypewriterBlockEntity.isValid`; the pin's container has no slot
/// filter or limit, so the tick is where they are enforced).
fn typewriter_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let pos = event.pos;
    let mut changed = false;
    if event.entity.items.len() != TYPEWRITER_SLOTS {
        event.entity.items.resize(TYPEWRITER_SLOTS, None);
        changed = true;
    }
    let level = level_in_place(&*host);
    if let Some(stack) = event.entity.items[TYPEWRITER_INPUT].as_ref()
        && !item_in_tag(&*host, stack.item(), TYPEWRITER_PAPER)
    {
        let stack = event.entity.items[TYPEWRITER_INPUT].take();
        if let (Some(stack), Some(level)) = (stack, level) {
            eject(host, level, pos, stack);
        }
        changed = true;
    }
    if let Some(stack) = event.entity.items[TYPEWRITER_OUTPUT].as_ref() {
        let is_page = stack.item().id(&*host) == TYPEWRITER_PAGE;
        let over_one = stack.count() > 1;
        if (!is_page || over_one)
            && let Some(level) = level
        {
            let stack = event.entity.items[TYPEWRITER_OUTPUT]
                .take()
                .expect("the slot was read as occupied above");
            if is_page {
                let split = stack.split(1);
                event.entity.items[TYPEWRITER_OUTPUT] = split.taken;
                if let Some(rest) = split.remainder {
                    eject(host, level, pos, rest);
                }
            } else {
                eject(host, level, pos, stack);
            }
            changed = true;
        }
    }
    if changed {
        *event.reply = BlockEntityTickReply::Changed;
    }
}

/// Fourteen empty lines, the page's initial value (`TypewriterPage.DEFAULT`).
fn blank_page_lines() -> Vec<String> {
    vec![String::new(); TYPEWRITER_MAX_LINES]
}

/// The page a typewriter's saved compound holds: its fourteen lines and the
/// next line to write (`TypewriterPage.CODEC`'s `lines` / `line` fields, under
/// the `page` key `TypewriterBlockEntity` saves them).
fn typewriter_page_of(nbt: &Compound) -> (Vec<String>, usize) {
    let mut lines = blank_page_lines();
    let Some(Tag::Compound(page)) = nbt_get(nbt, TYPEWRITER_PAGE_KEY) else {
        return (lines, 0);
    };
    if let Some(Tag::List(entries)) = nbt_get(page, "lines") {
        for (index, entry) in entries.iter().take(TYPEWRITER_MAX_LINES).enumerate() {
            if let Tag::String(text) = entry {
                lines[index] = text.to_string_lossy().to_string();
            }
        }
    }
    let line = usize::try_from(nbt_int(page, "line", 0))
        .unwrap_or(0)
        .min(TYPEWRITER_MAX_LINES);
    (lines, line)
}

/// The saved page value: its lines and next line, `TypewriterPage.CODEC`'s
/// shape (`lines` a list of strings, `line` an int).
fn typewriter_page_tag(lines: &[String], line: usize) -> Tag {
    Tag::Compound(Compound::from([
        (
            "lines".into(),
            Tag::List(
                lines
                    .iter()
                    .map(|text| Tag::String(text.as_str().into()))
                    .collect(),
            ),
        ),
        ("line".into(), Tag::Int(i32::try_from(line).unwrap_or(0))),
    ]))
}

/// The `minecraft:custom_data` value a written page carries. Upstream puts the
/// page in its own `TypewriterPage` data component; a mod's own component type
/// cannot be registered at this pin, so the same compound rides vanilla's
/// `custom_data` under the mod's key.
fn typewriter_page_data(lines: &[String], line: usize) -> Tag {
    Tag::Compound(Compound::from([(
        TYPEWRITER_PAGE_DATA.into(),
        typewriter_page_tag(lines, line),
    )]))
}

/// The page a stack carries, if it is a written typewriter page:
/// `(lines, line)` read from its `minecraft:custom_data`.
pub(crate) fn typewriter_page_on(stack: &ItemStack) -> Option<(Vec<String>, usize)> {
    let patch = stack.components()?.as_nbt();
    let Some(Tag::Compound(custom)) = nbt_get(patch, "minecraft:custom_data") else {
        return None;
    };
    let Some(Tag::Compound(page)) = nbt_get(custom, TYPEWRITER_PAGE_DATA) else {
        return None;
    };
    let mut lines = Vec::new();
    if let Some(Tag::List(entries)) = nbt_get(page, "lines") {
        for entry in entries {
            let Tag::String(text) = entry else {
                return None;
            };
            lines.push(text.to_string_lossy().to_string());
        }
    }
    let line = usize::try_from(nbt_int(page, "line", 0)).ok()?;
    Some((lines, line))
}

// ---------------------------------------------------------------------------
// The clipboard's content, command and break
// ---------------------------------------------------------------------------

/// The saved shape of a clipboard's content (`ClipboardContent.CODEC`): the
/// title, the active page and the pages, each nine checkboxes and nine lines.
fn clipboard_content_value(content: &ClipboardContent) -> Tag {
    let pages: Vec<Tag> = content
        .pages
        .iter()
        .map(|page| {
            Tag::Compound(Compound::from([
                (
                    "checkboxes".into(),
                    Tag::List(
                        page.checkboxes
                            .iter()
                            .map(|state| Tag::String(state.id().into()))
                            .collect(),
                    ),
                ),
                (
                    "lines".into(),
                    Tag::List(
                        page.lines
                            .iter()
                            .map(|line| Tag::String(line.as_str().into()))
                            .collect(),
                    ),
                ),
            ]))
        })
        .collect();
    Tag::Compound(Compound::from([
        ("title".into(), Tag::String(content.title.as_str().into())),
        (
            "active".into(),
            Tag::Int(i32::try_from(content.active).unwrap_or(0)),
        ),
        ("pages".into(), Tag::List(pages)),
    ]))
}

/// The block-entity patch a clipboard's content saves as: the content under
/// [`CLIPBOARD_CONTENT_KEY`] (`ClipboardBlockEntity.saveAdditional`).
pub(crate) fn clipboard_content_tag(content: &ClipboardContent) -> Compound {
    Compound::from([(
        CLIPBOARD_CONTENT_KEY.into(),
        clipboard_content_value(content),
    )])
}

/// A clipboard content read from `data` under `key`, made whole (a missing or
/// mistyped field is its default, as the codec's optional reads do).
fn clipboard_content_from(data: &Compound, key: &str) -> ClipboardContent {
    let Some(Tag::Compound(content)) = nbt_get(data, key) else {
        return ClipboardContent::default_content();
    };
    let title = match nbt_get(content, "title") {
        Some(Tag::String(text)) => text.to_string_lossy().to_string(),
        _ => String::new(),
    };
    let active = usize::try_from(nbt_int(content, "active", 0)).unwrap_or(0);
    let mut pages = Vec::new();
    if let Some(Tag::List(entries)) = nbt_get(content, "pages") {
        for entry in entries {
            let Tag::Compound(page) = entry else {
                continue;
            };
            let mut checkboxes = Vec::new();
            if let Some(Tag::List(states)) = nbt_get(page, "checkboxes") {
                for state in states {
                    let Tag::String(name) = state else {
                        continue;
                    };
                    checkboxes.push(
                        CheckboxState::from_id(&name.to_string_lossy())
                            .unwrap_or(CheckboxState::Empty),
                    );
                }
            }
            let mut lines = Vec::new();
            if let Some(Tag::List(texts)) = nbt_get(page, "lines") {
                for text in texts {
                    let Tag::String(line) = text else {
                        continue;
                    };
                    lines.push(line.to_string_lossy().to_string());
                }
            }
            pages.push(ClipboardPage::new(checkboxes, lines));
        }
    }
    ClipboardContent::new(title, active, pages)
}

/// The content a placed clipboard's block entity holds, from its saved data.
pub(crate) fn clipboard_content_of(data: &Compound) -> ClipboardContent {
    clipboard_content_from(data, CLIPBOARD_CONTENT_KEY)
}

/// The content a clipboard item carries, from its `minecraft:custom_data`.
pub(crate) fn clipboard_content_on(stack: &ItemStack) -> Option<ClipboardContent> {
    let patch = stack.components()?.as_nbt();
    let Some(Tag::Compound(custom)) = nbt_get(patch, "minecraft:custom_data") else {
        return None;
    };
    nbt_get(custom, CLIPBOARD_CONTENT_DATA)?;
    Some(clipboard_content_from(custom, CLIPBOARD_CONTENT_DATA))
}

/// The `minecraft:custom_data` patch a clipboard item carries: the content
/// under [`CLIPBOARD_CONTENT_DATA`], merged over the stack's existing custom
/// data.
fn clipboard_item_patch(stack: &ItemStack, content: &ClipboardContent) -> Compound {
    let mut custom = match stack
        .components()
        .map(|components| components.as_nbt())
        .and_then(|nbt| nbt_get(nbt, "minecraft:custom_data"))
    {
        Some(Tag::Compound(existing)) => existing.clone(),
        _ => Compound::new(),
    };
    custom.insert(
        CLIPBOARD_CONTENT_DATA.into(),
        clipboard_content_value(content),
    );
    Compound::from([("minecraft:custom_data".into(), Tag::Compound(custom))])
}

/// A broken clipboard's content goes with its dropped item
/// (`ClipboardBlockEntity`'s implicit component and the loot table's
/// `copy_components` from `block_entity`; the pin applies that to vanilla block
/// entities only, so the drop is edited here, the route `rftoolsutility`
/// proved). The clipboard's loot table is the only source of drops for it, so
/// every drop of the block carries the content.
pub fn block_drops(level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
    let Some(block) = level.state_block(event.state) else {
        return Flow::Continue;
    };
    if Family::of(block) != Some(Family::Clipboard) {
        return Flow::Continue;
    }
    let Some(entity) = event.block_entity else {
        return Flow::Continue;
    };
    let Some(data) = level.block_entity_data(entity) else {
        return Flow::Continue;
    };
    let content = clipboard_content_of(&data);
    if content == ClipboardContent::default_content() {
        return Flow::Continue;
    }
    for drop in event.drops.iter_mut() {
        let patch = clipboard_item_patch(&drop.stack, &content);
        let _ = drop.stack.apply_components(&patch);
    }
    Flow::Continue
}

/// Register `/bibliocraft clipboard ...`: the placed block's readout and the
/// edits the client clipboard screen would make on the held item.
pub fn declare_clipboard_command(event: &mut RegisterCommandsEvent<'_>) {
    event
        .commands
        .push(Command::new("bibliocraft clipboard <pos:block_pos>"));
    event
        .commands
        .push(Command::new("bibliocraft clipboard held"));
    event
        .commands
        .push(Command::new("bibliocraft clipboard held title <text:text>"));
    event.commands.push(Command::new(
        "bibliocraft clipboard held line <line:integer> <text:text>",
    ));
    event.commands.push(Command::new(
        "bibliocraft clipboard held box <line:integer>",
    ));
    event
        .commands
        .push(Command::new("bibliocraft clipboard held next"));
    event
        .commands
        .push(Command::new("bibliocraft clipboard held prev"));
}

/// Answer `/bibliocraft clipboard ...`:
///
/// - `<pos>`: `BIBLIO_CLIPBOARD from=block pos=… block=… title=… active=… pages=…`;
/// - `held`: the same summary of the held item;
/// - `held title <text>`, `held line <n> <text>`, `held box <n>`, `held next`,
///   `held prev`: the edit the clipboard screen would make, written back to the
///   held item's slot, then the summary.
pub fn run_clipboard_command(
    host: &mut dyn ServerHost,
    event: &mut RunModCommandEvent<'_>,
) -> Flow {
    let mut literals = event.command.literals.iter().map(String::as_str);
    if literals.next() != Some("bibliocraft") || literals.next() != Some("clipboard") {
        return Flow::Continue;
    }
    let sub = literals.next();
    if sub == Some("held") {
        return clipboard_held_command(host, event, literals.next());
    }
    let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
        return Flow::Cancel;
    };
    let pos = *pos;
    let Some(dimension) = event.command.dimension.id(host) else {
        return feedback(host, "BIBLIO_CLIPBOARD error=unknown-dimension");
    };
    let Some(level) = host.level(&dimension) else {
        return feedback(host, "BIBLIO_CLIPBOARD error=level-not-loaded");
    };
    let block = level
        .block(&*host, pos)
        .map(|block| block.id(&*host))
        .unwrap_or_default();
    if Family::of(&block) != Some(Family::Clipboard) {
        return feedback(
            host,
            &format!("BIBLIO_CLIPBOARD error=not-a-clipboard block={block}"),
        );
    }
    let Some(entity) = host.block_entity(level, pos) else {
        return feedback(host, "BIBLIO_CLIPBOARD error=no-block-entity");
    };
    let data = entity.data(&*host).unwrap_or_default();
    let content = clipboard_content_of(&data);
    feedback(
        host,
        &format!(
            "BIBLIO_CLIPBOARD from=block pos={},{},{} block={block} {}",
            pos[0],
            pos[1],
            pos[2],
            content.summary()
        ),
    )
}

/// The `held` half of `/bibliocraft clipboard`: read the main-hand item, make
/// the named edit, write it back.
fn clipboard_held_command(
    host: &mut dyn ServerHost,
    event: &mut RunModCommandEvent<'_>,
    edit: Option<&str>,
) -> Flow {
    let (player, slot, stack) = match clipboard_held(host) {
        Ok(found) => found,
        Err(reason) => return feedback(host, &format!("BIBLIO_CLIPBOARD error={reason}")),
    };
    let mut content =
        clipboard_content_on(&stack).unwrap_or_else(ClipboardContent::default_content);
    match edit {
        None => {}
        Some("title") => {
            let text = string_argument(event, "text").unwrap_or_default();
            content = content.set_title(&text);
        }
        Some("line") => {
            let line = usize::try_from(integer_argument(event, "line").unwrap_or(-1))
                .unwrap_or(usize::MAX);
            let text = string_argument(event, "text").unwrap_or_default();
            match content.set_line(line, &text) {
                Some(next) => content = next,
                None => {
                    return feedback(
                        host,
                        &format!(
                            "BIBLIO_CLIPBOARD error=line-out-of-range line={line} max={CLIPBOARD_MAX_LINES}"
                        ),
                    );
                }
            }
        }
        Some("box") => {
            let line = usize::try_from(integer_argument(event, "line").unwrap_or(-1))
                .unwrap_or(usize::MAX);
            match content.cycle_checkbox(line) {
                Some(next) => content = next,
                None => {
                    return feedback(
                        host,
                        &format!(
                            "BIBLIO_CLIPBOARD error=line-out-of-range line={line} max={CLIPBOARD_MAX_LINES}"
                        ),
                    );
                }
            }
        }
        Some("next") => content = content.next_page(),
        Some("prev") => content = content.prev_page(),
        _ => {}
    }
    if edit.is_some() {
        let patch = clipboard_item_patch(&stack, &content);
        let mut written = stack.clone();
        if written.apply_components(&patch).is_err() {
            return feedback(host, "BIBLIO_CLIPBOARD error=write-refused");
        }
        if player
            .set_inventory_slot(host, slot, Some(written))
            .is_err()
        {
            return feedback(host, "BIBLIO_CLIPBOARD error=slot-refused");
        }
    }
    feedback(
        host,
        &format!(
            "BIBLIO_CLIPBOARD from=held slot={slot} {}",
            content.summary()
        ),
    )
}

/// The player's main-hand clipboard: the player, the slot and the stack, or
/// the exact reason the command cannot run.
fn clipboard_held(host: &mut dyn ServerHost) -> Result<(PlayerRef, u32, ItemStack), String> {
    let Some(player) = host.players().acting_player() else {
        return Err("no-player".to_owned());
    };
    let Some(slot) = player.selected_slot(&*host) else {
        return Err("no-selected-slot".to_owned());
    };
    let stack = player
        .inventory_slots(&*host)
        .unwrap_or_default()
        .into_iter()
        .find(|(index, _)| *index == slot as u32)
        .map(|(_, stack)| stack);
    match stack {
        Some(stack) if stack.item().id(&*host) == CLIPBOARD => Ok((player, slot as u32, stack)),
        Some(stack) => Err(format!("not-a-clipboard item={}", stack.item().id(&*host))),
        None => Err("empty-hand".to_owned()),
    }
}

/// The first `max` characters of `text` (`TypewriterPage.MAX_LINE_LENGTH`).
fn truncate_chars(text: &str, max: usize) -> String {
    text.chars().take(max).collect()
}

/// The typed lines up to `line`, joined for the readout.
fn filled_lines(lines: &[String], line: usize) -> String {
    lines
        .iter()
        .take(line)
        .cloned()
        .collect::<Vec<_>>()
        .join("|")
}

/// A stack's `id x count`, or `none` for an empty slot.
fn stack_summary(host: &dyn Host, stack: Option<&ItemStack>) -> String {
    match stack {
        Some(stack) => format!("{}x{}", stack.item().id(host), stack.count()),
        None => "none".to_owned(),
    }
}

/// A click on a typewriter, as `TypewriterBlock.useItemOn` (paper in) and
/// `useWithoutItem` (the page out, or the no-paper message) do it. The screen
/// a click would open is client-only and not ported, so `/bibliocraft
/// typewriter` is the interface; the click leaves that case to the game.
fn typewriter_click(
    server: &mut dyn ServerHost,
    level: LevelRef,
    click: &BlockClick<'_>,
    event: &mut RightClickBlockEvent<'_>,
) -> Flow {
    let Some(entity) = server.block_entity(level, click.pos) else {
        return Flow::Continue;
    };
    if let Some(stack) = click.stack {
        if !item_in_tag(&*server, stack.item(), TYPEWRITER_PAPER) {
            return Flow::Continue;
        }
        let Ok(input) = entity.item_slot(&*server, TYPEWRITER_INPUT as u32) else {
            return Flow::Continue;
        };
        let same_item = input.as_ref().is_some_and(|slot| slot.same_item(stack));
        let count = input.as_ref().map_or(0, ItemStack::count);
        // The input slot takes only `#bibliocraft:typewriter_paper` (paper,
        // whose vanilla max stack size is 64).
        let max = TYPEWRITER_PAPER_MAX_STACK;
        if !typewriter_inserts(input.is_none(), same_item, count, max) {
            *event.cancellation_result = InteractionResult::Fail;
            return Flow::Cancel;
        }
        let Some(player) = server.player(click.player) else {
            return Flow::Continue;
        };
        let hand_slot = match click.hand {
            Hand::Main => player.selected_slot(&*server).map(|slot| slot as u32),
            Hand::Off => Some(40),
        };
        let Some(hand_slot) = hand_slot else {
            return Flow::Continue;
        };
        let hand_stack = stack.clone();
        let split = hand_stack.split(1);
        let (Some(taken), remainder) = (split.taken, split.remainder) else {
            return Flow::Continue;
        };
        let merged = match input {
            Some(mut slot_stack) => {
                if slot_stack.grow(1).is_err() {
                    return Flow::Continue;
                }
                Some(slot_stack)
            }
            None => Some(taken),
        };
        if server
            .transaction(|host, tx| -> Result<(), ()> {
                entity
                    .set_item_slot(host, tx, TYPEWRITER_INPUT as u32, merged.clone())
                    .map_err(|_| ())?;
                player
                    .set_inventory_slot(host, hand_slot, remainder)
                    .map_err(|_| ())?;
                Ok(())
            })
            .is_err()
        {
            return Flow::Continue;
        }
        let _ = level.play_sound(
            server,
            TYPEWRITER_ADD_PAPER_SOUND,
            bell_center(click.pos),
            SoundSource::Blocks,
            1.0,
            1.0,
        );
        *event.cancellation_result = InteractionResult::Success;
        return Flow::Cancel;
    }
    let Ok(output) = entity.item_slot(&*server, TYPEWRITER_OUTPUT as u32) else {
        return Flow::Continue;
    };
    if let Some(page) = output {
        // `takeOutput`: the slot empties first (one transaction), then the page
        // goes to the player and the page and paper state reset.
        if server
            .transaction(|host, tx| -> Result<(), ()> {
                entity
                    .set_item_slot(host, tx, TYPEWRITER_OUTPUT as u32, None)
                    .map_err(|_| ())?;
                Ok(())
            })
            .is_err()
        {
            return Flow::Continue;
        }
        let placed = give_to_player(server, click.player, page.clone());
        if !placed && let Some(level) = level_in_place(&*server) {
            eject(server, level, click.pos, page);
        }
        let blank = blank_page_lines();
        let mut patch = Compound::new();
        patch.insert(TYPEWRITER_PAGE_KEY.into(), typewriter_page_tag(&blank, 0));
        let _ = entity.merge_data(server, patch);
        let _ = server.set_block_property(click.pos, "paper", "0");
        let _ = level.play_sound(
            server,
            TYPEWRITER_TAKE_PAGE_SOUND,
            bell_center(click.pos),
            SoundSource::Blocks,
            1.0,
            1.0,
        );
        *event.cancellation_result = InteractionResult::Success;
        return Flow::Cancel;
    }
    let Ok(input) = entity.item_slot(&*server, TYPEWRITER_INPUT as u32) else {
        return Flow::Continue;
    };
    if input.is_none() {
        if let Some(player) = server.player(click.player) {
            let _ = player.action_bar(
                server,
                Text::literal("You must insert paper before you can start typing!"),
            );
        }
        *event.cancellation_result = InteractionResult::Success;
        return Flow::Cancel;
    }
    // The screen would open here upstream; the command is its replacement.
    Flow::Continue
}

/// Put `stack` in the player's first free inventory slot (0..36), as
/// `Player.addItem` does; `false` when every slot is full.
fn give_to_player(host: &mut dyn ServerHost, player_id: u128, stack: ItemStack) -> bool {
    let Some(player) = host.player(player_id) else {
        return false;
    };
    let occupied: Vec<u32> = player
        .inventory_slots(&*host)
        .unwrap_or_default()
        .into_iter()
        .map(|(slot, _)| slot)
        .collect();
    let Some(free) = (0..36).find(|slot| !occupied.contains(slot)) else {
        return false;
    };
    player.set_inventory_slot(host, free, Some(stack)).is_ok()
}

/// Register `/bibliocraft label <pos>`: the label's readout - its block and
/// every light answer its Part's tick has cached.
pub fn declare_label_command(event: &mut RegisterCommandsEvent<'_>) {
    event
        .commands
        .push(Command::new("bibliocraft label <pos:block_pos>"));
}

/// Answer `/bibliocraft label <pos>`: `BIBLIO_LABEL pos=… dim=… block=… lightmap=…`.
///
/// The light map is the glue's whole cache (`dimension@[x,y,z]=level`), so a
/// reading of the dynamic-light path names both the answer and the key it was
/// stored under. The slots are read through the open menu (`ctl screen`).
pub fn run_label_command(host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
    let mut literals = event.command.literals.iter().map(String::as_str);
    if literals.next() != Some("bibliocraft") || literals.next() != Some("label") {
        return Flow::Continue;
    }
    let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
        return Flow::Cancel;
    };
    let pos = *pos;
    let Some(dimension) = event.command.dimension.id(host) else {
        return feedback(host, "BIBLIO_LABEL error=unknown-dimension");
    };
    let Some(level) = host.level(&dimension) else {
        return feedback(host, "BIBLIO_LABEL error=no-level");
    };
    let block = match level.block(&*host, pos) {
        Some(block) => block.id(&*host),
        None => "none".to_owned(),
    };
    let lightmap = {
        let guard = core();
        let mut entries: Vec<String> = Vec::new();
        if let Some(state) = guard.as_ref() {
            for ((dim, pos), value) in &state.label_light {
                entries.push(format!("{dim}@[{},{},{}]={value}", pos[0], pos[1], pos[2]));
            }
        }
        entries.sort();
        if entries.is_empty() {
            "none".to_owned()
        } else {
            entries.join(",")
        }
    };
    feedback(
        host,
        &format!(
            "BIBLIO_LABEL pos={},{},{} dim={} block={} lightmap={}",
            pos[0], pos[1], pos[2], dimension, block, lightmap
        ),
    )
}

/// Register `/bibliocraft sign ...`: the fancy sign's readout and the edits
/// its client screen would make (the screen is not ported).
pub fn declare_sign_command(event: &mut RegisterCommandsEvent<'_>) {
    event
        .commands
        .push(Command::new("bibliocraft sign <pos:block_pos>"));
    event.commands.push(Command::new(
        "bibliocraft sign <pos:block_pos> set <side:word> <line:integer> <text:text>",
    ));
    event.commands.push(Command::new(
        "bibliocraft sign <pos:block_pos> clear <side:word>",
    ));
}

/// Answer `/bibliocraft sign ...`:
///
/// - plain: `BIBLIO_SIGN pos=… block=… waxed=… upside_down=… front=… back=…`;
/// - `set <side> <line> <text>`: write one line of one face (the screen's
///   text area);
/// - `clear <side>`: blank one face.
pub fn run_sign_command(host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
    let mut literals = event.command.literals.iter().map(String::as_str);
    if literals.next() != Some("bibliocraft") || literals.next() != Some("sign") {
        return Flow::Continue;
    }
    let sub = literals.next();
    let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
        return Flow::Cancel;
    };
    let pos = *pos;
    let Some(dimension) = event.command.dimension.id(host) else {
        return feedback(host, "BIBLIO_SIGN error=unknown-dimension");
    };
    let Some(level) = host.level(&dimension) else {
        return feedback(host, "BIBLIO_SIGN error=level-not-loaded");
    };
    let block = level
        .block(&*host, pos)
        .map(|block| block.id(&*host))
        .unwrap_or_default();
    if Family::of(&block) != Some(Family::FancySign) {
        return feedback(
            host,
            &format!("BIBLIO_SIGN error=not-a-fancy-sign block={block}"),
        );
    }
    let Some(entity) = host.block_entity(level, pos) else {
        return feedback(host, "BIBLIO_SIGN error=no-block-entity");
    };
    let data = entity.data(&*host).unwrap_or_default();
    let (mut front, mut back) = fancy_sign_faces_of(&data);
    match sub {
        Some("set") => {
            let side_name = string_argument(event, "side").unwrap_or_default();
            let Some(side) = FancySignSide::from_id(&side_name) else {
                return feedback(
                    host,
                    &format!("BIBLIO_SIGN error=unknown-side side={side_name}"),
                );
            };
            let line = usize::try_from(integer_argument(event, "line").unwrap_or(-1))
                .unwrap_or(usize::MAX);
            let text = string_argument(event, "text").unwrap_or_default();
            let face = match side {
                FancySignSide::Front => &mut front,
                FancySignSide::Back => &mut back,
            };
            if !fancy_sign_write(face, line, &text) {
                return feedback(
                    host,
                    &format!(
                        "BIBLIO_SIGN error=line-out-of-range line={line} max={FANCY_SIGN_LINES}"
                    ),
                );
            }
            let mut patch = Compound::new();
            patch.insert(side.key().into(), fancy_sign_face_tag(face));
            if entity.merge_data(host, patch).is_err() {
                return feedback(host, "BIBLIO_SIGN error=write-refused");
            }
        }
        Some("clear") => {
            let side_name = string_argument(event, "side").unwrap_or_default();
            let Some(side) = FancySignSide::from_id(&side_name) else {
                return feedback(
                    host,
                    &format!("BIBLIO_SIGN error=unknown-side side={side_name}"),
                );
            };
            let blank = fancy_sign_lines(&[]);
            let mut patch = Compound::new();
            patch.insert(side.key().into(), fancy_sign_face_tag(&blank));
            if entity.merge_data(host, patch).is_err() {
                return feedback(host, "BIBLIO_SIGN error=write-refused");
            }
        }
        _ => {}
    }
    // Read the sign back after the edit: the same line is the assertion's oracle.
    let data = entity.data(&*host).unwrap_or_default();
    let (front, back) = fancy_sign_faces_of(&data);
    let waxed = level
        .block_property(&*host, pos, "waxed")
        .unwrap_or_default();
    let upside = level
        .block_property(&*host, pos, "upside_down")
        .unwrap_or_default();
    feedback(
        host,
        &format!(
            "BIBLIO_SIGN pos={},{},{} block={block} waxed={waxed} upside_down={upside} front={} back={}",
            pos[0],
            pos[1],
            pos[2],
            fancy_sign_summary(&front),
            fancy_sign_summary(&back)
        ),
    )
}

/// Register `/bibliocraft typewriter ...`: the typewriter's readout and the
/// edits the client-only typewriter screen would make.
pub fn declare_typewriter_command(event: &mut RegisterCommandsEvent<'_>) {
    event
        .commands
        .push(Command::new("bibliocraft typewriter <pos:block_pos>"));
    event.commands.push(Command::new(
        "bibliocraft typewriter <pos:block_pos> write <text:text>",
    ));
    event.commands.push(Command::new(
        "bibliocraft typewriter <pos:block_pos> line <line:integer>",
    ));
    event
        .commands
        .push(Command::new("bibliocraft typewriter <pos:block_pos> clear"));
}

/// Answer `/bibliocraft typewriter ...`:
///
/// - plain: `BIBLIO_TYPEWRITER pos=… paper=… line=… lines=… input=… output=… sounds=…`;
/// - `write <text>`: type one line (the screen's typing), advancing the line;
///   the fourteenth line emits the page item into the output slot, consumes
///   one paper and resets the page (`TypewriterBlockEntity.setPage`);
/// - `line <n>`: move to a line (the screen's cursor);
/// - `clear`: reset the page and the paper state.
pub fn run_typewriter_command(
    host: &mut dyn ServerHost,
    event: &mut RunModCommandEvent<'_>,
) -> Flow {
    let mut literals = event.command.literals.iter().map(String::as_str);
    if literals.next() != Some("bibliocraft") || literals.next() != Some("typewriter") {
        return Flow::Continue;
    }
    let sub = literals.next();
    let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
        return Flow::Cancel;
    };
    let pos = *pos;
    let dimension = event.command.dimension.id(host);
    let Some(dimension) = dimension else {
        return feedback(host, "BIBLIO_TYPEWRITER error=unknown-dimension");
    };
    let Some(level) = host.level(&dimension) else {
        return feedback(host, "BIBLIO_TYPEWRITER error=level-not-loaded");
    };
    let block = level
        .block(&*host, pos)
        .map(|block| block.id(&*host))
        .unwrap_or_default();
    if Family::of(&block) != Some(Family::Typewriter) {
        return feedback(
            host,
            &format!("BIBLIO_TYPEWRITER error=not-a-typewriter block={block}"),
        );
    }
    let Some(entity) = host.block_entity(level, pos) else {
        return feedback(host, "BIBLIO_TYPEWRITER error=no-block-entity");
    };
    match sub {
        Some("write") => {
            let typed = string_argument(event, "text").unwrap_or_default();
            let data = entity.data(&*host).unwrap_or_default();
            let (mut lines, mut line) = typewriter_page_of(&data);
            if line >= TYPEWRITER_MAX_LINES {
                // The page was completed but never taken: start a new one.
                line = 0;
                lines = blank_page_lines();
            }
            let typed = truncate_chars(&typed, TYPEWRITER_MAX_LINE_LENGTH);
            lines[line] = typed.clone();
            line += 1;
            if typewriter_page_complete(line) {
                emit_typewriter_page(host, level, entity, pos, &lines);
            } else {
                let mut patch = Compound::new();
                patch.insert(
                    TYPEWRITER_PAGE_KEY.into(),
                    typewriter_page_tag(&lines, line),
                );
                if entity.merge_data(host, patch).is_err() {
                    return feedback(host, "BIBLIO_TYPEWRITER error=write-refused");
                }
                let state = typewriter_paper_state(line).to_string();
                let _ = host.set_block_property(pos, "paper", &state);
            }
            let _ = level.play_sound(
                host,
                TYPEWRITER_TYPING_SOUND,
                bell_center(pos),
                SoundSource::Blocks,
                1.0,
                1.0,
            );
            let (lines, line) = typewriter_page_of(&entity.data(&*host).unwrap_or_default());
            let paper = level
                .block_property(&*host, pos, "paper")
                .unwrap_or_else(|| "0".to_owned());
            feedback(
                host,
                &format!(
                    "BIBLIO_TYPEWRITER pos={},{},{} block={block} paper={paper} line={line} lines={} typed={typed}",
                    pos[0],
                    pos[1],
                    pos[2],
                    filled_lines(&lines, line),
                ),
            )
        }
        Some("line") => {
            let asked = integer_argument(event, "line").unwrap_or(0);
            let line = usize::try_from(asked)
                .unwrap_or(0)
                .min(TYPEWRITER_MAX_LINES);
            let data = entity.data(&*host).unwrap_or_default();
            let (lines, _) = typewriter_page_of(&data);
            let mut patch = Compound::new();
            patch.insert(
                TYPEWRITER_PAGE_KEY.into(),
                typewriter_page_tag(&lines, line),
            );
            if entity.merge_data(host, patch).is_err() {
                return feedback(host, "BIBLIO_TYPEWRITER error=write-refused");
            }
            let state = typewriter_paper_state(line).to_string();
            let _ = host.set_block_property(pos, "paper", &state);
            feedback(
                host,
                &format!("BIBLIO_TYPEWRITER line={line} paper={state}"),
            )
        }
        Some("clear") => {
            let blank = blank_page_lines();
            let mut patch = Compound::new();
            patch.insert(TYPEWRITER_PAGE_KEY.into(), typewriter_page_tag(&blank, 0));
            if entity.merge_data(host, patch).is_err() {
                return feedback(host, "BIBLIO_TYPEWRITER error=write-refused");
            }
            let _ = host.set_block_property(pos, "paper", "0");
            feedback(host, "BIBLIO_TYPEWRITER cleared line=0 paper=0")
        }
        _ => {
            let data = entity.data(&*host).unwrap_or_default();
            let (lines, line) = typewriter_page_of(&data);
            let paper = level
                .block_property(&*host, pos, "paper")
                .unwrap_or_else(|| "0".to_owned());
            let input = entity
                .item_slot(&*host, TYPEWRITER_INPUT as u32)
                .ok()
                .flatten();
            let output = entity
                .item_slot(&*host, TYPEWRITER_OUTPUT as u32)
                .ok()
                .flatten();
            let (types, chimes, papers, takes) = {
                let guard = core();
                guard.as_ref().map_or((0, 0, 0, 0), |state| {
                    (
                        state.typewriter_types,
                        state.typewriter_chimes,
                        state.typewriter_papers,
                        state.typewriter_takes,
                    )
                })
            };
            let input_summary = stack_summary(&*host, input.as_ref());
            let output_summary = stack_summary(&*host, output.as_ref());
            feedback(
                host,
                &format!(
                    "BIBLIO_TYPEWRITER pos={},{},{} block={block} paper={paper} line={line} lines={} input={input_summary} output={output_summary} sounds={types}/{chimes}/{papers}/{takes}",
                    pos[0],
                    pos[1],
                    pos[2],
                    filled_lines(&lines, line),
                ),
            )
        }
    }
}

/// The completed page: write the page item carrying the typed page into the
/// output slot, consume one paper and reset the page and paper state
/// (`TypewriterBlockEntity.setPage`'s `MAX_LINES` branch).
fn emit_typewriter_page(
    host: &mut dyn ServerHost,
    level: LevelRef,
    entity: BlockEntityRef,
    pos: [i32; 3],
    lines: &[String],
) {
    let Ok(id) = mod_api::Identifier::parse(TYPEWRITER_PAGE) else {
        return;
    };
    let Some(item) = host.item_key(&id) else {
        return;
    };
    let mut page = ItemStack::of(item);
    let mut patch = Compound::new();
    patch.insert(
        "minecraft:custom_data".into(),
        typewriter_page_data(lines, TYPEWRITER_MAX_LINES),
    );
    if page.apply_components(&patch).is_err() {
        return;
    }
    if host
        .transaction(|host, tx| -> Result<(), ()> {
            entity
                .set_item_slot(host, tx, TYPEWRITER_OUTPUT as u32, Some(page.clone()))
                .map_err(|_| ())?;
            let input = entity
                .item_slot(host, TYPEWRITER_INPUT as u32)
                .map_err(|_| ())?;
            let remainder = input.and_then(|stack| stack.split(1).remainder);
            entity
                .set_item_slot(host, tx, TYPEWRITER_INPUT as u32, remainder)
                .map_err(|_| ())?;
            Ok(())
        })
        .is_err()
    {
        return;
    }
    let blank = blank_page_lines();
    let mut reset = Compound::new();
    reset.insert(TYPEWRITER_PAGE_KEY.into(), typewriter_page_tag(&blank, 0));
    let _ = entity.merge_data(host, reset);
    let _ = host.set_block_property(pos, "paper", "0");
    let _ = level.play_sound(
        host,
        TYPEWRITER_CHIME_SOUND,
        bell_center(pos),
        SoundSource::Blocks,
        1.0,
        1.0,
    );
}

/// `TypewriterPageCloningRecipe`: a grid of exactly one written page and any
/// paper copies the page once per paper stack, keeping the written page.
struct TypewriterPageCloning {
    page: ItemKey,
    paper: ItemKey,
}

impl TypewriterPageCloning {
    /// The grid's page, paper and other stack counts (`matches`' loop).
    fn count(&self, grid: &CraftingGrid) -> (u32, u32, u32) {
        let mut pages = 0;
        let mut papers = 0;
        let mut others = 0;
        for stack in grid.cells.iter().flatten() {
            if stack.item() == self.page {
                pages += 1;
            } else if stack.item() == self.paper {
                papers += 1;
            } else {
                others += 1;
            }
        }
        (pages, papers, others)
    }
}

impl CraftingRecipeKind for TypewriterPageCloning {
    /// The recipe JSON carries no values (`{"category": "misc"}`).
    type Value = u8;

    fn codec(&self) -> Option<CraftingRecipeCodec<u8>> {
        Some(CraftingRecipeCodec::wire())
    }

    fn decode(&self, _json: &str) -> Result<u8, String> {
        Ok(0)
    }

    fn write(&self, _value: &u8) -> Result<String, String> {
        Ok("{\"category\":\"misc\"}".to_owned())
    }

    fn matches(&self, _value: &u8, grid: CraftingGrid) -> bool {
        let (pages, papers, others) = self.count(&grid);
        typewriter_clone_copies(pages, papers, others).is_some()
    }

    fn assemble(&self, _value: &u8, grid: CraftingGrid) -> Option<ItemStack> {
        let (pages, papers, others) = self.count(&grid);
        let copies = typewriter_clone_copies(pages, papers, others)?;
        let written = grid
            .cells
            .iter()
            .flatten()
            .find(|stack| stack.item() == self.page)?;
        // `TypewriterPageCloningRecipe.assemble`: a page without its page data
        // clones nothing.
        typewriter_page_on(written)?;
        let mut out = ItemStack::of(self.page);
        out.set_count(copies).ok()?;
        if let Some(patch) = written.components() {
            out.set_components(patch.as_nbt().clone()).ok()?;
        }
        Some(out)
    }

    fn remaining_items(&self, _value: &u8, grid: CraftingGrid) -> Option<Vec<Option<ItemStack>>> {
        let mut cells = vec![None; grid.cells.len()];
        for (index, cell) in grid.cells.iter().enumerate() {
            let Some(stack) = cell else {
                continue;
            };
            if stack.item() == self.page {
                let mut page = ItemStack::of(self.page);
                if let Some(patch) = stack.components() {
                    let _ = page.set_components(patch.as_nbt().clone());
                }
                cells[index] = Some(page);
            }
        }
        Some(cells)
    }
}

// ---------------------------------------------------------------------------
// Small helpers over the world
// ---------------------------------------------------------------------------

/// The level whose block entities the server ticks now: a block-entity tick is not told its level.
fn level_in_place(host: &dyn ServerHost) -> Option<LevelRef> {
    host.levels()
        .list_levels()
        .into_iter()
        .find(|level| level.in_place(host))
}

/// Whether `state` is a block of `family`.
fn is_family(level: &dyn LevelHost, state: BlockState, family: Family) -> bool {
    level.state_block(state).and_then(Family::of) == Some(family)
}

/// Whether `item` is in the server's merged item tag `tag`; an unknown tag answers false.
fn item_in_tag(host: &dyn Host, item: mod_api::ItemKey, tag: &str) -> bool {
    let Ok(tag) = mod_api::Identifier::parse(tag) else {
        return false;
    };
    let Some(key) = host.tags().key(&tag) else {
        return false;
    };
    host.tags().is_in_tag(item, key).unwrap_or(false)
}

/// Drops `stack` at the block's centre, as `Block.popResource` does for a stack that is refused.
fn eject(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], stack: ItemStack) {
    if stack.count() == 0 {
        return;
    }
    let _ = level.spawn_item(
        host,
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]) + 0.5,
        f64::from(pos[2]) + 0.5,
        stack,
        10,
    );
}

/// The block entity's own type and the menu the content declares — used by the port's tests to
/// keep the two declarations in step with `runtime.rs`.
#[cfg(test)]
mod tests {
    use super::{
        BOOKCASE_BLOCKS, BOOKCASE_SLOTS, SHELF_BLOCKS, SHELF_SLOTS, TABLE_BLOCKS, container_of,
        one_slot_container,
    };
    use crate::runtime::{
        BOOKCASE, BOOKCASE_MENU, COOKIE_JAR, COOKIE_JAR_MENU, COOKIE_JAR_SLOTS, DINNER_PLATE_SLOTS,
        DISC_RACK, DISC_RACK_MENU, DISC_RACK_SLOTS, Family, POTION_SHELF, POTION_SHELF_MENU,
        POTION_SHELF_SLOTS, SHELF, SHELF_MENU, SWORD_PEDESTAL_SLOTS, WOOD_TYPES, potion_shelf_ids,
    };

    /// Every family's declaration covers each wood type once, in upstream's order, and the id
    /// belongs to that family (the lists and `Family::of` cannot drift apart).
    #[test]
    fn every_wood_type_of_each_family_is_declared() {
        for (list, family) in [
            (BOOKCASE_BLOCKS, Family::Bookcase),
            (SHELF_BLOCKS, Family::Shelf),
            (TABLE_BLOCKS, Family::Table),
        ] {
            let mut woods = Vec::new();
            for &block in list {
                assert_eq!(Family::of(block), Some(family), "{block}");
                let wood = block
                    .strip_prefix("bibliocraft:")
                    .and_then(|name| name.strip_suffix(family.suffix()))
                    .and_then(|wood| wood.strip_suffix('_'))
                    .expect("a family id is bibliocraft:<wood>_<family>");
                woods.push(wood);
            }
            assert_eq!(woods, WOOD_TYPES.to_vec(), "{family:?} covers every wood");
        }
    }

    #[test]
    fn every_face_reaches_every_slot() {
        let container = container_of(BOOKCASE);
        let all: Vec<usize> = (0..BOOKCASE_SLOTS).collect();
        assert_eq!(container.slots, BOOKCASE_SLOTS);
        for face in container.faces {
            assert_eq!(face, all, "a hopper on every face reaches every slot");
        }
        assert_eq!(container.inputs, all);
        assert_eq!(container.outputs, all);
        assert_eq!(container.menu.as_deref(), Some(BOOKCASE_MENU));
    }

    #[test]
    fn the_shelf_container_is_four_slots_and_its_own_menu() {
        let container = container_of(SHELF);
        assert_eq!(container.slots, SHELF_SLOTS);
        assert_eq!(container.menu.as_deref(), Some(SHELF_MENU));
    }

    /// The potion shelf declares one block per wood type, twelve slots, and its
    /// own menu, on every face.
    #[test]
    fn the_potion_shelf_container_is_twelve_slots_and_its_own_menu() {
        let container = container_of(POTION_SHELF);
        assert_eq!(container.slots, POTION_SHELF_SLOTS);
        assert_eq!(container.menu.as_deref(), Some(POTION_SHELF_MENU));
        for face in container.faces {
            assert_eq!(face.len(), POTION_SHELF_SLOTS);
        }
        assert_eq!(potion_shelf_ids().count(), WOOD_TYPES.len());
    }

    /// The label declares one block per wood type, three slots, and its own
    /// menu, on every face.
    #[test]
    fn the_label_container_is_three_slots_and_its_own_menu() {
        let container = container_of(crate::runtime::LABEL);
        assert_eq!(container.slots, crate::runtime::LABEL_SLOTS);
        assert_eq!(container.menu.as_deref(), Some(crate::runtime::LABEL_MENU));
        for face in container.faces {
            assert_eq!(face.len(), crate::runtime::LABEL_SLOTS);
        }
        assert_eq!(crate::runtime::label_ids().count(), WOOD_TYPES.len());
        let ids: Vec<String> = crate::runtime::label_ids().collect();
        let declared: Vec<&str> = super::LABEL_BLOCKS.to_vec();
        assert_eq!(declared, ids, "the declared label blocks are label_ids()");
        for block in super::LABEL_BLOCKS {
            assert_eq!(Family::of(block), Some(Family::Label), "{block}");
        }
    }

    /// The cookie jar declares one block, eight slots, and its own menu, on
    /// every face.
    #[test]
    fn the_cookie_jar_container_is_eight_slots_and_its_own_menu() {
        let container = container_of(COOKIE_JAR);
        assert_eq!(container.slots, COOKIE_JAR_SLOTS);
        assert_eq!(container.menu.as_deref(), Some(COOKIE_JAR_MENU));
        for face in container.faces {
            assert_eq!(face.len(), COOKIE_JAR_SLOTS);
        }
    }

    /// The disc rack declares its floor block and its wall form over one
    /// nine-slot container and its own menu, on every face.
    #[test]
    fn the_disc_rack_container_is_nine_slots_and_its_own_menu() {
        let container = container_of(DISC_RACK);
        assert_eq!(container.slots, DISC_RACK_SLOTS);
        assert_eq!(container.menu.as_deref(), Some(DISC_RACK_MENU));
        for face in container.faces {
            assert_eq!(face.len(), DISC_RACK_SLOTS);
        }
    }

    /// The dinner plate and the sword pedestal are one slot on every face and
    /// open no menu (their clicks are the interface).
    #[test]
    fn the_one_slot_blocks_hold_one_slot_without_a_menu() {
        let container = one_slot_container();
        assert_eq!(container.slots, DINNER_PLATE_SLOTS);
        assert_eq!(container.slots, SWORD_PEDESTAL_SLOTS);
        assert_eq!(container.menu, None);
        for face in container.faces {
            assert_eq!(face, vec![0], "a hopper on every face reaches the one slot");
        }
    }

    /// The typewriter is two slots: a hopper below reaches the page output,
    /// every other face the paper input, and no menu opens (its screen is
    /// client-only; `/bibliocraft typewriter` replaces it).
    #[test]
    fn the_typewriter_is_two_slots_with_the_output_below() {
        use super::{TYPEWRITER_BLOCKS, TYPEWRITER_TYPE, typewriter_container};
        use crate::runtime::{
            TYPEWRITER_INPUT, TYPEWRITER_OUTPUT, TYPEWRITER_SLOTS, typewriter_ids,
        };
        let container = typewriter_container();
        assert_eq!(container.slots, TYPEWRITER_SLOTS);
        assert_eq!(container.menu, None);
        assert_eq!(container.inputs, vec![TYPEWRITER_INPUT]);
        assert_eq!(container.outputs, vec![TYPEWRITER_OUTPUT]);
        // Faces are by `Direction` number: down, up, north, south, west, east.
        assert_eq!(container.faces[0], vec![TYPEWRITER_OUTPUT]);
        for face in &container.faces[1..] {
            assert_eq!(*face, vec![TYPEWRITER_INPUT]);
        }
        assert_eq!(TYPEWRITER_TYPE, "typewriter");
        let declared: Vec<&str> = TYPEWRITER_BLOCKS.to_vec();
        let expected: Vec<String> = typewriter_ids().collect();
        assert_eq!(
            declared, expected,
            "the declared blocks are every typewriter"
        );
    }
}
