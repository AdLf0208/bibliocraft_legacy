//! The printing table's game glue (`PrintingTableBlockEntity`,
//! `PrintingTableMenu`, `PrintingTableBindingTypewriterPagesRecipe`).
//!
//! The rules are in [`crate::runtime`]; this module owns the block entity, its
//! 11-slot container and menu, the page-binding match and the written book it
//! assembles. The experience tank, the mode cycle and the cloning/merging
//! recipe families are recorded as gaps in `notes.md`.

use std::sync::{Arc, Mutex};

use mod_api::{
    BlockClick, BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent,
    BlockPart, Command, CommandArgumentValue, Compound, Flow, Host, ItemKey, ItemStack, LevelRef,
    ModContainer, RegisterCommandsEvent, Registrar, RunModCommandEvent, Screen, ScreenEvent,
    ServerHost, Tag,
};

use crate::runtime::{
    BINDING_TYPEWRITER_PAGES, Family, PRINTING_TABLE_MENU, PRINTING_TABLE_RECIPE,
    PRINTING_TABLE_RESULT, PRINTING_TABLE_RIGHT, PRINTING_TABLE_SLOTS, WRITTEN_BOOK,
    WRITTEN_BOOK_CONTENT, binding_advance, binding_matches, page_text, result_fits, slots,
};
use crate::support::{feedback, nbt_get, nbt_int, panel, typewriter_page_on};

/// The printing table's block-entity type (`BCBlockEntities.PRINTING_TABLE`).
const PRINTING_TABLE_TYPE: &str = "printing_table";
/// The printing table blocks the one type covers (`BCBlocks.PRINTING_TABLE`
/// and `IRON_PRINTING_TABLE`).
const PRINTING_TABLE_BLOCKS: &[&str] = &[
    "bibliocraft:printing_table",
    "bibliocraft:iron_printing_table",
];
/// The NBT key of the player name the bound book credits
/// (`PrintingTableBlockEntity.PLAYER_NAME_KEY`).
const PRINTING_PLAYER: &str = "player_name";
/// The NBT key of the active recipe's elapsed ticks (`DURATION_KEY`).
const PRINTING_DURATION: &str = "duration";
/// The NBT key of the active recipe's duration (`maxDuration`).
const PRINTING_MAX_DURATION: &str = "max_duration";
/// The NBT key of the input signature the recipe was matched against, so the
/// recipe table is read on a change, not every tick.
const PRINTING_SIGNATURE: &str = "sig";

/// Declare the printing tables: their recipe type and raw serializer, the one
/// block entity over both blocks, and the 11-slot menu.
pub(crate) fn declare(r: &mut dyn Registrar) {
    // The carried binding recipe names this serializer; the engine never
    // matches a machine recipe, so it only has to accept and keep the object.
    r.register_recipe_type(PRINTING_TABLE_RECIPE);
    r.register_raw_recipe_serializer(BINDING_TYPEWRITER_PAGES, PRINTING_TABLE_RECIPE);
    let kind = r
        .block_entity_type(PRINTING_TABLE_TYPE)
        .blocks(PRINTING_TABLE_BLOCKS)
        .build();
    r.block_entity_part(&kind, PrintingTablePart)
        .expect("the printing table Part attaches to the type this mod just declared");
    for &block in PRINTING_TABLE_BLOCKS {
        let key = r.block_key(block);
        r.block_container(&key, printing_table_container());
    }
}

/// The printing table's container: the 3 x 3 grid and the right input from
/// every face but the bottom, the result from below
/// (`PrintingTableBlockEntity.getItemCapability`: `side == DOWN` is the
/// output, every other side the input).
fn printing_table_container() -> ModContainer {
    // Faces are by `Direction` number: down, up, north, south, west, east.
    let faces = std::array::from_fn(|face| {
        if face == 0 {
            vec![PRINTING_TABLE_RESULT]
        } else {
            (0..=PRINTING_TABLE_RIGHT).collect()
        }
    });
    // `..Default::default()` keeps a field a later game build adds from breaking this literal.
    #[expect(
        clippy::needless_update,
        reason = "the update is for a field a later game build may add"
    )]
    ModContainer {
        slots: PRINTING_TABLE_SLOTS,
        faces,
        inputs: (0..=PRINTING_TABLE_RIGHT).collect(),
        outputs: vec![PRINTING_TABLE_RESULT],
        menu: Some(PRINTING_TABLE_MENU.to_owned()),
        ..ModContainer::default()
    }
}

/// The printing table's block-entity half.
pub struct PrintingTablePart;

#[mod_api::horizon_part]
impl BlockPart for PrintingTablePart {}

#[mod_api::horizon_part]
impl BlockEntityPart for PrintingTablePart {
    /// `EntityBlock.getTicker`: a printing table ticks while a recipe runs.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: re-match on an input change, advance the active
    /// recipe and finish it into the result slot.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        printing_table_tick(host, event);
    }

    /// The printing table's menu layout: upstream's 3 x 3 grid, the right
    /// input and the result, the player's inventory beneath
    /// (`PrintingTableMenu.addSlots`).
    fn screen(&self, _host: &dyn Host, event: &mut ScreenEvent<'_>) -> Option<Screen> {
        slots(event.block)?;
        let mut positions = Vec::with_capacity(PRINTING_TABLE_SLOTS);
        for index in 0..9 {
            let column = index % 3;
            let row = index / 3;
            let position = [17.0 + column as f32 * 18.0, 17.0 + row as f32 * 18.0];
            positions.push(Some(position));
        }
        positions.push(Some([90.0, 35.0]));
        positions.push(Some([142.0, 35.0]));
        Some(panel(positions))
    }
}

/// Store the opening player's name on the printing table, as
/// `PrintingTableBlock.useWithoutItem` does, so the bound book credits them.
pub(crate) fn note_opener(server: &mut dyn ServerHost, level: LevelRef, click: &BlockClick<'_>) {
    let Some(block) = level.block(&*server, click.pos) else {
        return;
    };
    if Family::of(&block.id(&*server)) != Some(Family::PrintingTable) {
        return;
    }
    let Some(entity) = server.block_entity(level, click.pos) else {
        return;
    };
    let Some(profile) = server.profile_by_uuid(click.player) else {
        return;
    };
    let mut patch = Compound::new();
    patch.insert(
        PRINTING_PLAYER.into(),
        Tag::String(profile.name.as_str().into()),
    );
    let _ = entity.merge_data(server, patch);
}

/// One printing table tick: materialise the slots, re-match the binding
/// recipe when the inputs change, advance the active recipe and finish it
/// (`PrintingTableBlockEntity.tick`).
fn printing_table_tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let mut changed = false;
    if event.entity.items.len() != PRINTING_TABLE_SLOTS {
        event.entity.items.resize(PRINTING_TABLE_SLOTS, None);
        changed = true;
    }
    let signature = printing_table_signature(&*host, &event.entity.items);
    let saved = match nbt_get(&event.entity.nbt, PRINTING_SIGNATURE) {
        Some(Tag::String(text)) => text.to_string_lossy().to_string(),
        _ => String::new(),
    };
    let mut duration = nbt_int(&event.entity.nbt, PRINTING_DURATION, 0);
    let mut max_duration = nbt_int(&event.entity.nbt, PRINTING_MAX_DURATION, 0);
    if signature != saved {
        // `calculateRecipe`: the inputs changed, so the recipe is matched
        // again and the progress restarts.
        duration = 0;
        let matched = find_binding(&*host, &event.entity.items);
        max_duration = matched.map_or(0, |rule| rule.duration);
        event.entity.nbt.insert(
            PRINTING_SIGNATURE.into(),
            Tag::String(signature.as_str().into()),
        );
        changed = true;
    }
    // The experience tank is not ported: every recipe this slice runs has a
    // zero level cost, so the tank reads full.
    let (next, finished) = binding_advance(duration, max_duration, true);
    duration = next;
    if finished {
        finish_binding(host, event);
        changed = true;
    }
    if nbt_int(&event.entity.nbt, PRINTING_DURATION, 0) != duration {
        event
            .entity
            .nbt
            .insert(PRINTING_DURATION.into(), Tag::Int(duration));
        changed = true;
    }
    if nbt_int(&event.entity.nbt, PRINTING_MAX_DURATION, 0) != max_duration {
        event
            .entity
            .nbt
            .insert(PRINTING_MAX_DURATION.into(), Tag::Int(max_duration));
        changed = true;
    }
    if changed {
        *event.reply = BlockEntityTickReply::Changed;
    }
}

/// The inputs' identity: a slot's item, count, damage and components. The
/// recipe is re-matched when this changes, never every tick.
fn printing_table_signature(host: &dyn Host, items: &[Option<ItemStack>]) -> String {
    let mut signature = String::new();
    for slot in items.iter().take(PRINTING_TABLE_SLOTS) {
        match slot {
            None => signature.push_str("-;"),
            Some(stack) => {
                let components = stack
                    .components()
                    .map(|components| format!("{:?}", components.as_nbt()))
                    .unwrap_or_default();
                signature.push_str(&format!(
                    "{}x{}/{}/{};",
                    stack.item().id(host),
                    stack.count(),
                    stack.damage_component().unwrap_or(0),
                    components
                ));
            }
        }
    }
    signature
}

/// `PrintingTableBlockEntity.finishRecipe`: consume one item from every
/// non-empty input and put the bound book in the result slot, when it fits.
fn finish_binding(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    if find_binding(&*host, &event.entity.items).is_none() {
        return;
    }
    let Some(result) = bound_book(&*host, &event.entity.items, &event.entity.nbt) else {
        return;
    };
    let max_stack = host.max_stack_size(result.item()).unwrap_or(64);
    let fits = match event.entity.items[PRINTING_TABLE_RESULT].as_ref() {
        None => true,
        Some(stack) => result_fits(
            false,
            stack.same_item(&result),
            stack.same_components(&result),
            stack.count(),
            result.count(),
            max_stack,
        ),
    };
    if !fits {
        return;
    }
    for slot in 0..=PRINTING_TABLE_RIGHT {
        if let Some(stack) = event.entity.items[slot].take() {
            event.entity.items[slot] = stack.split(1).remainder;
        }
    }
    match event.entity.items[PRINTING_TABLE_RESULT].take() {
        None => event.entity.items[PRINTING_TABLE_RESULT] = Some(result),
        Some(mut stack) => {
            // The fit check above guarantees the room.
            let _ = stack.grow(result.count());
            event.entity.items[PRINTING_TABLE_RESULT] = Some(stack);
        }
    }
    // The inputs are gone: the next tick matches again.
    event
        .entity
        .nbt
        .insert(PRINTING_SIGNATURE.into(), Tag::String("".into()));
}

/// The written book `PrintingTableBindingTypewriterPagesRecipe` assembles and
/// post-processes: one book page per typewriter page, the author the player
/// who opened the table.
fn bound_book(host: &dyn Host, items: &[Option<ItemStack>], nbt: &Compound) -> Option<ItemStack> {
    let id = mod_api::Identifier::parse(WRITTEN_BOOK).ok()?;
    let item = host.item_key(&id)?;
    let author = match nbt_get(nbt, PRINTING_PLAYER) {
        Some(Tag::String(name)) => name.to_string_lossy().to_string(),
        _ => String::new(),
    };
    let mut pages = Vec::new();
    for stack in items.iter().take(PRINTING_TABLE_RIGHT).flatten() {
        let (lines, _) = typewriter_page_on(stack)?;
        let bound =
            Compound::from([("raw".into(), Tag::String(page_text(&lines).as_str().into()))]);
        pages.push(Tag::Compound(bound));
    }
    if pages.is_empty() {
        return None;
    }
    let title = Compound::from([("raw".into(), Tag::String("".into()))]);
    let content = Compound::from([
        ("title".into(), Tag::Compound(title)),
        ("author".into(), Tag::String(author.as_str().into())),
        ("generation".into(), Tag::Int(0)),
        ("pages".into(), Tag::List(pages)),
        ("resolved".into(), Tag::Byte(0)),
    ]);
    let mut patch = Compound::new();
    patch.insert(WRITTEN_BOOK_CONTENT.into(), Tag::Compound(content));
    let mut stack = ItemStack::new(item, 1)?;
    stack.apply_components(&patch).ok()?;
    Some(stack)
}

/// The first binding recipe whose ingredient accepts the right input, when
/// the grid holds at least one written page and nothing else
/// (`PrintingTableBindingTypewriterPagesRecipe.matches`).
fn find_binding(host: &dyn Host, items: &[Option<ItemStack>]) -> Option<BindingRule> {
    let right = items.get(PRINTING_TABLE_RIGHT)?.as_ref()?;
    let mut non_empty = 0usize;
    let mut pages = 0usize;
    for stack in items.iter().take(PRINTING_TABLE_RIGHT).flatten() {
        non_empty += 1;
        if typewriter_page_on(stack).is_some() {
            pages += 1;
        }
    }
    let table = binding_recipes(host);
    table
        .rules
        .iter()
        .find(|rule| binding_matches(non_empty, pages, true, rule.accepts(host, right)))
        .cloned()
}

/// One decoded binding recipe: the engine-resolved right-input ingredient and
/// the ticks it takes.
#[derive(Clone, Debug)]
struct BindingRule {
    ingredient: mod_api::Ingredient,
    /// The ingredient's exact item set when it enumerates, so a tick matches in
    /// memory instead of crossing the host.
    keys: Option<Arc<[ItemKey]>>,
    duration: i32,
}

impl BindingRule {
    /// Whether the rule's ingredient accepts `stack`.
    fn accepts(&self, host: &dyn Host, stack: &ItemStack) -> bool {
        match &self.keys {
            Some(keys) => keys.contains(&stack.item()),
            None => self.ingredient.test(host, stack),
        }
    }
}

/// The binding recipes in force, decoded once per table identity.
#[derive(Debug)]
struct BindingTable {
    fingerprint: Vec<(String, String)>,
    rules: Vec<BindingRule>,
}

static BINDING: Mutex<Option<Arc<BindingTable>>> = Mutex::new(None);

/// The binding table, decoded once per table identity: `recipes_of_type` is
/// read on an input change, never per tick.
fn binding_recipes(host: &dyn Host) -> Arc<BindingTable> {
    let listed = host.recipes_of_type(PRINTING_TABLE_RECIPE);
    let fingerprint: Vec<(String, String)> = listed
        .iter()
        .map(|recipe| (recipe.id.clone(), recipe.json.to_string()))
        .collect();
    if let Ok(cached) = BINDING.lock()
        && let Some(table) = cached.as_ref()
        && table.fingerprint == fingerprint
    {
        return Arc::clone(table);
    }
    let mut rules = Vec::new();
    for recipe in listed.iter() {
        if let Some(rule) = binding_rule(host, &recipe.json.to_string()) {
            rules.push(rule);
        }
    }
    let table = Arc::new(BindingTable { fingerprint, rules });
    if let Ok(mut cached) = BINDING.lock() {
        *cached = Some(Arc::clone(&table));
    }
    table
}

/// One `bibliocraft:printing_table` file: the page-binding serializer's
/// `ingredient` and `duration`. A file of another serializer, or a right input
/// this world cannot resolve, is left out (it could never run).
fn binding_rule(host: &dyn Host, text: &str) -> Option<BindingRule> {
    let parsed: mod_api::serde_json::Value = mod_api::serde_json::from_str(text).ok()?;
    if parsed.get("type")?.as_str()? != BINDING_TYPEWRITER_PAGES {
        return None;
    }
    let duration = i32::try_from(parsed.get("duration")?.as_i64()?).ok()?;
    let ingredient_json = ingredient_text(parsed.get("ingredient")?)?;
    let ingredient = host.recipe_ingredient(&ingredient_json).ok().flatten()?;
    let keys = ingredient.item_keys(host).ok();
    Some(BindingRule {
        ingredient,
        keys,
        duration,
    })
}

/// An ingredient as `recipe_ingredient` reads it: a JSON string (an item or
/// `#tag`) or an array of them. The object spelling (`{"tag": …}`) is
/// normalised to the string form.
fn ingredient_text(value: &mod_api::serde_json::Value) -> Option<String> {
    use mod_api::serde_json::Value;
    match value {
        Value::String(_) | Value::Array(_) => Some(value.to_string()),
        Value::Object(map) => {
            if let Some(item) = map.get("item").and_then(Value::as_str) {
                Some(Value::String(item.to_owned()).to_string())
            } else {
                let tag = map.get("tag")?.as_str()?;
                Some(Value::String(format!("#{tag}")).to_string())
            }
        }
        _ => None,
    }
}

/// Register `/bibliocraft printing_table <pos>`: the progress readout the
/// client screen would draw, and the loaded binding recipe ids.
pub(crate) fn declare_command(event: &mut RegisterCommandsEvent<'_>) {
    event
        .commands
        .push(Command::new("bibliocraft printing_table <pos:block_pos>"));
}

/// Answer `/bibliocraft printing_table <pos>`:
/// `BIBLIO_PRINTING pos=… duration=… max=… inputs=… pages=… right=… result=… recipes=…`.
pub(crate) fn run_command(host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
    let mut literals = event.command.literals.iter().map(String::as_str);
    if literals.next() != Some("bibliocraft") || literals.next() != Some("printing_table") {
        return Flow::Continue;
    }
    let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
        return Flow::Cancel;
    };
    let pos = *pos;
    let Some(dimension) = event.command.dimension.id(host) else {
        return feedback(host, "BIBLIO_PRINTING error=unknown-dimension");
    };
    let Some(level) = host.level(&dimension) else {
        return feedback(host, "BIBLIO_PRINTING error=level-not-loaded");
    };
    let Some(entity) = host.block_entity(level, pos) else {
        return feedback(host, "BIBLIO_PRINTING error=no-block-entity");
    };
    let data = entity.data(&*host).unwrap_or_default();
    let duration = nbt_int(&data, PRINTING_DURATION, 0);
    let max = nbt_int(&data, PRINTING_MAX_DURATION, 0);
    let mut inputs = 0;
    let mut pages = 0;
    for slot in 0..PRINTING_TABLE_RIGHT {
        if let Ok(Some(stack)) = entity.item_slot(&*host, slot as u32) {
            inputs += 1;
            if typewriter_page_on(&stack).is_some() {
                pages += 1;
            }
        }
    }
    let right = entity
        .item_slot(&*host, PRINTING_TABLE_RIGHT as u32)
        .ok()
        .flatten()
        .map(|stack| stack.item().id(&*host))
        .unwrap_or_else(|| "none".to_owned());
    let result = entity
        .item_slot(&*host, PRINTING_TABLE_RESULT as u32)
        .ok()
        .flatten()
        .map(|stack| stack.item().id(&*host))
        .unwrap_or_else(|| "none".to_owned());
    let listed = host.recipes_of_type(PRINTING_TABLE_RECIPE);
    let ids: Vec<&str> = listed.iter().map(|recipe| recipe.id.as_str()).collect();
    let ids = ids.join(",");
    let mut line = format!("BIBLIO_PRINTING pos={},{},{}", pos[0], pos[1], pos[2]);
    line.push_str(&format!(" duration={duration} max={max}"));
    line.push_str(&format!(" inputs={inputs} pages={pages}"));
    line.push_str(&format!(" right={right} result={result} recipes={ids}"));
    feedback(host, &line)
}
