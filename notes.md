# Bibliocraft Legacy — port notes

Ported from **Bibliocraft Legacy 26.1.2-1.7.1**
(`MinecraftschurliMods/Bibliocraft-Legacy`, branch `main`, commit
`3572b71fed1429556068173c51308be5dff9d33b`, tag `26.1.2-1.7.1`,
`gradle.properties`) for Minecraft 26.3. Originally a `.hnmod` bundle at
Horizon **c9d474d** / **83ad384f**; since **2026-11-18** one flat SDK package
(mod API 0.2), now at SDK nightly
**`0a875da91dbb0fdcb7ba8c42c11341aa229af51a`** / mixins
**`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`**, version **0.2.3** — see
[`## Migration to the SDK format`](#migration-to-the-sdk-format-020-2026-11-18)
for the container change and
[`## Slice 2`](#slice-2--the-bookcase-and-the-shelf-are-storage-023-2026-11-21)
for the storage family.

**Licence: MIT** (`LICENSE`, `gradle.properties:license.name=MIT`). The port is
**local-only until publishing is approved** (ARCHITECTURE.md §8): the upstream
models and lang are MIT, but the campaign does not publish without the
maintainer's explicit approval.

Status: **ported** — slice 1 (four decorative furniture blocks) and slice 2 (the
bookcase and the shelf as storage: block entities, content menus, the
redstone-book comparator, hopper access, the spill on break, and the
`redstone_book` item) are implemented, packaged at 0.2.3 and **run in game** on
a launcher-built `0a875da` game (`tools/e2e.sh`: `PASS` + `EXIT:0`; a vanilla
barrel counterfactual at `EXIT:0`; `SELFTEST=1` at `EXIT:1`). Slice 3 (0.2.4,
re-cut at `7ec3f5b`) adds the bookcase's enchanting-table bonus, which the new
pin dispatches. The seat entity,
the desk bell's bell sound and redstone answers, the table and the other wood types
and seat colours are still open (see
Gaps).

## Slice 1

| id | template | states | shape |
|---|---|---|---|
| `bibliocraft:oak_bookcase` | `minecraft:white_glazed_terracotta` | `facing` × `waterlogged` = **8** | six boxes per facing |
| `bibliocraft:oak_shelf` | `minecraft:white_glazed_terracotta` | `facing` × `waterlogged` = **8** | one wall box per facing |
| `bibliocraft:black_oak_seat` | `minecraft:oak_log` | `axis` × `occupied` × `waterlogged` = **12** | ten-box stool |
| `bibliocraft:desk_bell` | `minecraft:mangrove_roots` | `waterlogged` = **2** | eight boxes |

### Why these templates

The content schema's `shapes` selector reads **one template state property**
(`horizon-mods/src/content.rs`'s `BlockShapes`; `horizon-client/src/mod_content.rs`
rejects a property the template state lacks). The four blocks were chosen so
that the upstream shape's varying property is already a template property:

- `minecraft:white_glazed_terracotta` is a plain vanilla block with exactly
  `facing` (four horizontal values), the **same placement rule** as upstream
  `BCFacingBlock` (`getHorizontalDirection().getOpposite()`,
  `BCFacingBlock.java:24-26`), no support requirement, no block entity, no GUI
  and no special interaction. `waterlogged` is declared beside it, so the port
  has exactly upstream's 8 bookcase/shelf states. (Carved pumpkin has the same
  state/placement but a golem-pattern check on placement; glazed terracotta
  avoids that side effect.)
- `minecraft:oak_log` has exactly `axis` (x/y/z), no other states, no support
  requirement, no block entity and no GUI. Its name sorts before the declared
  `occupied`, so the declared `occupied`/`waterlogged` properties fan out
  after the template state and the registry's state order stays valid. The
  seat is not directional, so the extra `axis` state is a documented template
  artefact; all upstream `occupied` × `waterlogged` combinations are present
  (3 × 2 × 2 = 12 states).
- `minecraft:mangrove_roots` has exactly `waterlogged`, no other states, no
  support requirement and no block entity; the desk bell has the template's 2
  states. It cannot host the seat's declared `occupied`: `occupied` sorts
  before the template's `waterlogged`, and `mangrove_roots`'s waterlogged
  state order is `true,false`, which the content state-order fan-out rejects
  at load (`registry state order differs from vanilla's state definition`).
- `minecraft:end_rod` was the other candidate for the facing blocks, but it
  has six `facing` values (including up/down), which would add two unreachable
  states. `white_glazed_terracotta` keeps the state space exact.

### Shapes

The boxes are transcribed from upstream and rotated with the same clockwise
quarter-turn (`ShapeUtil.rotate`):

- bookcase north: `0.0625,0,0.5..0.9375,0.0625,0.9375`,
  `0,0,0.9375..1,1,1`, `0.0625,0.9375,0.5..0.9375,1,0.9375`,
  `0.0625,0.4375,0.5..0.9375,0.5625,0.9375`,
  `0.9375,0,0.5..1,1,0.9375`, `0,0,0.5..0.0625,1,0.9375`
  (`BookcaseBlock.java:22-28`);
- shelf north: `0,0,0.5..1,1,1` (`ShelfBlock.java:20`);
- seat: the ten boxes at `SeatBlock.java:30-39`;
- desk bell: the eight boxes at `DeskBellBlock.java:30-38`.

The `shapes` declaration is keyed by `facing` for the bookcase/shelf, by
`axis` for the seat (the same box for x/y/z) and by `waterlogged` for the
desk bell (the same box for both waterlogged values). The runtime model's
tests pin the exact boxes and the rotation.

### Items, drops, recipes, tags, tab

- One block item per block (`item: true`); the bookcase/shelf/seat use the
  upstream generated block model as their item model, the desk bell its
  upstream model.
- Self-drop loot tables with `minecraft:survives_explosion`. The upstream
  bookcase/shelf loot also copied `custom_name` from the block entity; this
  port has no block entity, so the copy is omitted.
- Recipes carried from upstream: bookcase (`PSP/PSP/PSP`), shelf
  (`SSS/P/SSS`), seat (` W / S /RSR`, `#c:rods/wooden`) and desk bell
  (` B / I /IRI`, `#c:ingots/iron`, `#c:dusts/redstone`).
- Tags: `bibliocraft:bookcases`, `bibliocraft:shelves`,
  `bibliocraft:seats` (block and item), wood in
  `minecraft:mineable/axe`, desk bell in `minecraft:mineable/pickaxe`.
- The three convention tags the recipes need (`c:rods/wooden`,
  `c:ingots/iron`, `c:dusts/redstone`) are supplied because 26.3 ships no `c`
  tags.
- One creative tab, `Bibliocraft`, icon `oak_bookcase`, listing the four items
  (upstream `BCCreativeTabs.java:19-95`; Horizon content mods cannot insert
  into vanilla tabs).

## Slice 2 — the bookcase and the shelf are storage (0.2.3, 2026-11-21)

The gap this closes is the port's own (`## Deviations and gaps` 1):

> The bookcase and shelf have no inventory, comparator output or enchanting
> bonus (`BookcaseBlock.java:39-75`, `ShelfBlock.java:29-52`) … These need
> block entities, an entity, a menu or a sound hook and are later slices.

Upstream, read again at the pinned tag (clone at `/tmp/opencode/bc-upstream`,
deleted after the findings were recorded; the commit is the same one
[`## Upstream source`](#upstream-source) names):

| area | file | extracted |
|---|---|---|
| bookcase entity | `content/bookcase/BookcaseBlockEntity.java` | `SLOTS = 16`, `isValid` = `#bibliocraft:bookcase_books`, `defaultName("bookcase")`, one item per slot |
| bookcase block | `content/bookcase/BookcaseBlock.java:49-75` | `hasAnalogOutputSignal` true; `getAnalogOutputSignal` scans **15 → 0** for a `RedstoneBookItem` and answers that **slot index**; `getEnchantPowerBonus` adds `0.125f ×` non-empty slots |
| bookcase menu | `content/bookcase/BookcaseMenu.java` | two rows of eight slots at `(17 + j·18, 17 + i·25)`, the player inventory at `(8, 84)` |
| shelf entity/menu | `content/shelf/ShelfBlockEntity.java`, `ShelfMenu.java` | 4 slots, **no** filter, no comparator; a 2 × 2 grid at `(53/107, 15/53)` |
| redstone book | `content/redstonebook/RedstoneBookItem.java`, `init/BCItems.java:102` | a plain `Item`, `stacksTo(1)`, always foiled; its lang text states the scale: slot 1 (top left) no signal, slot 2 → 1, … slot 16 (bottom right) → 15 |
| book tag | generated `data/bibliocraft/tags/item/bookcase_books.json` | `#minecraft:bookshelf_books` + `#minecraft:lectern_books` + optional foreign guide books |
| recipes | `data/bibliocraft/recipe/redstone_book.json` | shapeless: `minecraft:book` + `minecraft:redstone_torch` |

### What ships (0.2.3)

- `bibliocraft:oak_bookcase` — a **16-slot** block entity (`bibliocraft:bookcase`),
  every face reachable by hoppers, a content menu `bibliocraft:bookcase`
  (`data/bibliocraft/horizon/menu/bookcase.json`), books only
  (`#bibliocraft:bookcase_books`), and a comparator answer = the highest slot
  index holding a `bibliocraft:redstone_book`.
- `bibliocraft:oak_shelf` — a **4-slot** block entity (`bibliocraft:shelf`), no
  filter, no comparator, menu `bibliocraft:shelf`.
- `bibliocraft:redstone_book` — one per stack, glinting (`minecraft:enchantment_glint_override`),
  on vanilla's book item model, crafted shapeless; added to the creative tab and
  to `#bibliocraft:bookcase_books` and `#minecraft:bookshelf_books`.
- Both storage blocks **spill** their contents when broken and drop themselves,
  which is a container's behaviour in vanilla and upstream's (`Block.popResource`
  of each slot); a plain bookcase item placed again is empty.

### The four routes this slice had to find (each measured)

1. **The menu is opened by the mod, not the engine.** `Registrar::block_container`
   declares the container and its content menu, but at `0a875da` the engine's
   plain-click path (`game.rs::open_menu` → `open_mod_menu`) does **not** open a
   mod block's content menu: a vanilla barrel beside a bookcase opened 27 slots
   from the same click, the bookcase opened none (probe run
   `biblio-probe2`). The proven route (`rftoolsstorage`, `functionalstorage`,
   both green in game) is `Hooks::right_click_block` → `Player::open_menu(server,
   entity)`; both of those ports open their own menus that way, which is why
   their legs pass. `support::right_click_block` does the same, cancelling the
   click on both sides so a held item is not used behind the menu.
2. **The comparator answer needs a cache.** `BlockPart::analog_output` is given a
   level host only, which cannot read a block entity, so the tick reads the slots
   and stores the answer in glue (`support::Core::signal`), and
   `level_tick_post` asks the neighbours of a changed bookcase to re-read
   (`Level.updateNeighbourForOutputSignal`) — the pattern `functionalstorage`
   proved at this pin. The cache is aged by that same tick clock and does not
   grow without bound.
3. **A broken container spills by the engine's own path.** `spill.rs:485`
   (`BaseContainerEntity.preRemoveSideEffects` → `Containers.dropContents`)
   already spills a mod container's contents on removal. The port therefore
   writes **no** `minecraft:block_entity_data` payload: the contents are on the
   ground, and carrying them twice is not upstream's behaviour either. (The
   `block_drops` route ARCHITECTURE.md §3 documents is for a storage block whose
   contents would otherwise vanish; here they do not.)
4. **The filter is enforced in the tick.** `ModContainer` has no per-slot filter
   and no per-slot stack limit, so a non-book that reaches a bookcase slot
   through a hopper is handed back by the tick (with the stack spawned at the
   block, as `Block.popResource` would) — upstream's `isValid` refuses it at
   insert time; the visible difference is one tick.

### Red → green

The pure rules were written first and failed to compile: **25 `E0425` errors**
for `slots`, `menu`, `signal`, `enchant_power`, `BOOKCASE`, `SHELF` and
`BOOKCASE_SLOTS` (`../_shared/evidence/bibliocraft/runtime-tests-red.log`:

```
error[E0425]: cannot find function `signal` in this scope
   --> src/runtime.rs:426:20
error[E0425]: cannot find function `enchant_power` in this scope
   --> src/runtime.rs:439:20
error: could not compile `bibliocraft` (lib test) due to 25 previous errors
TEST_EXIT:101
```

The enchanting-power rule was then **dropped from the slice** (see Gaps: the
hook is never dispatched at this pin), so the shipped rules are `slots`,
`menu` and `signal`, plus the two container tests in `support`) — 18 tests now.

In game, four red runs found four facts before green:

| red | what it taught | fix |
|---|---|---|
| `FAIL: the unmodded game placed a Bibliocraft block` (control leg) | the control cell at `40 80 20` is a hillside in a fresh Overworld, not air | probe `40 200 20`, and assert the cell is air first |
| `FAIL: no container menu opened at 8,80,16 (screen=playing)` | the engine does not open a mod content menu from a plain click (route 1 above) | `right_click_block` + `Player::open_menu` |
| `FAIL: the click on 11,79,16 failed` | the chest is in the floor; its reachable face is `up`, not `south` | click the top face |
| `FAIL: the replaced bookcase holds 0 books, expected the 2 it was broken with` | the engine already spilled the books as loose item entities (route 3) | assert the spill, not a carried payload |

### In-game evidence (0.2.3, launcher-built `0a875da`)

`../_shared/evidence/bibliocraft-e2e/` — `e2e.log` (`PASS` + `EXIT:0`),
`e2e-counterfactual.log` (`COUNTERFACTUAL=1`, `EXIT:0`), `e2e-selftest.log`
(`SELFTEST=1`, `EXIT:1`), `check-e2e-logs.py --strict` 3/3. The phases this
slice adds, with the values the run printed:

| assertion | value in the log |
|---|---|
| the bookcase's menu shows its container slots | `bookcase menu slots: 16` |
| a book goes into slot 5 through the menu | `slot 5 (300+5) holds a plain book` |
| a plain book answers no comparator | `wire power with a plain book in slot 5: 0` |
| a redstone book in slot 4 answers 3 | `wire power with a redstone book in slot 3: 3` |
| the same book in slot 1 answers 0 (the book's own scale) | `wire power with the redstone book in slot 1: 0` |
| the bookcase hands a stone back | `slot 309 is empty again: the bookcase refused the stone` |
| a hopper above fills it | `books in the bookcase after the hopper: 3` |
| a hopper below empties it into a chest | `books in the chest: 3` |
| the shelf's menu is 4 slots and it keeps a stone | `shelf menu slots: 4`, `the shelf kept the stone the bookcase refuses` |
| a broken bookcase spills its books and drops itself | `books in the break reply: 2`, `on the ground 2, carried 0` |
| the item placed again is empty | `books in the replaced bookcase: 0` |

The comparator assertions are read from the **wire's own `power` state**, not
from the port's code: a comparator at `x+1` facing west reads the bookcase at
`x` (`diode_input_signal` reads `pos + facing`) and drives a wire at `x+2`.

### Traps this slice cost (for the next agent)

1. **`ctl select 0` is refused** — hotbar slots are 1..9 (`agent.rs:1440`); a
   `clear @s` leaves an empty hand anyway.
2. **`ctl break`'s reply lists the spilled contents** (`"drops":{"bibliocraft:oak_bookcase":1,"minecraft:book":2}`),
   which is the engine's own report — but a spilled stack that lands at the
   player's feet is picked up on the next tick, so count ground **and**
   inventory.
3. **`ctl interact` needs the face a player can reach.** A block inside the floor
   is clicked on `up`.
4. **The control leg's probe cell must be air in a fresh world**; `40 80 20` is
   a hillside. `y = 200` is air in every Overworld.
5. **A content-menu assertion needs `--offscreen`** (trap #21 of HANDOVER §9d);
   these legs launch `--offscreen`, never `--headless`.

## Hooks

Slice 1 answered no game moment (one `impl Hooks` with no method). Slice 2
answers three, and everything else that belongs to one block or one block entity
is a **Part** attached to its type (`support.rs`):

| hook / Part moment | what it does | upstream counterpart |
|---|---|---|
| `Hooks::register` | the two block-entity types, their containers (16 / 4 slots, every face, the menu each opens) and each type's Part | `BCBlockEntities.BOOKCASE`/`SHELF`, `Capabilities.ItemHandler.BLOCK` |
| `Hooks::right_click_block` | a click opens the block's content menu (`Player::open_menu`) | `BookcaseBlock.useWithoutItem` → `getMenuProvider` |
| `Hooks::level_tick_post` | a changed bookcase's neighbours re-read its comparator answer | `Level.updateNeighbourForOutputSignal` |
| `BlockPart::has_analog_output` / `analog_output` | the comparator reads the highest redstone book's slot index | `BookcaseBlock.hasAnalogOutputSignal`/`getAnalogOutputSignal` |
| `BlockEntityPart::block_entity_ticks` / `block_entity_tick` | size the slots once, hand back a non-book, note the comparator answer | `EntityBlock.getTicker`, `isValid` |
| `BlockEntityPart::screen` | the menu's slot layout (2 × 8 / 2 × 2) | `BookcaseMenu.addSlots`, `ShelfMenu.addSlots` |

No `[[injection]]` ever existed, in either format; the `[[module]]` plan is gone
with the SDK format.

## Content (`.hmod`)

The content is the package root since 0.2.0 (`assets/bibliocraft/`,
`data/`); at 0.1.0 it was the `content/` root of the retired split package. The
generator `tools/gen_content.py` copies the upstream MIT models (bookcase,
shelf, seat, desk bell and their `template/*` parents), the four item
definitions, the four recipes and the five lang keys, then writes the 26.3
block declarations, blockstates, loot tables, tags and creative tab. The
bookcase/shelf/seat models reference **vanilla** plank/wool textures and the
desk bell references vanilla iron/stone, so this slice ships **no textures of
its own**.

The only upstream rewrite is the removal of NeoForge's `"type":
"bibliocraft:…"` key from the blockstate variants (26.3 uses plain
`model`/`x`/`y`/`uvlock`).

## Deviations and gaps

1. **Storage ported (slice 2); the rest is not.** The bookcase's 16 slots, its
   book filter, its menu, its comparator answer and the contents a broken one
   spills are in (see `## Slice 2`), and so is the shelf's 4-slot menu. Still
   open: the bookcase's **enchanting-table bonus** (`blocked`, Gaps below), the
   seat does not spawn a `SeatEntity` and does not drop a seat back above
   (`SeatBlock.java:74-145`), and the desk bell does not ring on use or on a
   redstone signal (`DeskBellBlock.java:49-62`). Those need an entity and a
   sound hook and are later slices.
2. **Table deferred — superseded by slice 6 (0.2.6).** Its collision depends on
   `type` *and* `facing` (`TableBlock.java:89-107`), and the content `shapes`
   selector then read only one template property. The schema has since gained
   multi-property shape tables, and slice 6 carries the oak table with them
   (click-to-swap display and cloth tint remain open, see Slice 6).
3. **Waterlogged is a declared state, not fluid logic.** The state binds and
   reads back, but the content block does not implement
   `SimpleWaterloggedBlock`'s placement/fluid behaviour, so placing it in
   water does not set `waterlogged=true` automatically. This is a content
   template-class limit (the template supplies the state, not the interface).
4. **Occlusion is the template's.** Upstream marks the bookcase, shelf, seat
   and desk bell `noOcclusion()`; the content schema has no `no_occlusion`
   field, so they inherit the full-cube occlusion of
   `white_glazed_terracotta`/`oak_log`/`mangrove_roots`. Shapes, light and sounds are
   correct; only neighbour-face culling differs.
5. **Wood and colour coverage.** Slice 1 carried only `oak` and `black`;
   every wooden family now exists in all 12 wood types (slice 7) and every
   seat colour in every wood type (slice 8, 192 seats) - closed.
6. **The seat carries an extra `axis` state.** The seat uses the `oak_log`
   template to keep the declared `occupied`/`waterlogged` fan-out valid; the
   upstream seat has no `axis`, so `axis=x/y/z` are three extra states. The
   model and shape ignore the axis; the e2e binds all 12 states.
7. **Desk bell requires a pickaxe** (`requires_tool: true`, copied from
   `Blocks.IRON_BLOCK`); the wood blocks drop by hand and are in
   `minecraft:mineable/axe`.
8. **No sounds, particles or animations** are carried. The desk bell's four
   `.ogg` files and `sounds.json` entry are deferred with the sound hook.
9. **One item per bookcase slot is not expressible.** Upstream gives the
   bookcase `slotCapacity 1`; `ModContainer` has no per-slot limit, so a slot
   takes the item's own stack size. A book stack in one slot still answers the
   comparator by that slot's index, and the menu is unchanged.
10. **The book filter is one tick late.** Upstream's `isValid` refuses a
    non-book at insert time; the tick hands it back instead (one tick later,
    spawned at the block). A hopper therefore cannot permanently fill a
    bookcase with stone, but it moves the stack in and out.
11. **The enchanting-table bonus is not ported (`blocked`).**
    `BookcaseBlock.getEnchantPowerBonus` adds `0.125` per non-empty slot. The
    SDK declares a `enchant_power_bonus` BlockPart hook, but the game at
    `0a875da` **never dispatches it**: `grep -rn "enchant_power_bonus"
    horizon/crates --include=*.rs` finds nothing, and the enchanting table
    counts blocks in `#minecraft:enchantment_power_provider` instead
    (`game/stations.rs:645-676`, `count_bookshelves`). The hook's host is a
    `&dyn Host`, which cannot reach a level or a block entity (`levels()` is a
    server-only service), so the count could not be read either. The bookcase is
    deliberately **not** in that provider tag: the tag is static, so an *empty*
    bookcase would be worth a whole bookshelf. The in-game leg asserts the gap
    (`info.bookcases` stays 0 behind a full bookcase and 1 behind a vanilla
    bookshelf) so it fails the day the pin consults the hook.

Skills: superpowers/using-superpowers, brainstorming, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices, rust-port

## Verification (0.2.3)

The full ladder, its commands and every line of output are in
[`VALIDATION.md`](VALIDATION.md); the evidence files live in
`../_shared/evidence/bibliocraft/` (ladder) and
`../_shared/evidence/bibliocraft-e2e/` (the game legs), and every log prints the
`SIZE`/`SHA256`/`VERSION`/`PIN` it ran against. The headline:

| check | result |
|---|---|
| `cargo test --offline` | **18 passed, 0 failed** (`sdk-test.log`) |
| `cargo clippy --all-targets -- -D warnings` | exit 0, 0 warnings (`sdk-clippy.log`) |
| `cargo fmt --check` | exit 0 (`sdk-fmt.log`) |
| two builds after `rm -f Cargo.lock` | **`cmp`-identical**, 41,697 B, SHA-256 `fe1eba2d…6185` |
| `cargo horizon-mod check` | `bibliocraft 0.2.3 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, exit 0 (`sdk-check.log`) |
| `fits --build 0a875da` | `0a875da  made for`, exit 0 (`sdk-fits.log`) |
| `fits --build 0b14f8a` | `0b14f8a  fits`, exit 0 (`sdk-fits-other.log`) |
| `verify-sdk-package.py bibliocraft` | **1/1** (runtime byte-identical, no `Cargo.lock`, 56 entries) |
| `tools/e2e.sh` | `PASS` + `EXIT:0` (`e2e.log`) |
| `COUNTERFACTUAL=1 tools/e2e.sh` | `PASS (counterfactual)` + `EXIT:0` |
| `SELFTEST=1 tools/e2e.sh` | `FAIL: SELFTEST: expected the bookcase menu to show 27 slots, found '16'` + `EXIT:1` |
| `check-e2e-logs.py bibliocraft-e2e --strict` | 3/3 |

The two false paths the ladder had to avoid: the first package builds at this
version reported `fits --build 0b14f8a` failing on a local `Block` type (fixed
by the `Piece` rename), and the `open_mod_menu` route was dead in game (see
[`## Slice 2`](#slice-2--the-bookcase-and-the-shelf-are-storage-023-2026-11-21),
route 1).

## Verification (0.1.0, historical)

> **Historical since 2026-11-18.** Everything in this section was measured for
> the retired `.hnmod` bundle (0.1.0) and its `content/` dev-mod root, at Horizon
> `83ad384f` / mixins `e8cd0aa3`. The format changed (Horizon's mod-API merge
> #16941); the *behaviour* evidence below still stands, the *commands* do not.
> The SDK package's own ladder is in
> [`## Migration to the SDK format`](#migration-to-the-sdk-format-020-2026-11-18).
> **The 0.1.0 e2e logs were scratch files under `/tmp/opencode/` and are gone**
> (checked 2026-11-18); the run results recorded below are what survives, and no
> in-game claim about the SDK package is made anywhere.

### Runtime (standalone crate)

| Check | Command | Result |
|---|---|---|
| fmt | `cargo fmt --all -- --check` | exit 0 |
| tests | `cargo test --locked --offline` | **11 passed**, 0 failed |
| clippy | `cargo clippy --all-targets --locked --offline -- -D warnings` | exit 0, **0 warnings** |

TDD: the first `cargo test` failed with **62** `E0425`/`E0433` errors for
`Facing`, `Block`, `Box3`, `rotate_y`, `bookcase_shape`, `shelf_shape`,
`seat_shape` and `desk_bell_shape` before the model existed
(`/tmp/opencode/bibliocraft-runtime-red.log`).

### Content

| Check | Command | Result |
|---|---|---|
| build | `cargo-horizon-mod horizon-mod build` (in `content/`) | exit 0, built `target/horizon-mod/bibliocraft.hmod`, delivered as `bibliocraft.hmod` |
| check | `cargo-horizon-mod horizon-mod check bibliocraft.hmod` | exit 0, `bibliocraft 26.1.2-1.7.1 (mod, API 0.2, both)`, **14,575 bytes**, SHA-256 `3f4af3ec…dfef5f`, 41 files, unsigned, "no code: content only" |

Delivered `.hmod`: [`bibliocraft.hmod`](bibliocraft.hmod), **14,575 bytes**,
SHA-256 `3f4af3ec5635e48d3458b3c6e450d3bf1d7597c3b7cf00c4d490bd177dafef5f`,
**41 files**.

### In-game e2e (`tools/e2e.sh`, offscreen, The End)

| Run | Result | Log |
|---|---|---|
| default | **PASS** (exit 0): 30/30 states bind; the bookcase faces south/north/east/west from the four sides; all four blocks place and drop themselves; the vanilla `white_glazed_terracotta` control drops only itself; all four recipes craft (stick control empty); tags contain the blocks; the tab lists 4 and all 4 items give; unknown ids refused | `/tmp/opencode/bibliocraft-e2e-port.log` |
| counterfactual (`COUNTERFACTUAL=1`) | **PASS** (exit 0): the vanilla template refuses `waterlogged=true` and drops only itself, never a Bibliocraft item | `/tmp/opencode/bibliocraft-e2e-port-counterfactual.log` |
| negative (`COUNTERFACTUAL=1 NEGATIVE=1`) | **exit 1**, as required: the vanilla template dropped no `bibliocraft:oak_bookcase`, so the deliberately false assertion failed | `/tmp/opencode/bibliocraft-e2e-port-negative.log` |

The final runs above use the port's own fast build
(`target/horizon-cargo/fast/horizon-client`, built from the applied stage at
`c9d474d`). The first default run used the sibling `morered` fast build at the
same pin while this port's fast build was still compiling; the content is
loaded with `--dev-mod ports/bibliocraft/content` and is independent of that
build's native modules. Harness facts found:
`ctl place` uses the **server** player's rotation, so each facing test sets it
with `ctl command "tp @s x y z yaw pitch"`; `ctl break` only rolls loot when
the **client** reports survival (wait 20 ticks after `/gamemode survival`);
the 26.3 loot-table schema uses one `"condition"` object (not 1.21's
`"conditions"` list and `bonus_rolls`); and a full `/tmp` (tmpfs) silently
prevents content mods from loading, which first looked like missing loot.

### Staged pin (`stage → check → test → build`)

`HORIZON_MIXINS=…/horizon-mixins python3 tools/horizon.py <step> --horizon
…/horizon` with `CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=2`; `check`/`test`/`build`
reused the applied stage (`HORIZON_MIXINS_REUSE=1`) so the generated tree was
not re-applied between steps.

| Step | Result |
|---|---|
| stage (apply) | exit 0, `stage_changed: true`, 1 module, 0 injections, 1,702 s (the machine was heavily loaded; the earlier quiet stage took 214 s) |
| check | `cargo_exit: 0`, **0 warnings** (`/tmp/opencode/bibliocraft-check.log`; build state cleaned) |
| test | `cargo_exit: 0`, **11 passed; 0 failed; 531 filtered out**, **0 warnings** (`/tmp/opencode/bibliocraft-test.log`; filter `game::bibliocraft::tests`; build state cleaned) |
| build | `cargo_exit: 0`, **0 warnings**, `target/horizon-cargo/fast/horizon-client` (81,601,872 bytes; build state cleaned) |
| ctl (for the e2e) | `cargo_exit: 0`, **0 warnings**, `target/horizon-cargo/fast/horizon-ctl` (build state cleaned) |

The module is test-only in the non-test build (`#[cfg(test)] mod model`), so the
staged `horizon-client` has no unused items and the check is warning-free.
After verification the port's `target/` and `content/target/` build state were
removed (sources, `notes.md`, `content/` and the delivered `.hmod` remain), per
the campaign disk-hygiene rule.

## Upstream defects fixed

**None found in this slice**, and two candidates were checked:

- the comparator's answer is the *slot index*, so a redstone book in slot 1
  (index 0) gives no signal. That looks like an off-by-one but is the mod's
  stated design — `item.bibliocraft.redstone_book.text` in the jar's own lang
  spells the scale out ("Slot 1 (top left) yields no signal. Slot 2 yields a
  signal strength of 1 … slot 16 … 15"), so the port keeps it and the e2e
  asserts both ends of it;
- `#bibliocraft:bookcase_books` lists several **optional** foreign guide books
  (`actuallyadditions:booklet`, `ftbquests:book`, …). They are not in the
  registry, so the port declares the two vanilla tags and its own redstone book
  only; the carried tag is incomplete by design, not broken.

## Upstream source

Repository `https://github.com/MinecraftschurliMods/Bibliocraft-Legacy`,
branch `main`, commit `3572b71fed1429556068173c51308be5dff9d33b` (version
`26.1.2-1.7.1`), **MIT**. Re-cloned (shallow, the tag checked out) for slice 2
at `/tmp/opencode/bc-upstream` and deleted after the findings above were
recorded; the files read are named in `## Slice 2`. Area-level findings with file:line citations are in
[`../_shared/upstream/bibliocraft/FINDINGS.md`](../_shared/upstream/bibliocraft/FINDINGS.md);
the clone was deleted after the findings were recorded.

## Skills and references used

- superpowers (slice 2): `using-superpowers`, `brainstorming` (choosing the
  storage family over the seat entity and the desk bell), `writing-plans` (the
  slice plan), `test-driven-development` (the red `E0425` run before the rules
  existed, then the glue), `systematic-debugging` (four in-game red runs turned
  into four facts, `## Slice 2`), `verification-before-completion` (every claim
  in `VALIDATION.md` is a command and its output, on the delivered bytes).
- Beautiful Rust (slice 2): `rust-best-practices` (`Piece` over `Block` for the
  model enum, named constants for every upstream number, `expect` with a reason
  on the two `block_entity_part` attaches, `#[expect(…, reason)]` on the one
  `needless_update`, no `unwrap`, `cargo fmt` + clippy `-D warnings`), `rust-port`
  (the upstream Java read as behaviour only).
- superpowers (slice 1): `test-driven-development` (the runtime model's tests were run
  before the model existed and failed to compile; the in-game content test was
  run red before the content root was built),
  `systematic-debugging` (any in-game failure is diagnosed from the harness
  log before a fix), `verification-before-completion` (every claim below is a
  command + output).
- Beautiful Rust `rust-best-practices`
  (`ports/_shared/skills/BeautifulRust/skills/rust-best-practices/SKILL.md`):
  expressive `Block`/`Facing`/`Box3` types, documented public items, no
  `unwrap`, `cargo fmt` + clippy `-D warnings`.

## Re-pin `83ad384f` — `occludes: false` (2026-11-06)

Migrated to Horizon `83ad384f48d0742746d518737511882680aab5b7` / mixins
`e8cd0aa38cffef49cb2e088ef716baa107148c02` (`mixin_schema` 6, `game.rs`
`996432b9…`). The new content schema has `properties.occludes` (and the
multi-property `shapes` / `collision_shapes` tables), so gap 4 above is closed
for the four slice-1 blocks: each JSON now carries `"occludes": false`, matching
upstream's `noOcclusion()`.

- Content: rebuilt with the pin's `cargo-horizon-mod`; `bibliocraft.hmod`
  14,613 bytes, SHA-256 `262da0d4…5c74b`, 41 files, `no code: content only`.
  The old tool rejects the field (`unknown field occludes`); the new one
  accepts it — that is the schema differential.
- Tests: 11 runtime tests passed; clippy `-D warnings` clean.
- E2E with a new-pin client: default PASS, counterfactual PASS, negative run
  exit 1 as required. Logs: `/tmp/opencode/biblio-e2e-repin.log`,
  `...-cf.log`, `...-neg.log`.
- The multi-property table (`type` × `facing` + `collision_shapes`) is now
  expressible but was not added: the upstream checkout with the table model/
  textures is not present under `_shared/upstream/bibliocraft` (only
  `FINDINGS.md`), so the decorative table would need a re-clone or a
  hand-authored model first. This is an asset gap, not an API gap.

## Migration to the SDK format (0.2.0, 2026-11-18)

Horizon's mod-API merge (#16941, launcher ≥ 0.2.70, PR #17992) retired `.hnmod`: the registry
closed every `.hnmod` submission on 2026-11-18 with one reason, and an `.hnmod` no longer loads.
**This is a first publication** — there was no submission of this port to supersede — so 0.2.0 is
the first version under the SDK, not a republish of a closed PR.

Pins: SDK nightly **`0b14f8acfd97fa2c750e42795249dcc981178ca4`** (2026-11-18, `package_format` 6,
`content_api` "0.2"), mixins **`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`**, `cargo-horizon-mod`
from `horizon-rust/horizon@448cd693`. The SDK is cached in-tree at `../_shared/sdk/0b14f8a/` and
was copied into `.horizon/sdk/` (gitignored) so every build is offline.

### Done in this order

1. The retired layout moved to `../_shared/evidence/bibliocraft/retired-hnmod-0.1.0/` **before**
   the first `cargo horizon-mod build` (the packer documents `unexpected package path` for a
   retired `.rs`/`.toml` at the root — trap 1).
2. `src/runtime.rs` copied with `cp` and proved with `cmp` **and** `sha256sum`
   (`a808cb1e…efab`, identical to the retired file).
3. `cargo test` on the new crate with **only** `pub mod runtime;` in `src/lib.rs` — **11 passed,
   0 failed**, i.e. the pure model is green *before any glue exists* (campaign rule).
4. Only then `src/lib.rs` gained the one `impl Hooks` (no method — this slice has none), the
   manifest was written, and the ladder re-ran green.

### File map

| 0.1.0 path | 0.2.0 | Evidence |
|---|---|---|
| `mixins/bibliocraft/horizon-mixin.toml` (1 `[[module]]`, **0 `[[injection]]`**) | gone; identity and pins are `horizon-mod.toml` | `retired-hnmod-0.1.0/mixins/` |
| `mixins/bibliocraft/runtime.rs` (module **and** crate lib) | `src/runtime.rs`, **byte-identical**, `pub mod runtime;` | `retired-hnmod-0.1.0/mixins/bibliocraft/runtime.rs` |
| `Cargo.toml` (`[lib] path = "mixins/…/runtime.rs"`, `rust-version = "1.95"`, `publish = false`) | `Cargo.toml` (`[lib]` default `src/lib.rs`, one dep: `horizon-mod-api` from `.horizon/sdk/`) | `retired-hnmod-0.1.0/` (moved) |
| `content/horizon-mod.toml` (`version = "26.1.2-1.7.1"`) | the root `horizon-mod.toml`: `version = "0.2.0"`, `api = "0.2"`, `capabilities = ["registries"]` + `[native]` | `retired-hnmod-0.1.0/content/horizon-mod.toml` |
| `content/assets/` + `content/data/` | `assets/` + `data/` at the package root — **40 files, every size + sha256 unchanged** | `retired-hnmod-0.1.0/content/` |
| `content/bibliocraft.hmod` (14,613 B content-only carry) | not needed: one package carries content and code | `retired-hnmod-0.1.0/content/target/horizon-mod/` and `retired-hnmod-0.1.0/bibliocraft-0.1.0-content.hmod` |
| `bibliocraft.hmod` (delivered 0.1.0 content package, 14,613 B) | `bibliocraft.hmod`, 24,181 B — native + content | `retired-hnmod-0.1.0/bibliocraft-0.1.0-content.hmod` |
| `compatibility.json` (`83ad384f` + `game.rs` sha) | `[native] horizon`/`mixins`/`game` in the manifest | `retired-hnmod-0.1.0/compatibility.json` |
| `rust-toolchain.toml` (1.95.0) | gone: the pinned build decides the toolchain | `retired-hnmod-0.1.0/rust-toolchain.toml` |
| `tools/horizon.py` (stage/check/test/build/ctl) | gone: no staging in the SDK format | `retired-hnmod-0.1.0/tools/horizon.py` |
| `Cargo.lock` (170 B) | not kept: it is packed and changes the artifact (imfast's migration trap 5) | not kept |

**Kept and updated:** `tools/e2e.sh` (now launcher-built: `GAME=`, optional `CONTROL_GAME=`,
`SELFTEST=1`, and an `EXIT:<status>` line), `tools/gen_content.py` (writes the package root's
`assets/`+`data/`, no manifest), `tools/craft_check.py`, `notes.md`, `REPIN-AUDIT.md`,
`LICENSE`, and the new `LICENSE-NOTICE.md` (the 0.1.0 port had no provenance file, and the package
must carry it inside itself).

### The plan → package table (every `[[module]]` and `[[injection]]` mapped)

The retired plan had **one module and no injection**, so this table is short and complete:

| 0.1.0 plan entry | 0.2.0 home | Note |
|---|---|---|
| `[[module]] id = "runtime"`, `file = "crates/horizon-client/src/game.rs"`, `name = "bibliocraft"`, `source = "runtime.rs"` | `src/runtime.rs` + `pub mod runtime;` | an ordinary Rust module now; nothing is injected into the game crate, and the model's items are `#[cfg(test)]`, so the non-test build has no unused items |
| *(no `[[injection]]` at any point)* | the one `impl Hooks` with **no method** | slice 1 answers no game moment. `Registrar::…` declarations are not needed either: the blocks, items, loot, recipes, tags and tab are content files the game reads itself |
| `game::bibliocraft::tests` (the staged filter that ran the 11 tests) | `runtime::tests` via plain `cargo test` | no staging, no `horizon.py test` |

No hook lost a home, and no gap was created by the format: the behaviour is unchanged because
there was never any glue beyond the module declaration.

### Manifest field mapping

| 0.1.0 / retired | 0.2.0 `horizon-mod.toml` |
|---|---|
| `horizon-mixin.toml [mod] id` | `id = "bibliocraft"` (also the resource namespace) |
| `[mod] version = "26.1.2-1.7.1"` (upstream's) | `version = "0.2.0"` — the **port's** version (the registry entry, the file and the release must agree) |
| `[mod] priority = 100` | gone; ordering is `#[listener(priority = …)]`, unused here |
| `[compatibility] horizon_revision` | `[native] horizon = "0b14f8a…"` (40 hex) |
| bundle mixins revision | `[native] mixins = "e59da909…"` — **it moved** (`d9c83d7` → `e8cd0aa3` → `e59da909`) |
| — | `[native] game = "26.3"` |
| `content/horizon-mod.toml` `api`/`side`/`capabilities` | the same three at the root: `api = "0.2"`, `side = "both"`, `capabilities = ["registries"]` |
| `authors` | `["Minecraftschurli", "IchHabeHunger54", "AdLf0208"]` (the port author added) |
| `description` | rewritten to state the slice and what is not ported |
| — | `namespaces`/`experimental`/`dependencies`/`inject`: absent (nothing to declare) |

**Measured correction to the migration recipe.** `ports/imfast/notes.md` trap 7 says `license`,
`homepage` and `issues` are **not** manifest fields and that `build` strips them. The tool in use
(`448cd693`) disagrees: `horizon-mod-package`'s `Manifest` has all three as optional fields, and
`pack_directory_with` copies the manifest **verbatim** into the zip (`manifest.rs:1180-1190`), so
nothing is stripped. This port still omits them — the brief's field list is authoritative and the
fields are optional — and carries the licence as `LICENSE` + `LICENSE-NOTICE.md` plus the header
comment, which is what the Mods screen reads from the packaged files anyway.

### The ladder (every step through `build-slot.sh`, `CARGO_INCREMENTAL=0`)

There is no staging step in the SDK format: the crate compiles in place against `.horizon/sdk/`.

| Step | Command | Result |
|---|---|---|
| runtime, glue-free | `cargo test --offline` (only `pub mod runtime;`) | **11 passed, 0 failed** (`evidence/bibliocraft/sdk-runtime-green.log`) |
| tests, with the glue | `cargo test --offline` | **11 passed, 0 failed**, 0 doc tests (`sdk-test.log`) |
| lints | `cargo clippy --all-targets -- -D warnings` | exit 0, **0 warnings** (`sdk-clippy.log`) |
| format | `cargo fmt --check` (**not** `--all`) | exit 0, empty diff (`sdk-fmt.log`) |
| package | `rm -f Cargo.lock && cargo horizon-mod build` | `SDK 0b14f8a … in ./.horizon/sdk`, `Built ./target/horizon-mod/bibliocraft.hmod`, EXIT 0 (`sdk-build.log`) |
| second build | the same, again after `rm -f Cargo.lock` | **byte-identical**: 24,181 B, sha256 `48544f9e8306b7ffa4c2934e0f6c46756aaf40eb29540d9dc2f99e9fae33105e` (`sdk-build-second.log`, `sdk-sha256-second.txt`, `cmp` clean) |
| registry check | `cargo horizon-mod check bibliocraft.hmod` | `bibliocraft 0.2.0 (native-mod, format native-1/0b14f8a…/e59da90…, for 26.3)`, 24,181 B, sha256 `48544f9e…3105e`, unsigned, **EXIT 0** (`sdk-check.log`) |
| machine form | `… --json` | `{"ok":true,…,"kind":"native-mod","size":24181,"version":"0.2.0"}` (`sdk-check-json.log`) |
| fits the pinned build | `cargo horizon-mod fits bibliocraft.hmod --build nightly` | `Bibliocraft Legacy:` / `0b14f8a  made for`, **EXIT 0** (`sdk-fits.log`) |
| entries | `unzip -l bibliocraft.hmod` | **48 files**: `horizon-mod.toml`, `Cargo.toml`, `LICENSE`, `LICENSE-NOTICE.md`, `README.md`, 40 `assets/`+`data/` files, `src/lib.rs`, `src/runtime.rs`, `uses.json`; **no `Cargo.lock`**, no `tools/`, no `target/` (`sdk-entries.log`) |
| the model inside the package | `unzip -p bibliocraft.hmod src/runtime.rs \| sha256sum` | `a808cb1e…efab` = the retired file = `src/runtime.rs` |
| what it uses | `unzip -p bibliocraft.hmod uses.json` | 19 entries (`sdk-uses.json`) |

`uses.json` is the honest summary of a content-only native package: **0 hook entries and 0 method
entries** (there is nothing to call), plus `capability:registries`, `macro:horizon_mod`,
`trait:Hooks`, `part:block`, the two handles (`Block::new`, `Tag::id`) and 13 content-schema types
(`Block`, `BlockProperties`, `BlockShapes`, `BlockStateProperty`, `Compound`, `PushReaction`,
`RandomTicks`, `RenderShape`, `ShapeEntityKind`, `StateLight`, `Tag`, …). They come from the content
behaviour rows (`horizon/block/*.json`), which is the package's real surface — a content-only native
mod is exactly as large as its declarations.

### Traps new to this port (each cost a step here)

1. **The packer walks the whole project root and refuses only stray `.rs`/`.toml`.**
   `horizon-mod-package`'s `walk` takes everything that is a `source_file` and errors on any other
   `.rs`, or any `.toml` that is not the manifest (`manifest.rs:1116-1118`). So the retired
   `mixins/bibliocraft/runtime.rs`, `mixins/bibliocraft/horizon-mixin.toml`,
   `rust-toolchain.toml` and `content/horizon-mod.toml` are all blockers — while `tools/*.py`,
   `tools/*.sh`, `notes.md`, `REPIN-AUDIT.md` and `compatibility.json` are simply ignored. Ignored is
   not packed: `directory_files` selects the content, the source files and the icon only, so `tools/`
   never enters the zip, and `README.md` does, through `source_file`'s root-document rule. Move the
   retired tree first, then build once: a failure here is the packer's, not code's.
2. **`cargo horizon-mod` is installed on this box only.** The first packaging attempt forwarded to
   the second machine and died in one second with `error: no such command: horizon-mod` (exit 101);
   the far box has no such cargo subcommand. Compile steps (`test`/`clippy`) forward fine, so the
   split is: `build`/`check`/`fits` run `BUILD_LOCAL=1`, the compiles stay forwarded.
3. **A forwarded command starts *in the port*, not in the campaign root.** The brief's
   `bash -c 'cd ports/bibliocraft && …'` wrapper answers `cd: ports/bibliocraft: No such file or
   directory` on the far box (cwd is `/home/deepseek/atm10/ports/bibliocraft`). The wrapper that
   works on both is `cd ports/bibliocraft 2>/dev/null || true`.
4. **A native package with an empty `impl Hooks` is valid — and it is the honest shape here.** The
   registry check accepts it (`native-mod`, EXIT 0), `fits` accepts it, and `uses.json` carries no
   hook. Do not invent a hook (or a `Registrar` declaration) just to make the package look busier:
   the content files are what this slice is.
5. **The old deliverable has the same file name as the new one.** `bibliocraft.hmod` at the root was
   the 0.1.0 content-only package (14,613 B); `cargo horizon-mod build` + `cp` overwrite it. It was
   moved to `retired-hnmod-0.1.0/bibliocraft-0.1.0-content.hmod` *before* the build, so the
   comparison stays auditable.
6. **`check --json` is not a content report.** For a native package it prints
   `"capabilities": []` and `"side": null` while the manifest declares `["registries"]` and `"both"`;
   the text form also omits the capability. That is the native facts path, not a rejection — do not
   "fix" the manifest from it.
7. **The 0.1.0 e2e's two crutches are gone, and one assertion had to move.** `--dev-mod content/`
   no longer exists (the package carries its own content), and `NEGATIVE=1` (a false drop assertion
   read from a break reply) became `SELFTEST=1`, a false assertion read from the world
   (`block 28 80 20` is never `bibliocraft:oak_bookcase`). The creative-tab check no longer has a
   known path for free: it now looks in the game dir's `.horizon-cache/mod-content/` and next to the
   `GAME` binary, and fails naming both when neither exists.
8. **`gen_content.py` used to own a manifest.** Its `--out` default was `content/` and it wrote
   `content/horizon-mod.toml` (upstream's version string, no `[native]`). Pointing it at the package
   root without removing that write would have destroyed the pins on the next run; the manifest is
   now hand-maintained and the tool owns `assets/`+`data/` only.

### Gaps

Everything in *Deviations and gaps* above still stands (the table, the
declared-but-not-simulated `waterlogged`, occlusion, one wood type / one seat
colour, the seat's extra `axis`, the pickaxe-only desk bell, no sounds, one item
per bookcase slot, the one-tick filter, the blocked enchanting bonus). The
0.2.0 gaps are closed:

1. ~~**No in-game run of the SDK package.**~~ **Closed in 0.2.3**: the launcher
   builds this package and `tools/e2e.sh` runs on the built game — `PASS` +
   `EXIT:0`, the barrel counterfactual at `EXIT:0`, `SELFTEST=1` at `EXIT:1`
   (`../_shared/evidence/bibliocraft-e2e/`).
2. ~~**The native half compiles to nothing.**~~ **Closed in 0.2.3**: it now
   registers two block-entity types, two containers, two menus and their Parts,
   and answers three hooks.
3. ~~**`gen_content.py` was not re-run.**~~ **Closed in 0.2.3**: re-run against
   a fresh clone of the pinned tag, and the tree it writes is byte-identical to
   the delivered one.

Open for later slices (each named in the jar, none started):

| family | state |
|---|---|
| the seat's `SeatEntity`, riding, the seat back, `occupied` redstone | blocked(start_riding_target refuses Target::General at 7ec3f5b; spawn + declaration proven, mount refused — see Slice 5) |
| the desk bell's bell sound on use and on a redstone signal | tested (slice 4: empty-hand click rings once at 24,80,16, stone differential none, powered-support neighbour change rings again; see Slice 4) |
| the table (`type` × `facing` collision, its block entity) | tested (slice 6: craft taken, none/one/curve/straight read back, collision 80.1875 vs 80.0, slots spill on break; click-swap and cloth tint not ported) |
| the bookcase's enchanting-table bonus | blocked(count_bookshelves yields 0 in a real launch at 7ec3f5b — vanilla shelves included; code landed and unit-proven; see Slice 3) |
| the other furniture (clocks, labels, typewriters, printing tables, sword pedestals, armour stands, big books, shelf backs) | not ported (content + block entities; a later slice each) — all 12 wood types for bookcase/shelf/table are carried since slice 7, the full 192-seat matrix (16 colours × 12 woods) since slice 8, the fancy lamps (slice 9) and fancy lanterns (slice 10) are in, and the display cases (floor + wall, slice 11), the potion shelves (slice 12), the cookie jar (slice 13), the disc racks (slice 14) and the dinner plate (slice 15) are in; the families after them are recorded slice by slice below, the clipboard in slice 26 |

### Changelog (0.2.3)

> **0.2.3 — slice 2: the bookcase and the shelf are storage.** The two wood blocks now have block
> entities: the oak bookcase is a 16-slot, books-only container (`#bibliocraft:bookcase_books`) opened
> by a click, whose `bibliocraft:redstone_book` in slot *n* makes a comparator answer *n* (0–15, its
> own lang text's scale) and whose books spill when it is broken; the oak shelf is a plain 4-slot
> one. Both reach hoppers on every face, both have a content menu (`bibliocraft:bookcase`,
> `bibliocraft:shelf`), and the `redstone_book` item arrives with its shapeless book + redstone-torch
> recipe, one per stack and glinting. What changed since 0.2.0 for `api = "0.2"`: `src/lib.rs` gained
> `register`, `right_click_block` and `level_tick_post`; `src/support.rs` is new (the two Parts, the
> container declarations, the comparator cache, the menu layouts); `src/runtime.rs` gained the slot,
> menu and comparator rules and its `Block` model type was renamed `Piece` (a local `Block` made
> `fits --build 0b14f8a` report a false positive); `data/bibliocraft/horizon/{menu,item}/` and the
> book case tag are new. Built against SDK `0a875da` / mixins `e59da90` for 26.3, run in game
> (`PASS`/`EXIT:0`, counterfactual `EXIT:0`, selftest `EXIT:1`). Still open: the seat entity, the
> desk bell's bell sound, the table, the other wood types and colours, and the bookcase's
> enchanting-table bonus (`blocked(enchant_power_bonus never dispatched)`).

### Changelog (0.2.0)

> **0.2.0 — first publication, as an SDK `.hmod`.** Horizon's mod-API merge (launcher ≥ 0.2.70)
> retired `.hnmod` and closed every submission in that format; this port had not been submitted, so
> 0.2.0 is its first release. One flat `bibliocraft.hmod` now carries the code *and* the content —
> the oak bookcase, oak shelf, black oak seat and desk bell with their states, shapes, items,
> self-drop loot, the upstream shaped recipes, the tags and the `Bibliocraft` creative tab. What
> changed for `api = "0.2"`: the `.hnmod` container, its mixin plan and the separate `content/`
> package are gone (one archive, one manifest with the exact `[native]` pins); `src/lib.rs` is the
> one `impl mod_api::Hooks`, with no method because this slice answers no game moment; the content
> moved from `content/assets`+`content/data` to the package root, byte-identical; the pure furniture
> model is still `src/runtime.rs`, byte-identical, with its 11 tests. The behaviour and the gaps are
> unchanged — the bookcase/shelf inventories, the seat entity, the desk bell's ring and the table
> are still deferred. Built against SDK `0b14f8a` / mixins `e59da90` for 26.3; not yet run in game
> (no launcher here).

Skills: superpowers/using-superpowers, brainstorming, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices, rust-port

## Slice 3 (0.2.4, 2026-12-16) — the enchanting-table bonus, at pin `7ec3f5b`

Gate (evidence `../_shared/evidence/bibliocraft-topup/gate1.log`): this file's
tail carried no `Next slice` row, so the scoped goal is the Gaps-table row
`| the bookcase's enchanting-table bonus | blocked(enchant_power_bonus never dispatched) |`,
re-gated short at the working pin. At `7ec3f5b` the hook **is** dispatched:
`crates/horizon-client/src/game/blocks/bookshelves.rs:57` calls
`native_enchant_power_bonus` from `enchant_power`, which `count_bookshelves`
sums over the table's bookshelf offsets. Licence gate: `bibliocraft: MIT
status=ported -> dispatchable` (exit 0). Dispatch gate: `registry -> OURS on
main (status=ported): publish an Update, never an Add`. Manifest re-measured:
`0a875da` (retired) at 0.2.3, delivered package 41,697 B sha256
`fe1eba2d6982952cdba1041874471857f3cbddfccdda2dfae454e61572e88185`. Merge
state: author repo `AdLf0208/bibliocraft_legacy` exists (default branch
`main`, no open PRs, branches `main` only before this slice); upstream
registry `mods/bibliocraft.toml` on `main` heads at 0.2.3 after 0.2.0, owners
`["AdLf0208"]`, so the next version is an **Update**. Resume check: no prior
hosted run on this port at `7ec3f5b`; nothing adopted.

Recut: `repin-port.sh bibliocraft --bump patch --apply` flipped the manifest
to `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` / mixins `e59da909…` and
0.2.3 → 0.2.4 (the single bump this slice uses; 0.2.4 verified unused against
registry `main`). No other pin-breakage: the recut bytes pass the hosted
ladder and the full pre-existing e2e at the new pin unchanged (run
49666451903, below).

What shipped: `runtime::enchant_power(filled_slots) = filled × 0.125`
(upstream `BookcaseBlock.getEnchantPowerBonus`), answered by
`BlockPart::enchant_power_bonus` on the bookcase part from the same tick cache
the comparator uses — the read-only `Host` cannot reach a block entity, so the
tick counts the non-empty slots (after the book filter has handed back any
non-book) and the part reads the count back by `(dimension, pos)`. A reading
no tick has taken (client particles ask at the origin) leaves the game's own
answer untouched, and the bookcase stays out of the static
`enchantment_power_provider` tag, so an empty bookcase still gives nothing.

**In-game verdict: `blocked(count_bookshelves)` for the filled count.** The
dispatch exists at this pin, but in a real hosted launch the table counts 0
for every fixture: an empty Bibliocraft bookcase (**asserted 0**), a vanilla
bookshelf at the cardinal and at the corner offset, and the filled bookcase
with eight books — all read `info.bookcases: 0` off `ctl menu` with the
cells verified by `ctl block` in the same run (runs 49676634486,
49678906410, 49679943811, 49681090308). A diagnostic build whose part answered
2.0 unconditionally also read 0 (run 49684161889), so the part is never
reached from `count_bookshelves` in a real launch — the transmitter/provider
tag path in `game/blocks/bookshelves.rs:13-59` yields nothing there, although
the pin's own fixture test expects 1 for a vanilla bookshelf. Vanilla Java
counts 1 for that bookshelf, so this is an engine-side gap at `7ec3f5b`, not
this mod's behaviour to fake: the code above implements the hook contract
and is unit-proven (19 tests), the empty case is asserted in game, and the
filled case is recorded `blocked(count_bookshelves)` until the engine counts
in a launch again. Deviation 11 below is superseded by this verdict; its
text is kept as the record of the `0a875da` gap.

TDD: baseline 18 tests (Verification 0.2.3 table). Red first, hosted (run
49666451903): with only the new test added, `cargo test` failed
`error[E0432]: unresolved import super::enchant_power`, `EXIT:101`; the same
run's default e2e leg already passed at the new pin on the recut bytes
(`PASS` + `EXIT:0`, SELFTEST inverted leg green). Two harness defects found
and fixed on the way: the first red run (49664196506) failed `cargo fmt` on
the new test's long line, and its e2e leg died `missing package:
…/bibliocraft.hmod` because `tools/e2e.sh` baked the campaign path into
`CLONE`/`PORT` (the hosted prepare adaptation only rewrites the bare
`CLONE=`/`PORT=$CLONE/ports/<mod>` forms). The harness now derives the port
root from its own location and the shared-bin default names the current pin.

In-game assertion (new phase f in `tools/e2e.sh`, The End): an enchanting
table with the bookcase two blocks east through air reads
`info.bookcases` from `ctl menu`: **0** behind the empty bookcase (asserted),
0 observed behind a vanilla bookshelf at the corner offset and 0 observed
behind the bookcase filled with eight books through its own menu — the
filled count the pin's launch cannot reach, recorded above as
`blocked(count_bookshelves)`. The inverted `SELFTEST=1` leg first expects 99
and fails naming the observed count (`found '0'`). Screenshot (same run,
after the readings): the frame shows the enchanting table centred with the
oak bookcase at its east side — read open against the parsed readings, no
enchant particles, consistent with the count of 0; final run's frame sha256
`7a239aa60097ac124a0b236ca24a5f3daac763b5aee83465ffaa0296f786c259` (the
previous green run's frame was `06f0aa3b…8292ec`), PNGs deleted locally
after the checks per the screenshot protocol.

Per-part verdicts for the remaining Gaps rows (unchanged scope, no new claim):
the seat's `SeatEntity` (`SeatBlock.java:74-155`), the desk bell's sound
(`DeskBellBlock.java:49-62`), the table (`TableBlock.java:34-166`) and the
other wood types/colours remain `not ported` exactly as the table above
records; none was re-gated in this slice.

### Changelog (0.2.4)

> 0.2.4 — slice 3: re-cut at Horizon 7ec3f5b (mixins e59da909 unchanged),
> with the bookcase's enchanting-table bonus implemented against the hook
> that pin now dispatches: runtime enchant_power at 0.125 per filled slot,
> answered by the bookcase part from its tick's own count. What changed since
> 0.2.3 for api 0.2: runtime gained enchant_power and its test (19 tests);
> support gained the bonus cache, note_enchant and the BlockPart answer;
> tools/e2e.sh gained the enchanting phase, derives its port root instead
> of baking in the campaign path, and ends its failure logs with the FAIL
> line. Proven hosted at the new pin: the full ladder green, the whole
> pre-existing e2e green, the empty bookcase counts 0 in game, SELFTEST
> inverted naming the observed count. One honest limit: in a real launch
> at this pin the enchanting table counts 0 for vanilla bookshelves too
> (count_bookshelves never reaches a mod part there), so the filled bonus
> is blocked(count_bookshelves) in game until the engine counts again —
> the code answers the contract and is unit-proven. Still open: the seat
> entity, the desk bell's sound and redstone answers, the table, and the
> other wood types and colours.

Skills: superpowers/using-superpowers, test-driven-development, verification-before-completion; BeautifulRust/rust-best-practices

## Slice 4 (0.2.5, 2026-12-16) — the desk bell rings

Gate (evidence `../_shared/evidence/bibliocraft-desbell/gate1.log`): the
scoped row is slice 3's own Next slice, quoted there. Licence gate MIT exit
0; dispatch gate OURS-on-main Update route. Manifest re-measured 0.2.4 at
`7ec3f5b`, package 42,749 B sha256 `62f380b2…7764`. Merge state re-checked:
registry PR #2445 (`Update bibliocraft 0.2.4`) still **OPEN**, main's entry
still heads 0.2.3 — so 0.2.5 was verified unused against both. The
`blocked(count_bookshelves)` verdict stands unchanged (pin unchanged; see
Slice 3) and its empty-case leg is green again in this slice's run.

Upstream, re-read at tag `26.1.2-1.7.1` (shallow clone, deleted after):

| area | file | extracted |
|---|---|---|
| use | `DeskBellBlock.java:49-52` | `useWithoutItem` → `playSound` → SUCCESS |
| redstone | `DeskBellBlock.java:42-47` | `neighborChanged`: server-side, `hasNeighborSignal(pos.below())` → ring |
| sound | `playSound` + `BCSoundEvents.java:12` | `bibliocraft:desk_bell`, variable-range, BLOCKS, volume 1 pitch 1 |
| files | datagen `BCSoundDefinitionsProvider.java:24` | `desk_bell/` × 4 variants, subtitle `Desk Bell rings` |

Pin surface (each cited in the gate log): server emission
`LevelRef::play_sound(host, id, at, SoundSource::Blocks, 1.0, 1.0)`;
`BlockPart::neighbor_changed` on `LevelTicksHost` (`best_neighbor_signal`,
`schedule_block_tick`); `BlockPart::tick_block` on `LevelWriteHost`
(`play_sound`, source ordinal `SoundSource::Blocks as usize`);
`Hooks::play_level_sound_at_position` (both sides, server counted);
command registration per the bellsandwhistles pattern. One surface is
absent: `ctl events` has no sound kind (snapshot-diff kinds only), so the
ring-out is observed at the game's own PlayLevelSoundEvent and read back
through `/bibliocraft bell` — emission and observation are different
sides of the packet, and the stone-click differential still decides.

What shipped:

- Use: `right_click_block` rings the bell on an empty main hand and
  consumes the click (upstream SUCCESS); a held item's own use runs.
- Redstone: `neighbor_changed` schedules a one-tick `tick_block` while the
  support carries a signal (`best_neighbor_signal(below) > 0`, the same
  reading upstream's `hasNeighborSignal` makes); the tick rings only if
  the signal still stands. Deviation: upstream rings in the neighbour
  change itself; the pin's neighbour host cannot play a sound, so the
  ring lands one tick later.
- Sound carriage: the four MIT `.ogg` files and the `desk_bell` entry of
  the generated `sounds.json` (byte-verified against the tag), plus the
  subtitle lang key. `tools/gen_content.py` now carries all of it, so a
  regen reproduces the tree. Provenance: upstream repo tag
  `26.1.2-1.7.1`, MIT (`LICENSE`, `gradle.properties:23`); the jar in the
  licence cache carries byte-identical oggs.
- Readout: `/bibliocraft bell` answers `BIBLIO_BELL rings=<n> last=<x>,<y>,<z>`
  from the PlayLevelSoundEvent sensor (server side only, counted once).

TDD: baseline 19 tests. Red first, hosted (run 49691916972, after a long
GitHub secondary-limit backoff; Circle route dispatch failed 401 and the
run went out on the recorded GitHub override): `error[E0432]: unresolved
imports DESK_BELL, DESK_BELL_SOUND, bell_rings_on_neighbor,
bell_rings_on_use`, `EXIT:101`, headline e2e already PASS in the same run.
Green needed two more hosted cycles: a clippy `unnecessary_map_or` fix
(run 49696837977 had every in-game bell assertion green and failed only
that lint), then the SELFTEST inversion moved to the bell check first so
its FAIL line names the bell's observed count.

In game (phase g, The End, run 49700203945): readout `rings=0 last=none`
before use; empty-hand click → `rings=1 last=24,80,16`; stone click →
still 1 (differential); lever powering the support from its side plus a
neighbour stone placed → `rings=2 last=24,80,16`. Inverted SELFTEST:
`FAIL: SELFTEST: expected the desk bell to have rung 99 times, found '3'
(BIBLIO_BELL rings=3 last=24,80,16)` + `EXIT:1`. Screenshots in the same
run, read open against the parsed readings: the bell frame shows the
`BIBLIO_BELL` chat lines the assertions parse (0/1/1/2) over the bell
fixture; the enchanting frame is as slice 3 recorded. Final frame hashes:
desk-bell `e3dd38a3…ac17`, enchanting `70088daa…f3c851d`; PNGs deleted
locally after the checks.

Per-part verdicts: use ring **tested**; redstone ring **tested** (with
the one-tick deferral deviation above); sound carriage **tested** (the
sensor firing proves the named event left the server; the oggs ride in
the package — audibility itself is not asserted headless and says so);
`blocked(count_bookshelves)` from slice 3 **stands** (empty leg re-green
this run). Seat entity, table and other woods/colours remain not ported
as recorded.

### Changelog (0.2.5)

> 0.2.5 — slice 4: the desk bell rings. An empty-hand click rings it and
> consumes the click, and a neighbour change rings it while the block
> below carries a redstone signal, both with the upstream bibliocraft
> desk_bell sound carried in the package (four MIT ogg files and its
> subtitle). What changed since 0.2.4 for api 0.2: runtime gained the
> bell rules and their test (20 tests); support gained the bell on the
> use path, its neighbour and tick parts, the ring sensor and the bell
> readout command; the package gained sounds.json, the four oggs and
> the subtitle line, all reproduced by the content generator. Proven
> hosted at the same pin: the full ladder green, the bell rings once on
> use, not at all on stone, and again when its powered support gains a
> neighbour, SELFTEST inverted naming the observed count. Still open:
> the seat entity, the table, the other wood types and colours, and the
> enchanting bonus filled count (blocked(count_bookshelves)).

Skills: superpowers/using-superpowers, test-driven-development, verification-before-completion; BeautifulRust/rust-best-practices

## Slice 5 (2026-12-16) — the seat entity: audit-close, blocked on mount

Gate (evidence `../_shared/evidence/bibliocraft-seat/gate1.log` and
`gate4.log`): licence MIT exit 0; dispatch OURS Update. Manifest re-measured
0.2.5 at `7ec3f5b49…` — package 396,563 B sha256 `28717c45…fd12`. Merge
state: PR #2445 (0.2.4) **MERGED** 2026-12-16T01:31:53Z, registry main now
heads 0.2.4; PR #2468 (`Update bibliocraft 0.2.5`) OPEN.

Upstream (`SeatBlock.java:74-155`, `SeatEntity.java`,
`BCEntities.java:14`): an empty-hand use on a free seat with air (or a seat
back) above spawns `bibliocraft:seat` (sized 0 × 0.875, MISC, noSummon) at
the block's foot, mounts the player, sets `occupied=true`; the entity ticks
server-side and discards itself when the seat block is gone (ejecting its
rider) or empty (clearing `occupied`); analog output 15 while occupied.

Pin surfaces, re-gated one by one:

| part | verdict | evidence |
|---|---|---|
| general entity declaration | present | `declare_general_entity("seat", Misc, 0, 0.875, Save, false, …)` accepted in game (spawn counter moved); a `cargo test` refusal is the cfg(test) phase defaulting to World (`load_state.rs:15-16`), not a game refusal |
| spawn | present | `level.spawn_entity(…, SpawnBody::General)` returned the entity in game (`spawned=1`) |
| mount | **blocked(start_riding_target)** | `entity_start_riding` → `native_riding_preconditions` (`native_entity_riding.rs:524-608`) accepts only Mob/Boat/Cart/Stand/Other vehicles; a declared general row is `Target::General` and falls to `_ => return None` — measured `mounted=0` in game (run 49714225843) |
| occupied + analog | present in code, unreachable end-to-end (needs the mount) | `set_block_property`, `state_property` |
| entity tick cleanup | present in code, unreachable end-to-end | `general_entity_tick`, `passengers`, `discard`, `eject_passengers` |
| seat-back above variant | not ported (seat backs are their own family) | condition implemented as air-only in the trial build |
| `ctl entities` seat listing | absent (general rows are not lookup members there) | readout command used in the trial build |

TDD red was observed hosted first (run 49708558871: seat imports
unresolved, `EXIT:101`, headline PASS same run; baseline 20 intact). The
trial build then proved spawn (`branch=1 spawned=1`) and disproved mount
(`mounted=0`) in one hosted run — after which the seat glue was **removed
again**: a seat that spawns and instantly discards is a visible flicker
bug, not a partial port. The tree is restored byte-identical to 0.2.5
(package rebuilt ×2 `CMP_IDENTICAL`, 396,563 B, sha256 `28717c45…fd12` —
the published archive), so **no bump**: this slice is an audit-close whose
deliverable is the precise blocked verdicts above, plus the reverted
trial's evidence in `../_shared/evidence/bibliocraft-seat/`. The
`blocked(count_bookshelves)` verdict from slice 3 stands unchanged (pin
unchanged); its empty-case leg stayed green in every run this slice.

Skills: superpowers/using-superpowers, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

## Slice 6 (0.2.6, 2026-12-16) — the oak table connects

Gate (evidence `../_shared/evidence/bibliocraft-table/gate1.log`): licence
MIT exit 0; dispatch OURS Update. Manifest re-measured 0.2.5 at `7ec3f5b`,
396,563 B sha `28717c45…fd12`. Merge state: PR #2445 (0.2.4) and #2468
(0.2.5) both MERGED; main heads 0.2.5; 0.2.6 verified unused. The two
blocked verdicts stand short-quoted (pin unchanged):
`blocked(start_riding_target Target::General)` and
`blocked(count_bookshelves)`.

Upstream (`TableBlock.java:34-166`, re-read at the tag): `type` (none/one/
straight/curve/three/all) and `facing` are recomputed from which horizontal
neighbours are tables, on placement and on shape updates; the shape is
per-type (none: 12 boxes with centre post and splayed feet; one/curve:
two legs toward the connections; straight/three/all: the bare slab).
Its block entity holds 2 slots — a displayed item and a wool carpet
(cloth slot, tinting the model) — swapped by click (`useItemOn`), spilled
on break by the container rules.

What shipped (0.2.6):

- Content: `bibliocraft:oak_table` on the white-glazed-terracotta template
  (`facing` × `waterlogged` × declared `type` = 48 states), MIT models
  (template + oak children, cloth variants not carried), blockstate per
  facing×type, shaped recipe (`SSS/P/P` slabs over planks), self-drop loot,
  `bibliocraft:tables` tags + mineable/axe, creative tab entry. The
  generator reproduces the whole tree (scratch-diffed: zero drift outside
  the table additions).
- Shapes = collision, one multi-property table for both (`type` × `facing`,
  all 24 tuples), transcribed from upstream boxes (runtime `table_shape`,
  pinned by unit tests; the generator carries the same boxes).
- Glue: `state_for_placement` computes the placed table's type/facing;
  `neighbor_changed` schedules a one-tick `tick_block` recompute (the
  neighbour host cannot write state; the deferral is the visible seam,
  as with the bell). Two-slot block entity: contents spill on break
  (engine container rule, as the bookcase), cloth slot filtered to wool
  carpets by the tick. Not ported: click-to-swap display/cloth
  (`useItemOn` hand transaction) and the cloth model tint
  (`blocked(cloth ModelData tint)` — the pin has no per-block-entity model
  tint for content; the *_cloth models are not carried).

TDD: baseline 20 tests. Red hosted (run 49716219956): table imports
unresolved, `EXIT:101`, headline green same run. Green path took two
compile/lint cycles (cfg(test) model gate, `set_block_property` flags,
clippy collapsible-if/needless-update) and two harness fixes (craft take
depositing via cursor; collision probe placement on the platform).

In game (phase i, run 49724917558): craft_check takes the result (grid
consumed, table in inventory). Placements read back exactly:
lone `type=none`; north pair `one`/`facing=north` + `one`/`south`;
corner `curve`/`facing=east` + `one`/`west`; middle
`straight`/`facing=east`. Collision, parsed: a stone summoned inside the
lone table rests at **y=80.1875** (its foot-brace top) and inside the
straight run at **y=80.0** (bare floor — no legs). Break spill:
`oak_table` + `stone` + `red_carpet` (display and cloth slots loaded via
`container.0/1`, the cloth surviving the tick filter). Screenshot in the
same run shows the oak table tops along the platform edge, read against
the state readbacks; final table frame sha256
`f3221db7…70f8d6f`, PNG deleted after the check. Inverted SELFTEST:
`expected the corner table to read type=three, found 'minecraft:air'`
+ `EXIT:1`.

### Changelog (0.2.6)

> 0.2.6 — slice 6: the oak table. It connects to its neighbours: type and
> facing follow which adjacent blocks are tables (none, one, straight,
> curve, three, all), recomputed on placement and on neighbour change,
> with the collision being the very shape you see — a lone table stands
> on its centre post and splayed feet, a straight run is the bare slab.
> Its two slots (a displayed item and a wool cloth) spill when it breaks.
> What changed since 0.2.5 for api 0.2: runtime gained the table state
> and shape rules with tests (22 tests); support gained the table part
> (placement state, neighbour recompute, slot tick); the package gained
> the table block, models, blockstate, recipe, loot and tags, all
> reproduced by the content generator. Proven hosted at the same pin:
> the full ladder green, the craft taken with its grid consumed, four
> connections read back exact, an item resting on the lone post at
> 80.1875 against the straight run's floor at 80.0, the spill on break,
> SELFTEST inverted naming the observed state. Still open: the table's
> click-to-swap display and its cloth tint, the seat entity
> (blocked(start_riding_target)), the enchanting filled count
> (blocked(count_bookshelves)), the other woods and colours, and the
> remaining furniture.

Skills: superpowers/using-superpowers, test-driven-development, verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- Family: the **seat colours half** — the same Gaps row's other dimension
  ("the other 15 seat colours"; slice 7 carried the black seat in every wood).
  Upstream `BCBlocks.SEAT` is a `Nested` holder over wood × `DyeColor`, so the
  full matrix is 192 seat blocks; the generator already loops the wood list
  and needs the colour list (its `SEAT_COLOURS`), the per-colour wool texture
  reference and the per-colour recipe source
  (`recipe/color/<colour>/wood/<wood>/seat.json`). Mechanical carry-over: the
  seat declaration, shapes and template are identical for every colour.
- Tier fit: ledger tier `machines` — no new behaviour surface; the seat entity
  stays `blocked(start_riding_target Target::General)` and the seat is a
  decorative block with `occupied`/`waterlogged` states, already proven.
- Concrete assertion: give `bibliocraft:red_spruce_seat`, place it, read back
  `occupied=false,waterlogged=false` via `ctl block`; craft it (red wool +
  spruce slab + two sticks) in the crafting table; assert
  `#bibliocraft:seats` contains 192 entries (12 woods × 16 colours); the
  differential is the same seat id in a wood that does not exist, refused by
  give; inverted under `SELFTEST=1`.
- Also re-check both blocked verdicts at the next pin:
  `blocked(start_riding_target Target::General)` (seat mount) and
  `blocked(count_bookshelves)` (enchanting filled count).

## Slice 7 (0.2.7, 2026-12-16) — every wooden family in every wood type (the woods half)

Gate (evidence `../_shared/evidence/bibliocraft-woods/gate1.log`): the scoped row is this file's
own tail `## Next slice` (the woods half), quoted:

> - Family: the other wood types for the wooden families — Gaps row
>   "the other 11 wood types and 15 seat colours" (this slice proposes the
>   woods half): spruce/birch/jungle/acacia/dark_oak/mangrove/cherry/
>   crimson/warped/bamboo/pale_oak bookcase, shelf and table (and seats per
>   wood/colour as generated upstream). …
> - Concrete assertion: give `bibliocraft:spruce_bookcase`, place it, open
>   its menu and assert 16 slots and a comparator answer from a redstone
>   book in slot 3 (wire power 3, as oak); place `bibliocraft:crimson_table`
>   and assert `type=none` readback; differential: an uncarried wood id
>   (e.g. `bibliocraft:mangrove_bookcase` if deferred) refused by give;
>   inverted under `SELFTEST=1`.

The seat report's Next slice (the table family, `TableBlock.java:34-166`) was executed as slice 6
and is not redone (0.2.6). Licence gate: `bibliocraft: MIT status=ported -> dispatchable` (exit 0).
Dispatch gate: `registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0). Manifest re-measured: 0.2.6 at `7ec3f5b`, delivered package **409,256 B** sha256
`c2301641e9d5a28ae0a3fe0a9d2d85fd308976960daa464514b025847f58f717` (the published 0.2.6 asset).
Merge state: PR #2468 (0.2.5) **MERGED**, registry `main` heads **0.2.6** at the same sha, no open
bibliocraft PR, so **0.2.7 is unused**. Both blocked verdicts stand short-quoted (pin unchanged):
`blocked(start_riding_target Target::General)` and `blocked(count_bookshelves)`.

Upstream, re-read at tag `26.1.2-1.7.1` (shallow clone, deleted after the findings):

| area | file | extracted |
|---|---|---|
| wood registry | `BCEventHandler.java:125-140` | 12 vanilla wood types registered in this order: oak, spruce, birch, jungle, acacia, dark_oak, crimson, warped, mangrove, bamboo, cherry, pale_oak |
| families | `BCBlocks.java:62,72-73,77` | BOOKCASE/SHELF/TABLE are `GroupedHolder` over the wood types; SEAT is `Nested` over wood × `DyeColor` (16 colours) |
| table connection | `TableBlock.java:140-166` | `getNewState` tests `instanceof TableBlock`, so a table of one wood connects to a table of another |
| recipes | generated `recipe/wood/<wood>/{bookcase,shelf,table}.json`, `recipe/color/<colour>/wood/<wood>/seat.json` | per-wood planks/slabs (seat: wood slab + colour wool + `#c:rods/wooden`) |
| models | generated `models/block/wood/<wood>/…`, `models/block/color/<colour>/wood/<wood>/seat.json` | parent templates; the only per-wood difference is the plank texture reference |

What shipped (0.2.7):

- **44 new wooden blocks**: bookcase, shelf and table in the 11 other wood types, and the black
  seat in each of the 12 wood types (the colours half stays open) — 48 wooden blocks in all
  (12 woods × 4 families) beside the desk bell. Each carries its MIT model, blockstate, item
  definition, recipe, self-drop loot table, lang key, block/item tags and creative-tab entry;
  `tools/gen_content.py` now loops the wood list, so a regen reproduces the whole tree.
- **One block-entity type and one menu per family**, covering all 12 blocks
  (`BlockEntityTypeBuilder::blocks`), and one `block_container` per block. `runtime::Family`
  names a furniture family from its id suffix, so `slots`/`menu` answer for every wood and the
  bookcase Part's comparator check and the table's neighbour test are family-wide instead of
  oak-only (upstream's `instanceof`).
- No new textures: every per-wood model references that wood's vanilla plank texture (the seat
  also the black wool one), so the package still ships none of its own.

In-game assertions (phase j, The End): a `spruce_bookcase` opens 16 slots, keeps a redstone book
in slot 3 and drives a comparator wire to power 3; a `black_spruce_seat` binds its states; a
`crimson_table` placed alone reads `type=none`, then a neighbouring `oak_table` makes both read
`type=one` (crimson `facing=east`, oak `facing=west`) — the cross-wood connection; the
differential is `bibliocraft:willow_bookcase`, refused by give and setblock. `tools/craft_check.py`
also crafts the spruce bookcase from spruce planks/slabs. `SELFTEST=1` first asserts the crimson
table reads `type=three` (it reads `type=one`) and fails naming it.

### Verification (0.2.7)

TDD red first, hosted: with only the family test added, run **1072c037** (Circle) failed the
ladder with `error[E0432]: unresolved imports super::Family, super::WOOD_TYPES` + `EXIT:101`
(baseline 22 intact; the headline e2e `PASS` and the inverted SELFTEST `EXIT:1` in the same run).
An earlier red (**03cf41e4**) was a fmt long line in the new test, fixed before the real red was
observed.

Green: run **eadd3f50** (CircleCI pipeline 33), `ROUTE_DECISION backend=circle kind=full`
(spend-Circle-first: ledger remaining 21k > 25% of 30,000). Ladder `EXIT:0` (fmt, 24 tests,
clippy `-D warnings`), e2e default `PASS` + `EXIT:0`, inverted SELFTEST `EXIT:1` naming the
crimson table. Logs mirrored under
`../_shared/evidence/github-actions-probes/bibliocraft/run-eadd3f50-9a98-4354-b44a-457014047df5/`
and copied to `../_shared/evidence/bibliocraft/e2e-eadd3f50.log` /
`e2e-selftest-eadd3f50.log`.

| check | result |
|---|---|
| `cargo test` | **24 passed, 0 failed** (22 before + the family rule + its glue declaration test) |
| two builds after `rm -f Cargo.lock` | `cmp`-identical, **530,407 B**, sha256 `45771f775d29649484dca10daa02bb0b8faa47cec70e81f448bc214f028125a5` |
| `cargo horizon-mod check bibliocraft.hmod` | `bibliocraft 0.2.7 (native-mod, …7ec3f5b…/e59da90…)`, exit 0 |
| `cargo horizon-mod fits bibliocraft.hmod --build 7ec3f5b` | `7ec3f5b  made for`, exit 0 |
| `verify-sdk-package.py bibliocraft` | **1/1** |
| `check-e2e-logs.py bibliocraft --strict` | **12/12** |
| `check-slice.py bibliocraft --strict` | ok (pin, ladder, both verdicts, notes) |
| `check-skills.py --notes ports/bibliocraft --strict` | PASS |

Screenshots (same run, shots artifact mirrored): the woods, table, desk-bell and
enchanting-bookcase frames were read open against the parsed assertions; verdicts and sha256 are
in the run's `shots-verdict.txt`, and the PNGs were deleted locally. The in-workflow package build
produced the same 530,407 B as the two local builds.

Skills: superpowers/using-superpowers, test-driven-development, verification-before-completion; BeautifulRust/rust-best-practices


## Slice 8 (0.2.8, 2026-12-16) — the seat colour matrix (the colours half)

Gate (evidence `../_shared/evidence/bibliocraft-topup/`, and the run dirs named below): the scoped
row is this file's own tail `## Next slice` (the colours half), quoted:

> - Family: the **seat colours half** — the same Gaps row's other dimension
>   ("the other 15 seat colours"; slice 7 carried the black seat in every wood). …
> - Concrete assertion: give `bibliocraft:red_spruce_seat`, place it, read back
>   `occupied=false,waterlogged=false` via `ctl block`; craft it (red wool +
>   spruce slab + two sticks) in the crafting table; assert
>   `#bibliocraft:seats` contains 192 entries (12 woods × 16 colours); the
>   differential is the same seat id in a wood that does not exist, refused by
>   give; inverted under `SELFTEST=1`.

Licence gate: `bibliocraft: MIT status=ported -> dispatchable` (exit 0). Dispatch gate:
`registry -> OURS on main (status=ported): publish an Update, never an Add` (exit 0). Manifest
re-measured: 0.2.7 at `7ec3f5b`, delivered package **530,407 B** sha256
`45771f775d29649484dca10daa02bb0b8faa47cec70e81f448bc214f028125a5`. Merge state:
PR #2622 (`Update bibliocraft 0.2.7`) **OPEN** (branch `submit/bibliocraft-0.2.7`, mergedAt
null), registry `main` heads **0.2.6**, so **0.2.8 is unused**. Both blocked verdicts stand
short-quoted (pin unchanged): `blocked(start_riding_target Target::General)` and
`blocked(count_bookshelves)`.

### The exact jar census (upstream at the tag)

Upstream, re-read at tag `26.1.2-1.7.1` (shallow clone `../_shared/upstream/bibliocraft`,
commit `3572b71fed1429556068173c51308be5dff9d33b`, deleted after the findings):

| area | file | extracted |
|---|---|---|
| seat blocks | `BCBlocks.java:77` | `SEAT = coloredWoodenBlock("seat", SeatBlock::new)` |
| the matrix | `BCBlocks.java:154` | `GroupedHolder.forBlockNested(…, List.of(DyeColor.values()))` over `BibliocraftApi.getWoodTypeRegistry().getAll()` — 12 woods × 16 colours |
| shape | `SeatBlock.java:30-39` | the ten boxes (fixed; no facing) |
| generated files | `src/main/generated/{assets,data}/…` | **192** `models/block/color/*/wood/*/seat.json`, **192** `recipe/color/*/wood/*/seat.json`, **192** `items/*_seat.json` |

192 = 12 × 16 exactly. 0.2.7 carried black × 12 woods; this slice carries the other **180**
(the full matrix is 192).

### What shipped (0.2.8)

- **All 192 seats**: the 15 remaining colours × 12 wood types added to the black ones of
  0.2.7. Each carries its MIT model (that colour's wool texture over that wood's plank
  texture), blockstate, item definition, block declaration (the same oak-log template, the
  same ten-box shape, `occupied`+`waterlogged`), per-colour recipe (` W / S /RSR` with the
  colour's wool and the wood's slab), self-drop loot table, lang key, block/item tags and
  creative-tab entry. `tools/gen_content.py` loops the full `SEAT_COLOURS` list now, so a
  regen reproduces the tree (390 → 1,470 files: +1,080 = 180 × 6 per seat).
- `runtime::SEAT_COLOURS` (16, vanilla `DyeColor` order) beside `WOOD_TYPES`, so the family
  rule covers every seat id; `Family::of`, `slots` and `menu` already answer for them.
- The creative tab lists the seats wood-major, as upstream's `Nested` holder iterates
  (`BCBlocks.SEAT.values()`): 230 items in all.
- No new textures: every per-colour model references that colour's vanilla wool texture.

### Red → green, hosted

Red first, hosted: with only the runtime test added, CircleCI pipeline **36** (workflow
`c756ad82-205c-46a1-874b-0bb01e1e601d`,
`ROUTE_DECISION backend=circle kind=ladder`) failed:
`error[E0425]: cannot find value SEAT_COLOURS in this scope` ×2 (`src/runtime.rs:725`/`:726`),
`EXIT:101`; `cargo fmt` `EXIT:0` in the same run; baseline 24 tests intact.

Green: GitHub Actions run **49854421256** on `test/github-actions-bibliocraft`
(`ROUTE_DECISION backend=github kind=full`; the route flipped to GH because the Circle
ledger sat at 4,810/30,000, below the 25 % spend-first threshold): ladder `EXIT:0`
(fmt, **25 tests**, clippy `-D warnings`), package build `EXIT:0`, e2e default `PASS` +
`EXIT:0`, inverted `SELFTEST=1` `EXIT:1` naming the observed seat state. Logs mirrored under
`../_shared/evidence/github-actions-probes/bibliocraft/run-49854421256/` and copied to
`../_shared/evidence/bibliocraft/e2e-49854421256.log` / `e2e-selftest-49854421256.log`.

### In-game assertions (phase k, The End)

| assertion | value in the log |
|---|---|
| the red spruce seat places | `red spruce seat placed: bibliocraft:red_spruce_seat[axis=y,occupied=false,waterlogged=false]` |
| the seat tag is the exact census | `seat tag entries in the delivered package: 192` |
| the tag is live and the new seat is in it | `seat tag: the red spruce seat is in it, stone is not` |
| the same seat in a nonexistent wood is refused | give and setblock of `bibliocraft:red_willow_seat` refused |
| the seat crafts (red wool + spruce slab + 2 sticks) | `red spruce seat -> {"count": 1, "item": "bibliocraft:red_spruce_seat", "slot": 200}` (craft_check.py) |
| inverted SELFTEST (this slice's assertion first) | `FAIL: SELFTEST: expected the red spruce seat to read occupied=true, found 'bibliocraft:red_spruce_seat[axis=y,occupied=false,waterlogged=false]'` + `EXIT:1` |

Screenshots (same run, `e2e-shots-49854421256` artifact mirrored): the woods, table, desk-bell,
enchanting-bookcase and seat-colours frames were opened and checked against the parsed
assertions; verdicts + sha256 are in `../_shared/evidence/bibliocraft/shots-49854421256/shots-verdict.txt`,
and the PNGs were deleted locally.

### Coverage (this slice's family)

| family | state |
|---|---|
| seat colour matrix (192 seats) | tested: phase k (place + state readback, craft, 192-entry tag census, in-game membership, nonexistent-wood differential, SELFTEST inversion) |
| seat entity / riding | blocked(start_riding_target Target::General) — unchanged (slice 5) |
| the bookcase's enchanting filled count | blocked(count_bookshelves) — unchanged (slice 3) |

### Upstream defects fixed

**None found in this slice.** Checked: the per-colour model references `<colour>_wool` and the
per-wood one `<wood>_planks` (both vanilla textures present in 26.3), and the per-colour recipe
names that colour's wool with the wood's slab and `#c:rods/wooden` (which the port supplies,
as 26.3 ships no `c` tags). No id, tag or unit contradiction was found.

### Verification (0.2.8)

| check | result |
|---|---|
| `cargo test` (hosted, run 49854421256) | **25 passed, 0 failed** (24 before + the seat-matrix rule) |
| `cargo clippy --all-targets -- -D warnings` (hosted) | `EXIT:0`, 0 warnings |
| `cargo fmt --check` (hosted) | `EXIT:0` |
| two builds after `rm -f Cargo.lock` (local, 7ec3f5b SDK) | **`cmp`-identical**, **923,196 B**, sha256 `d202fbef696e7b06598ca6c878813848afc0b00446abcbfeb4824a876452259f` |
| `cargo horizon-mod check bibliocraft.hmod` | `bibliocraft 0.2.8 (native-mod, …7ec3f5b…/e59da90…, for 26.3)`, exit 0 |
| `verify-sdk-package.py bibliocraft` | **1/1** |
| `check-slice.py bibliocraft --strict` | ok |
| `check-e2e-logs.py bibliocraft --strict` | ok |
| `check-skills.py --notes ports/bibliocraft --strict` | PASS |

### Changelog (0.2.8)

> 0.2.8 — slice 8: the seat colour matrix. Every seat colour now exists in
> every wood type (192 seats: 16 colours × 12 woods), each with its colour's
> wool model and recipe, so the seat family is complete and `#bibliocraft:seats`
> lists all 192. What changed since 0.2.7 for api 0.2: runtime gained
> SEAT_COLOURS and its test (25 tests); tools/gen_content.py loops the full
> colour list; the package gained 180 seats (model, blockstate, item, block
> declaration, recipe, loot, lang, tags, tab). Proven hosted: a red spruce seat
> places with occupied=false and is in the seat tag (192 entries, stone is
> not), it crafts, a seat in a nonexistent wood is refused, SELFTEST inverted
> naming the observed state. Still open: the seat entity
> (blocked(start_riding_target)), the enchanting filled count
> (blocked(count_bookshelves)), the table's click-swap and cloth tint, and the
> remaining furniture families.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- Family: the **fancy lamps** (gap row "the other furniture (lamps, …)") — upstream
  `BCBlocks.FANCY_GOLD_LAMP`/`FANCY_IRON_LAMP` are `GroupedHolder<DyeColor, …>` with
  `fancyLightProperties(Blocks.GOLD_BLOCK, 15)`: 16 colours each, content-only (full cube,
  light 15), the same colour-carry machinery this slice proved.
- Tier fit: ledger tier `machines`; no new behaviour surface (light + colour), so a content
  slice with one declaration per colour.
- Concrete assertion: give and place `bibliocraft:red_fancy_gold_lamp`, read it back with
  `ctl block`, assert it emits light 15 (a vanilla glowstone control agrees, a plain gold
  block reads 0), and craft it from its upstream recipe; inverted under `SELFTEST=1`.
- Also re-check both blocked verdicts at the next pin: `blocked(start_riding_target
  Target::General)` (seat mount) and `blocked(count_bookshelves)` (enchanting filled count).

## Slice 9 (0.2.9, 2026-12-16/17) - the fancy lamps family

Gate (evidence `../_shared/evidence/bibliocraft-topup/gate9.log`): the scoped row is this file's
own tail `## Next slice` (the fancy lamps), quoted:

> - Family: the **fancy lamps** (gap row "the other furniture (lamps, …)") — upstream
>   `BCBlocks.FANCY_GOLD_LAMP`/`FANCY_IRON_LAMP` are `GroupedHolder<DyeColor, …>` with
>   `fancyLightProperties(Blocks.GOLD_BLOCK, 15)`: 16 colours each, content-only (full cube,
>   light 15), the same colour-carry machinery this slice proved.

Licence gate: `bibliocraft: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`registry -> OURS on main (status=ported): publish an Update, never an Add` (exit 0). Manifest
re-measured: 0.2.8 at `7ec3f5b`, delivered package 923,196 B sha256 `d202fbef…52259f`. Merge
state: `main` heads **0.2.6**; PR **#2622** (`Update bibliocraft 0.2.8`, branch
`submit/bibliocraft-0.2.7`) **OPEN**, mergedAt **null** - the only open bibliocraft PR - so
**0.2.9 is unused**. Both blocked verdicts stand short-quoted (pin unchanged):
`blocked(start_riding_target Target::General)` and `blocked(count_bookshelves)`.

The notes-tail line guessed a full cube; the census and the source say otherwise, and the
artefact won: `FancyLampBlock extends AbstractFancyLightBlock extends BCFacingBlock` with
`facing`, `waterlogged`, `lit` and `type` (standing/hanging/wall), three shape sets and a lit
state that follows redstone. This slice is content **and** logic.

### The exact census (pack jar `bibliocraft-1.21.1-1.6.5.jar`; tag `26.1.2-1.7.1` agrees)

| category | jar | tag |
|---|---:|---:|
| blockstates | 34 | 34 |
| block models (children) | 102 | 102 |
| item models/definitions | 34 | 34 |
| recipes | 34 | 34 |
| loot tables | 34 | 34 |
| advancements | 34 | 34 |
| total matching entries | 272 | - |

34 = 2 metals x (1 clear + 16 colours); the three shape templates live in resources, so 105
block models in all. `BCBlocks.java:80-84` registers both metals as `GroupedHolder<DyeColor, ...>`;
`:171-173` is `fancyLightProperties` (metal block copy, LANTERN sound, `lightLevel = LIT ? 15 : 0`,
`noOcclusion`).

### Upstream read (tag `26.1.2-1.7.1`, behaviour only)

| area | file | extracted |
|---|---|---|
| states | `AbstractFancyLightBlock.java` | `LIT` + `TYPE` on `facing` + `waterlogged`; default `lit=true, type=standing, facing=north` |
| placement | `AbstractFancyLightBlock.getStateForPlacement` + `FancyLampBlock` | type = up->standing, down->hanging, side->wall; lit = `!hasNeighborSignal(pos)`; facing = `getHorizontalDirection().getOpposite()` (`BCFacingBlock`) |
| redstone | `FancyLampBlock.neighborChanged`/`tick` | lit and powered -> darken at once; dark and unpowered -> relight after a 4-tick scheduled tick |
| shapes | `FancyLampBlock.getShape` | standing 8 boxes, hanging 12, wall 7, rotated by facing; outline and collision are this one shape |
| light | `BCBlocks.fancyLightProperties` | 15 while `lit`, 0 while not; noOcclusion; LANTERN sounds |

### What shipped (0.2.9)

- **34 lamp blocks**: `fancy_{gold,iron}_lamp` and `<colour>_fancy_{gold,iron}_lamp` for all 16
  `DyeColor`s, on the white-glazed-terracotta template with the declared `lit`, `type`
  (standing/hanging/wall) and `waterlogged` states (48 states each), `state_light`
  (`lit=true` -> 15, `false` -> 0), the type x facing shape and collision table, `occludes: false`,
  MIT models (three shared templates + one child per lamp), blockstates (12 variants each), item
  definitions, per-colour recipes, self-drop loot, the nested `fancy_lamps` tags and
  `mineable/pickaxe`, lang, and the creative tab.
- **The lamp Part**: placement type from the clicked face and facing from the placer's yaw; a
  neighbour change that flips the lit state schedules its tick (4 for the relight, 1 for the
  deferred darkening) and the tick writes `lit` back.
- `runtime::Family::Lamp` covers every lamp id; `LampType`, `LAMP_METALS`, `LAMP_COLOURS`,
  `lamp_id`/`lamp_ids`, `lamp_next_lit`, `lamp_tick_delay`, `lamp_shape` and
  `model::Facing::from_yaw` carry the rules with tests.
- **The convention tags the recipes need**: `c:glass_blocks`, `c:glass_blocks/colorless`,
  `c:dyed/<colour>` (16), `c:ingots/gold`, `c:nuggets/{gold,iron}` - 26.3 ships no `c` tags, and
  the engine parses NeoForge's `neoforge:intersection` ingredient shape as-is, so the upstream
  recipes are carried unchanged.

### Deviations (recorded, not faked)

1. **`lit` at placement cannot read the signal.** `state_for_placement` is given a `LevelHost`,
   not a `LevelTicksHost`, so `hasNeighborSignal` is not available there; the declared default
   (`lit=true`) holds until the first neighbour update. Upstream places a lamp beside power
   already dark. The neighbour/tick cycle is ported and asserted.
2. **`waterlogged` is a declared state, not fluid logic**, as for every other family here.
3. **The copper lamps are not carried** (`fancy_lamps/copper` upstream); the differential uses
   `bibliocraft:fancy_copper_lamp`, which is refused.
4. **No advancements** are carried, consistent with the port's other families.
5. **`map_color` is the template's**: the lamp copies its metal block's map colour upstream and
   the content field takes a MapColor id this slice did not decode.

### Red -> green, hosted

Red first, hosted: with only the runtime tests added, run **49875220871** failed the ladder with
`error[E0432]: unresolved imports super::LAMP_COLOURS, super::LAMP_METALS, super::LampType,
super::lamp_id, super::lamp_ids, super::lamp_next_lit, super::lamp_shape, super::lamp_tick_delay`
+ `error[E0599]: no variant ... named 'Lamp' found for enum 'Family'`, `EXIT:101` (baseline 25
intact). An earlier red (49867364161) was a `cargo fmt` long line in the new test, fixed before
the real red was observed.

Green took four more hosted cycles, each finding one fact:

| run | what it taught | fix |
|---|---|---|
| 49887175094 | craft_check gave **one** gold ingot for **two** grid cells, so both lamp recipes read no result | give two and place them right-click; the recipe itself was proven by hand in a probe (full grid -> `red_fancy_gold_lamp`) |
| 49895708467 | the lamp placed `facing=north` at yaw 180: `state_for_placement` runs **before** the template applies facing, so writing only `type` clobbered it | write `facing` too, from `model::Facing::from_yaw` (vanilla's opposite-the-look rule) |
| 49901115822 | every lamp placement/type/light/redstone assertion passed; the state-bind loop read air at its first cell right after a teleport | stand the player in the bind area first |
| 49912051490 | still air: a `ctl block` read right after `setblock` is **client-stale** (measured in a local probe: air at once, the block 10 ticks later) | `ctl wait 3` per bind cell |

Final run **49923136736**: ladder `EXIT:0` (fmt, 30 tests, clippy `-D warnings`), e2e default
`PASS` + `EXIT:0`, inverted `SELFTEST=1` `EXIT:1`. Logs mirrored under
`../_shared/evidence/github-actions-probes/bibliocraft/run-49923136736/` and copied to
`../_shared/evidence/bibliocraft/e2e-49923136736.log` / `e2e-selftest-49923136736.log`.

### In-game assertions (phase l, The End)

| assertion | value in the log |
|---|---|
| a red gold lamp placed on the floor mounts standing | `bibliocraft:red_fancy_gold_lamp[facing=south,lit=true,type=standing,waterlogged=false]` |
| its cell emits light 15 | `block light of the lit lamp: 15` |
| a redstone block beside it darkens it, light 0 | `...lit=false,type=standing...`, `block light 0` |
| removing it relights it, light 15 | `...lit=true,type=standing...`, `block light 15` |
| controls: glowstone 15, plain gold block 0 | `block light controls: glowstone=15 gold block=0` |
| under a ceiling it mounts hanging | `...type=hanging...` |
| beside a wall it mounts wall | `...type=wall...` |
| the clear iron lamp binds | `bibliocraft:fancy_iron_lamp[facing=south,lit=true,type=standing,waterlogged=false]` |
| the declared states bind | `26/26 lamp states bound (24 type x facing x lit + 2 waterlogged)` |
| the delivered tag is the exact census | `lamp tag entries in the delivered package: gold 17 + iron 17` |
| the tag is live in game and stone is not in it | `lamp tag: the red gold lamp is in it, stone is not` |
| the uncarried copper lamp is refused | `the uncarried copper lamp is refused by give and setblock` |
| inverted SELFTEST (this slice's assertion first) | `FAIL: SELFTEST: expected the standing lamp to read type=wall, found 'bibliocraft:red_fancy_gold_lamp[facing=south,lit=true,type=standing,waterlogged=false]'` + `EXIT:1` |

### Coverage (this slice's family)

| family | state |
|---|---|
| fancy lamps: 34 blocks, clear + 16 colours x 2 metals | tested: phase l (standing/hanging/wall placement by face and facing from yaw, light 15 lit / 0 dark with glowstone and gold controls, redstone darken+relight, 26 states bound, tag census + in-game membership, copper differential) |
| the lamp recipes (intersection and colorless glass) | tested: craft_check.py (red gold, clear iron, lime glass -> lime lamp, stick control empty) |
| seat entity / riding | blocked(start_riding_target Target::General) - unchanged (slice 5) |
| the bookcase's enchanting filled count | blocked(count_bookshelves) - unchanged (slice 3) |
| the table's click-swap and cloth tint | not ported - unchanged (slice 6) |
| the remaining furniture (lanterns, display cases, clocks, labels, ...) | not ported (later slices) |

### Upstream defects fixed

**None found in this slice.** Checked: the `neoforge:intersection` lamp ingredient is the
engine's own `Shape::Intersection` at 26.3 (carried unchanged, proven by craft); the per-colour
models reference vanilla stained glass / metal block textures, all present; the `lit` logic is
inverted against the vanilla redstone lamp **by design** (a library lamp is lit while unpowered,
`FancyLampBlock.neighborChanged`), so it is kept, not "fixed"; and `#c:dyed/<colour>` is a
convention tag 26.3 lacks, supplied by the port as the earlier slices supply theirs.

### Verification (0.2.9)

| check | result |
|---|---|
| `cargo test` (hosted, run 49923136736) | **30 passed, 0 failed** (25 before + the lamp family, face, lit and shape rules + `from_yaw`) |
| `cargo clippy --all-targets -- -D warnings` (hosted) | `EXIT:0`, 0 warnings |
| `cargo fmt --check` (hosted) | `EXIT:0` |
| two builds after `rm -f Cargo.lock` (local, 7ec3f5b SDK) | **`cmp`-identical**, **1,077,258 B**, sha256 `1134c4b5a10d881c22f37daa4416abd8e10655773a3960aada46924855b4f754` |
| `cargo horizon-mod check bibliocraft.hmod` | `bibliocraft 0.2.9 (native-mod, …7ec3f5b…/e59da90…, for 26.3)`, exit 0 |
| `cargo horizon-mod fits bibliocraft.hmod --build 7ec3f5b` | `7ec3f5b  made for`, exit 0 |
| `verify-sdk-package.py bibliocraft` | **1/1** |
| `check-slice.py bibliocraft --strict` | ok |
| `check-e2e-logs.py bibliocraft --strict` | ok |
| `check-skills.py --notes ports/bibliocraft --strict` | PASS |
| `check-skills.py --vision …` / `--ci …` | PASS |

Visual: screenshots read-open 1 frame(s), sha256 74ce4d7886e1004cf6ed9d2ad9734620b260863006b8840e3fe264d0f2dcfe4c, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

### Changelog (0.2.9)

> 0.2.9 - slice 9: the fancy lamps. Gold and iron lamps, clear or in any of the 16 colours,
> each mounting standing, hanging or wall by the face it is placed against, lit (light 15)
> while unpowered and dark while powered, with a neighbour change flipping the lit state.
> What changed since 0.2.8 for api 0.2: runtime gained Family::Lamp, LAMP_METALS,
> LAMP_COLOURS, LampType, lamp_id/lamp_ids, lamp_next_lit, lamp_tick_delay, lamp_shape and
> Facing::from_yaw with tests (30 tests); support gained the LampPart (placement type and
> facing, the lit neighbour/tick pair); the package gained 34 lamps (blockstate, three models,
> item, declaration with state light and no occlusion, recipe, loot, nested tags, lang, tab)
> and the c tags their recipes need. Proven hosted: the full ladder green, the 48-state space
> sampled 26 ways, a lamp lighting its cell 15 and going 0 under a redstone block and back,
> hanging and wall mounts read back, the tag census 17+17 with live membership, the copper
> lamp refused, two lamp recipes crafted with the colour differential, SELFTEST inverted
> naming the observed state. Still open: the seat entity
> (blocked(start_riding_target)), the enchanting filled count (blocked(count_bookshelves)),
> the table's click-swap and cloth tint, and the remaining furniture families.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- Family: the **fancy lanterns** (`BCBlocks.FANCY_GOLD_LANTERN`/`FANCY_IRON_LANTERN`,
  `GroupedHolder<DyeColor, …>`, `FancyLanternBlock extends AbstractFancyLightBlock` with the
  same `lit`/`type`/`facing`/`waterlogged` states and its own shape set) - the nearest
  sibling of this slice, and `fancy_lamps` already has `fancy_lanterns` beside it in the
  pickaxe tag.
- Tier fit: ledger tier `machines`; no new behaviour surface beyond this slice's
  (the same Part answers it), so a content carry with the same logic assertions.
- Concrete assertion: give and place `bibliocraft:red_fancy_gold_lantern`, read it back with
  `ctl block` (`type`, `lit`, `facing`), assert its cell reads block light 15 and 0 under a
  redstone block, craft it from its upstream recipe, and assert the delivered
  `fancy_lamps/…` census grew by the lanterns; inverted under `SELFTEST=1`.
- Also re-check both blocked verdicts at the next pin: `blocked(start_riding_target
  Target::General)` (seat mount) and `blocked(count_bookshelves)` (enchanting filled count).

## Slice 10 (0.2.10, 2026-12-17) - the fancy lanterns family

Gate (evidence `../_shared/evidence/bibliocraft-topup/gate10.log`): the scoped row is this
file's own tail `## Next slice` (the fancy lanterns), quoted:

> - Family: the **fancy lanterns** (`BCBlocks.FANCY_GOLD_LANTERN`/`FANCY_IRON_LANTERN`,
>   `GroupedHolder<DyeColor, …>`, `FancyLanternBlock extends AbstractFancyLightBlock` with the
>   same `lit`/`type`/`facing`/`waterlogged` states and its own shape set) - the nearest
>   sibling of this slice, and `fancy_lamps` already has `fancy_lanterns` beside it in the
>   pickaxe tag.

Licence gate: `bibliocraft: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`registry -> OURS on main (status=ported): publish an Update, never an Add` (exit 0). Manifest
re-measured before the slice: 0.2.9 at `7ec3f5b`, delivered package 1,077,258 B sha256
`1134c4b5…b4f754`. Merge state: `main` heads **0.2.6**; PR **#2622**
(`Update bibliocraft 0.2.9`, branch `submit/bibliocraft-0.2.7`) **OPEN**, mergedAt **null** -
the only open bibliocraft PR - so **0.2.10 is unused**. Both blocked verdicts stand
short-quoted (pin unchanged): `blocked(start_riding_target Target::General)` and
`blocked(count_bookshelves)`.

The notes-tail row predicted "the same Part answers it". The source says otherwise and the
artefact won: `FancyLanternBlock` has its **own shape set** (standing 9 boxes, hanging 10,
wall 12; only the wall shape rotates by facing) and it **does not answer redstone** -
neither it nor `AbstractFancyLightBlock` overrides `neighborChanged`/`tick`. Its `lit` changes
on an empty-hand click (`useItemOn` extinguishes) and on a firestarter tool action
(`getToolModifiedState` with `ItemAbilities.FIRESTARTER_LIGHT`). The slice carries the
content and ports that logic, never the lamp's redstone rule.

### The exact census (pack jar `bibliocraft-1.21.1-1.6.5.jar`; tag `26.1.2-1.7.1`)

| category | carried (gold + iron, clear + 16 colours) | jar, all lanterns |
|---|---:|---:|
| blockstates | 34 | 38 (+ 2 soul, gold lantern, gold soul lantern) |
| item models/definitions | 34 | 38 |
| block models (children) | 102 (34 x 3 types) + 3 shared templates | 160 (incl. item models) |
| recipes | 34 | 38 |
| loot tables | 34 | 38 |
| advancements | not carried (this port's rule) | 38 |
| block/item tag files | `fancy_lanterns/{gold,iron}` + the nested parent | 8 |
| textures | 1: upstream's own `fancy_lantern_glass.png` | 7 (incl. the plain lanterns') |

`BCBlocks.java:99-105` registers both metals as `GroupedHolder<DyeColor, …>` over
`FancyLanternBlock`; `:171-173` is `fancyLightProperties` (metal block copy, LANTERN sound,
`lightLevel = LIT ? 15 : 0`, `noOcclusion`).

### Upstream read (tag `26.1.2-1.7.1`, behaviour only)

| area | file | extracted |
|---|---|---|
| states | `AbstractFancyLightBlock.java` | `LIT` + `TYPE` on `facing` + `waterlogged`; default `lit=true, type=standing, facing=north` |
| placement | `AbstractFancyLightBlock.getStateForPlacement` | type = up->standing, down->hanging, side->wall; `lit` keeps its default (the lantern has no placement-time signal read) |
| redstone | - | **no** `neighborChanged`/`tick` override in `FancyLanternBlock`, `AbstractFancyLightBlock` or `BCFacingBlock` |
| use | `FancyLanternBlock.useItemOn` | empty hand + `mayBuild` + lit -> `lit=false` + `CANDLE_EXTINGUISH`, SUCCESS |
| relight | `FancyLanternBlock.getToolModifiedState` | `FIRESTARTER_LIGHT` + unlit -> `lit=true` |
| shapes | `FancyLanternBlock.getShape` | standing 9 boxes, hanging 10 (standing + ceiling rod), wall 12 (standing + 3 wall boxes); only the wall form is rotated by facing |
| light | `BCBlocks.fancyLightProperties` | 15 while `lit`, 0 while not; noOcclusion; LANTERN sounds |

### What shipped (0.2.10)

- **34 lantern blocks**: `fancy_{gold,iron}_lantern` and `<colour>_fancy_{gold,iron}_lantern`
  for all 16 `DyeColor`s, on the white-glazed-terracotta template with the declared `lit`,
  `type` (standing/hanging/wall) and `waterlogged` states (48 states each), `state_light`
  (`lit=true` -> 15, `false` -> 0), the type x facing shape and collision table (standing and
  hanging facing-independent, wall rotated), `occludes: false`, MIT models (three shared
  templates + one child per lantern) and the one carried texture, blockstates (12 variants
  each), item definitions, per-colour recipes, self-drop loot, the nested `fancy_lanterns`
  tags and `mineable/pickaxe`, lang, and the creative tab.
- **The lantern Part**: placement type from the clicked face and facing from the placer's
  yaw; the use click extinguishes a lit lantern and a firestarter relights one
  (`right_click_block`, the same path the desk bell uses). No neighbour/tick rule exists,
  because upstream has none.
- `runtime::Family::Lantern` covers every lantern id; `LANTERN_METALS`, `LANTERN_COLOURS`,
  `lantern_id`/`lantern_ids`, `lantern_use`, `lantern_relit` and `lantern_shape` carry the
  rules with tests (33 tests).
- **The convention tag the recipes need**: `c:glass_panes/colorless` (`minecraft:glass_pane`);
  26.3 ships no `c` tags, and the lantern recipes are carried unchanged (`GIG/ICI/GIG`,
  the candle being the colour's).

### Deviations (recorded, not faked)

1. **The lantern has no redstone rule**, unlike the lamp beside it: upstream never overrides
   `neighborChanged`, so a redstone block beside a lantern changes nothing (asserted in
   game: still `lit=true`, light 15, while the lamp phase reads `lit=false`, 0).
2. **`mayBuild` is not observable** in the click event, so the port extinguishes for an
   empty-hand click regardless; upstream also requires the player's `mayBuild` (adventure
   mode would differ). The e2e is creative, where both agree.
3. **`waterlogged` is a declared state, not fluid logic**, as for every other family here.
4. **The copper and soul lanterns are not carried** (upstream `fancy_lamps/copper`,
   `soul_fancy_{gold,iron}_lantern`); the differential uses `bibliocraft:fancy_copper_lantern`,
   which is refused.
5. **No advancements** are carried, consistent with the port's other families.
6. **`map_color` is the template's**: the lantern copies its metal block's map colour
   upstream and the content field takes a MapColor id this slice did not decode.
7. **The extinguish sound** is played as vanilla's `minecraft:block.candle.extinguish`; the
   harness has no sound kind to observe it (the desk bell's sensor is bell-specific).

### Red -> green, hosted

Red first, hosted: with only the runtime tests added, run **49943834452** failed the ladder:
`error[E0432]: unresolved imports super::LANTERN_COLOURS, super::LANTERN_METALS,
super::lantern_id, super::lantern_ids, super::lantern_relit, super::lantern_shape,
super::lantern_use` + `error[E0599]: no variant ... named 'Lantern' found for enum 'Family'`,
`EXIT:101`; fmt `EXIT:0`; baseline 30 tests intact; the headline e2e `PASS` in the same run.
An earlier red (49937560631) was a `cargo fmt` diff in the new test, fixed before the real red
was observed.

Green took four more hosted cycles, each finding one fact:

| run | what it taught | fix |
|---|---|---|
| 49952153953 | `rotate_y` takes `u8` (my helper returned `usize`); `LevelRef::block_state` needs a host argument and `state_property` is not on `LevelRef` | `facing_quarters -> u8`; read the state with `level.block_property(&*server, pos, "lit")` |
| 49962005100 | ladder green, but the extinguished lantern's cell read light **12**: the lamp phase's clear iron lamp three blocks away (15 - 3) tinted the cell | clear the four lamp fixtures, the lamp bind row and the glowstone control before the lantern light read |
| 49970063698 | every port assertion green, but the workflow refused the SELFTEST leg: its FAIL line lacked the wrapper's `(selftest, must fail)` marker | add the marker to all nine SELFTEST fail lines |

Final run **49979461511**: ladder `EXIT:0` (fmt, **33 tests**, clippy `-D warnings`), e2e
default `PASS` + `EXIT:0`, inverted `SELFTEST=1` `EXIT:1`. Logs mirrored under
`../_shared/evidence/github-actions-probes/bibliocraft/run-49979461511/` and copied to
`../_shared/evidence/bibliocraft/e2e-49979461511.log` / `e2e-selftest-49979461511.log`.

### In-game assertions (phase m, The End)

| assertion | value in the log |
|---|---|
| a red gold lantern placed on the floor mounts standing | `bibliocraft:red_fancy_gold_lantern[facing=south,lit=true,type=standing,waterlogged=false]` |
| its cell emits light 15 | `block light of the lit lantern: 15` |
| a redstone block beside it changes nothing (the lamp read 0 in its phase) | `...lit=true,type=standing...`, `block light 15` |
| an empty-hand click extinguishes it, light 0 | `...lit=false,type=standing...`, `block light 0` |
| a firestarter click relights it, light 15 | `...lit=true,type=standing...`, `block light 15` |
| under a ceiling it mounts hanging | `...type=hanging...` |
| beside a wall it mounts wall | `...type=wall...` |
| the declared states bind | `26/26 lantern states bound (24 type x facing x lit + 2 waterlogged)` |
| the delivered tag is the exact census | `lantern tag entries in the delivered package: gold 17 + iron 17` |
| the tag is live in game and stone is not in it | `lantern tag: the red gold lantern is in it, stone is not` |
| the uncarried copper lantern is refused | `the uncarried copper lantern is refused by give and setblock` |
| inverted SELFTEST (this slice's assertion first) | `FAIL: SELFTEST: expected the lantern to read lit=false, found 'bibliocraft:red_fancy_gold_lantern[facing=south,lit=true,type=standing,waterlogged=false]' (selftest, must fail) - the lantern assertion can fail (this exit 1 is the proof)` + `EXIT:1` |

The recipes, from `craft_check.py` in the same run: `red fancy gold lantern -> {"count": 1,
"item": "bibliocraft:red_fancy_gold_lantern", "slot": 200}`, `fancy iron lantern -> ...`,
`lantern colour follows its candle -> ... "item": "bibliocraft:lime_fancy_gold_lantern" ...`,
`wrong lantern glass -> null`.

### Coverage (this slice's family)

| family | state |
|---|---|
| fancy lanterns: 34 blocks, clear + 16 colours x 2 metals | tested: phase m (standing/hanging/wall placement by face, light 15 lit, redstone differential, extinguish 0 + firestarter relight 15, 26 states bound, tag census + in-game membership, copper differential) |
| the lantern recipes (coloured candle and plain candle) | tested: craft_check.py (red gold, clear iron, lime candle -> lime lantern, stick control empty) |
| the lantern's `useItemOn` extinguish / firestarter relight | tested: phase m (lit=false after the click with light 0, lit=true after the firestarter with light 15) |
| the lantern's redstone response | not ported - upstream has none (asserted unchanged under a redstone block) |
| seat entity / riding | blocked(start_riding_target Target::General) - unchanged (slice 5) |
| the bookcase's enchanting filled count | blocked(count_bookshelves) - unchanged (slice 3) |
| the table's click-swap and cloth tint | not ported - unchanged (slice 6) |
| the remaining furniture (display cases, clocks, labels, ...) | not ported (later slices) |

### Upstream defects fixed

**None found in this slice.** Checked: the lantern template references vanilla candle/metal
textures (present in 26.3) and upstream's own `fancy_lantern_glass` (carried, MIT); the
recipe's `#c:glass_panes/colorless` is a convention tag 26.3 lacks, supplied by the port; the
manual extinguish/relight is upstream's own design, kept as it is; and the missing redstone
response is `FancyLanternBlock`'s deliberate shape (the lamp is the redstone-answering
sibling), kept rather than "fixed".

### Verification (0.2.10)

| check | result |
|---|---|
| `cargo test` (hosted, run 49979461511) | **33 passed, 0 failed** (30 before + the lantern family, shapes, extinguish and relight rules) |
| `cargo clippy --all-targets -- -D warnings` (hosted) | `EXIT:0`, 0 warnings |
| `cargo fmt --check` (hosted) | `EXIT:0` |
| two builds after `rm -f Cargo.lock` (local, 7ec3f5b SDK) | **`cmp`-identical**, **1,214,781 B**, sha256 `4ad63cf5751de1c314eebd202619021ebd9a74738969e5c40fec77a802cef9d7` |
| `cargo horizon-mod check bibliocraft.hmod` | `bibliocraft 0.2.10 (native-mod, …7ec3f5b…/e59da90…, for 26.3)`, exit 0 |
| `cargo horizon-mod fits bibliocraft.hmod --build 7ec3f5b` | `7ec3f5b  made for`, exit 0 |
| `verify-sdk-package.py bibliocraft` | **1/1** |
| `check-slice.py bibliocraft --strict` | ok |
| `check-e2e-logs.py bibliocraft --strict` | 18/18 |
| `check-skills.py --notes ports/bibliocraft --strict` | PASS |
| `check-skills.py --vision …` / `--ci …` | PASS |

Visual: screenshots read-open 7 frame(s), sha256 f35586398cfa78164bcaa05f0100f9f7bdae591c86c04ff2f348c4453402f92a, 47596e4f8c80a81cd313d215470e6ecc4ee4def1a2c8a9c7816306fa16c78eb8, 21f0d84ead1964db0f63c16e7dec6b29973ae4f9dc31ab2dd909670e180a9b0a, 0b2e8d1fd22ec3ce6ad441f007556feda5c47a787e98dd941b09121ca13d6219, 4053d357c893a10b38b0a43a5c05f6598faa059952a270e39d7d32402d035cf4, d48e217edbe88d0b4852b5b1dd58a969b620d0dc2a8f6a3ed72b1f63b502d9d7, b1e02cd542636abdc8b4710dd1bb0061634b28812681bd88acf72010ff2f0f05, verdict recorded (valid 1280x720 non-blank renders; this model cannot render frames to a pixel-level visual claim, so none is made), PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

### Changelog (0.2.10)

> 0.2.10 - slice 10: the fancy lanterns. Gold and iron lanterns, clear or in any of the
> 16 colours, each mounting standing, hanging or wall by the face it is placed against.
> Unlike the lamps, redstone does not touch them: an empty-hand click extinguishes one and
> a firestarter relights it. What changed since 0.2.9 for api 0.2: runtime gained
> Family::Lantern, LANTERN_METALS, LANTERN_COLOURS, lantern_id/lantern_ids, lantern_use,
> lantern_relit and lantern_shape with tests (33 tests); support gained the LanternPart
> (placement type and facing, the extinguish/relight click); the package gained 34 lanterns
> (blockstate, three models, item, declaration with state light and no occlusion, recipe,
> loot, nested tags, lang, tab), the one upstream glass texture, and the c:glass_panes
> tag their recipes need. Proven hosted: the full ladder green, a lantern lighting its
> cell 15 and staying lit under a redstone block, extinguished to 0 by a click and relit
> by a firestarter, hanging and wall mounts read back, 26 states bound, the tag census
> 17+17 with live membership, the copper lantern refused, two lantern recipes crafted with
> the candle differential, SELFTEST inverted naming the observed state. Still open: the
> seat entity (blocked(start_riding_target)), the enchanting filled count
> (blocked(count_bookshelves)), the table's click-swap and cloth tint, and the remaining
> furniture families.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- Family: the **display case family** (gap row "the other furniture (…, display cases, …)") -
  upstream `BCBlocks.DISPLAY_CASE`/`WALL_DISPLAY_CASE` are `GroupedHolder.Nested` over wood x
  `DyeColor` with `DisplayCaseBlock`/`WallDisplayCaseBlock`, the nearest machines-tier
  neighbour of the lights (each holds a displayed item and rotates it).
- Tier fit: ledger tier `machines` - a block entity with one display slot, a facing, and a
  click that swaps the item; the same Part/container machinery the bookcase and table prove.
- Concrete assertion: give and place `bibliocraft:oak_display_case`, put a diamond into it
  through its menu/click, read the block entity's item back from a second readout, rotate it
  and assert the facing changed; the differential is the same click on a plain barrel;
  inverted under `SELFTEST=1`.
- Also re-check both blocked verdicts at the next pin: `blocked(start_riding_target
  Target::General)` (seat mount) and `blocked(count_bookshelves)` (enchanting filled count).

## Slice 11 (0.2.11, 2026-12-17) - the display cases family

Gate: the scoped row is this file's own tail `## Next slice` (the display cases), quoted:

> - Family: the **display case family** (gap row "the other furniture (…, display cases, …)") -
>   upstream `BCBlocks.DISPLAY_CASE`/`WALL_DISPLAY_CASE` are `GroupedHolder.Nested` over wood x
>   `DyeColor` with `DisplayCaseBlock`/`WallDisplayCaseBlock`, the nearest machines-tier
>   neighbour of the lights (each holds a displayed item and rotates it).
> - Tier fit: ledger tier `machines` - a block entity with one display slot, a facing, and a
>   click that swaps the item; the same Part/container machinery the bookcase and table prove.

Licence gate: `bibliocraft: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`bibliocraft: registry -> OURS on main (status=ported): publish an Update, never an Add` (exit 0);
`precheck-mod.py` exits 3 (`already ported - not a new dispatch`, a continuation slice). Manifest
re-measured before the slice: 0.2.10 at `7ec3f5b`, delivered package 1,214,781 B sha256
`4ad63cf5…f9d7`. Merge state: `main` heads **0.2.6**; PR **#2622** (`Update bibliocraft 0.2.10`,
branch `submit/bibliocraft-0.2.7`) **OPEN**, mergedAt **null** - the only open bibliocraft PR -
so **0.2.11 is unused**. Both blocked verdicts stand short-quoted (pin unchanged):
`blocked(start_riding_target Target::General)` and `blocked(count_bookshelves)`.

### The exact census (pack jar `bibliocraft-1.21.1-1.6.5.jar`; tag `26.1.2-1.7.1`)

| category | carried (12 woods x 16 colours) |
|---|---|
| floor/wall blockstates | 192 + 192 (`facing` x `open` variants, wall `uvlock`) |
| item definitions | 192 (the floor item only, `DisplayCaseItem`) |
| block models | 768 children (4 per colour/wood: floor/wall x closed/open) + 4 shared templates |
| block declarations | 384 (floor with `wall_block`, wall with `item: false`) |
| recipes | 192 (`SGS/SWS/SSS`) |
| loot tables | 384 (floor drops itself, wall drops the floor item) |
| tags | `display_cases` 384 blocks / 192 items, `mineable/axe` |
| sounds/textures | `display_case_open`/`_close` + 2 oggs; upstream's `display_case_glass.png` |

### Upstream read (tag `26.1.2-1.7.1`, behaviour only)

| area | file | extracted |
|---|---|---|
| registration | `BCBlocks.java:75-76,153-157` | both forms `Nested` over wood x `DyeColor`, wood properties + `noOcclusion` |
| states | `AbstractDisplayCaseBlock.java:22-28,59-62` | `facing` + `waterlogged` + `open`, default north/false/false |
| use order | `AbstractDisplayCaseBlock.java:36-50` | sneak toggles; closed opens; open+empty hand+empty slot closes; else parent |
| swap | `BCFacingInteractibleBlock.java:29-50` | hand <-> slot 0 through `BCUtil.swapItem` when `canAccessFromDirection` |
| access | `DisplayCaseBlock.java:21-24`, `WallDisplayCaseBlock.java:40-43` | floor: UP only; wall: its facing face |
| placement | `DisplayCaseItem.java:19-24` | clicked UP -> floor block else wall block, facing opposite the look |
| shapes | `DisplayCaseBlock.java:14-15,26-29`, `WallDisplayCaseBlock.java:21-24,45-53` | floor: half-height Z box, X box on an east/west facing (axis); wall: one box rotated per facing |
| block entity | `DisplayCaseBlockEntity.java:8-11` | `BCBlockEntity(type, 1, 1, …)`: one slot |
| sounds | `AbstractDisplayCaseBlock.java:64-67` | open/close on the `open` change |

### What shipped (0.2.11)

- **384 display case blocks**: `<colour>_<wood>_display_case` and its `_wall_` form for all 12
  woods and 16 colours, on the white-glazed-terracotta template with the declared `waterlogged`
  and `open` states (16 each), the `facing` shape table (floor axis-dependent, wall rotated),
  `occludes: false`, MIT models, blockstates, one item per floor case, recipes, loot, the
  `display_cases` tags, lang, sounds and the creative tab. The wall form is `item: false` and
  paired through the floor declaration's `wall_block`, so the one item places the floor form on
  a floor and the wall form on a horizontal face - the sign mechanism, measured green.
- **The `display_case` block entity and Part**: one type over all 384 blocks, a one-slot
  container reachable from every face (no menu - upstream swaps by click), sized by its tick.
- **The click** (`right_click_block`): `open` toggles/opens/closes in upstream's order, and an
  accessible open case exchanges the clicked hand with slot 0 in one transaction
  (`HostTransaction`), with the open/close sound. `Family::DisplayCase`, the id builders, the
  action table, the access rule, both shape tables and the 16-state constant carry the rules
  with 6 new runtime tests (39 total).

### Deviations (recorded, not faked)

1. **The swap is a raw whole-slot exchange**, not `BCUtil.swapItem`'s capacity-checked
   extract-then-insert: a case holding a full stack of one item exchanges it whole with the
   hand instead of refusing a different item. The e2e's put/take round trip is the same.
2. **`waterlogged` is a declared state, not fluid logic**, as for every other family here.
3. **The wall form's rotated boxes are normalized** by the port's `rotate_y`; upstream's
   `ShapeUtil.rotate` composes an AABB whose bounds can invert for east/west, so the port keeps
   ordered min/max (the geometry is the same box).
4. **`map_color` is the template's**, and the wall form has no item (upstream's `DisplayCaseItem`
   is the floor one).
5. **No advancements** are carried, consistent with the port's other families.
6. **The lock (`LockCode`) is not ported**: upstream's `BCBlockEntity` can carry a lock
   component; the pin's container has no lock surface this slice uses.

### Red -> green, hosted

Red first: the runtime tests were written and pushed alone (branch `a62ec87`, run 49994853685).
That run was superseded and cancelled before its ladder log could be downloaded, so the quoted
red is the first green attempt's compile error, which is the same missing surface: run
**49999663591** failed the ladder with
`error[E0277]: the trait bound DisplayCasePart: BlockPart is not satisfied` (EXIT:101).

Green cycles (each finding one fact):

| run | what it taught | fix |
|---|---|---|
| 49999663591 | every `BlockEntityPart` must also be a `BlockPart` | added the empty `impl BlockPart for DisplayCasePart` |
| 50002857400 | `place_wood` takes `(x z item)`, not `(x y z item)` | fixed the call |
| 50014529060 | clippy `useless_vec` on `vec![north].iter()`; a `setup()` call had been swallowed by a comment line | `[north].iter()`; restored the line |
| 50023798567 | `ctl select` before the `give` landed (next tick) | a `ctl wait 3` between give and select |
| 50035362876 | after extracting, the hand holds the item, so the next click swaps again instead of closing | clear the hand before the closing click |
| 50044955168 | the clears had removed the remaining display case items | re-give before the rotated/wall placements |
| 50056221053 | the `unzip` stream into `grep -q` dies of SIGPIPE under `pipefail` once the tab is large | here-strings for every `grep -q` |
| 50057835376, 50060668236 | `BX=WDX+1` is a string, not arithmetic | `BX=$((WDX + 1))` |
| 50066734160 | the wall case was out of reach for the break | teleport beside it |
| **50068989875** | first full green: ladder, e2e `PASS` + `EXIT:0`, `SELFTEST=1` `EXIT:1` | - |
| **50073297373** | final: the display case assertion is first in the SELFTEST block, so the inverted leg fails on it | reordered |

Final run **50073297373** (branch `c754213`): fmt `EXIT:0`, **39 tests**, clippy `EXIT:0`;
e2e default `PASS` + `EXIT:0`; inverted `SELFTEST=1`:
`FAIL: SELFTEST: expected the display case to read open=true, found
'bibliocraft:red_oak_display_case[facing=south,open=false,waterlogged=false]' (selftest, must
fail) - the display-case assertion can fail (this exit 1 is the proof)` + `EXIT:1`.
Logs mirrored under `../_shared/evidence/github-actions-probes/bibliocraft/run-50073297373/`
and copied to `../_shared/evidence/bibliocraft/e2e-50073297373.log` / `e2e-selftest-50073297373.log`.

### In-game assertions (the display case phase)

| assertion | value in the log |
|---|---|
| the floor case places facing the player | `bibliocraft:red_oak_display_case[facing=south,open=false,waterlogged=false]` |
| the first click only opens (no swap) | `open=true`, diamonds in hand 1 |
| the second click swaps the diamond in | `diamonds in the inventory after putting one in: 0` |
| the empty-hand click takes it back (second readout) | `diamonds back after the empty-hand click: 1` |
| the hand is cleared and the empty case closes | `the empty open case closed again: …open=false…` |
| a side click does not swap, the top one does | `after a side click with a stick: diamonds in the inventory 0, sticks 1` / `after the top click: diamonds 1, sticks 0` |
| a case placed from another side rotates | `rotated placement: …facing=east…` |
| the side click places the wall form | `bibliocraft:red_oak_wall_display_case[facing=south,…]` |
| the wall case swaps from its facing side | `diamonds after putting one in the wall case: 0`, then `…taken back…: 1` |
| the barrel differential is a menu, not a swap | `vanilla barrel menu slots from the same click: 27`, diamonds still 1 |
| 16 states bind per form | `16 x 2 display case states bound (facing x open x waterlogged)` |
| the delivered tags are the exact census | `display case tag entries in the delivered package: 384 blocks + 192 items` |
| the tag is live in game and stone is not | `display case tag: the red oak display case is in it, stone is not` |
| an uncarried wood is refused | `a display case in a wood type that does not exist is refused by give and setblock` |
| the broken wall case drops the floor item | `the broken wall display case dropped its floor item` |
| inverted SELFTEST (this slice's assertion first) | the `FAIL:` line above + `EXIT:1` |

The recipes, from `craft_check.py` in the same run: `red oak display case -> {"count": 1,
"item": "bibliocraft:red_oak_display_case", "slot": 200}`, `lime spruce display case -> …
"lime_spruce_display_case"`, `wrong display case wool -> null`.

### Coverage (this slice's family)

| family | state |
|---|---|
| display cases: 384 blocks (floor + wall, 12 woods x 16 colours) | tested: the display case phase (open/close order, hand swap in and out, access differential, facing from the look, wall form from a side click, 32 states bound, tag census + live membership, unknown wood refused, wall loot) |
| the display case recipe | tested: craft_check.py (red oak, lime spruce, wrong-wool control) |
| the display case block entity (one slot, every face) | tested: the click swap round trip; hopper faces are the container declaration (unit test in support.rs) |
| seat entity / riding | blocked(start_riding_target Target::General) - unchanged (same pin) |
| the bookcase's enchanting filled count | blocked(count_bookshelves) - unchanged (same pin) |
| the table's click-swap and cloth tint | not ported - unchanged (slice 6) |
| the remaining furniture (clocks, labels, potion shelves, ...) | not ported (later slices) |

### Upstream defects fixed

**None found.** Checked: the templates reference vanilla plank/wool/iron textures and
upstream's own `display_case_glass` (carried, MIT); the recipe's `#c:glass_blocks` is supplied by
the port (26.3 ships no `c` tags); the wall form's item-less declaration is upstream's own design.
The `ShapeUtil.rotate` bound inversion is recorded as a deviation (3), not claimed as a defect,
because the upstream AABB normalisation was not read.

### Verification (0.2.11)

| check | result |
|---|---|
| `cargo test` (hosted, run 50073297373) | **39 passed, 0 failed** (33 before + the display case family, action table, access, both shapes, states) |
| `cargo clippy --all-targets -- -D warnings` (hosted) | `EXIT:0`, 0 warnings |
| `cargo fmt --check` (hosted) | `EXIT:0` |
| package build x2 (`hmod-package-50073297373` artifact) | **2,161,495 B**, sha256 `39f25ee08874eae66cb9929412e1522d7c01fa6c4a2b5bb7cfd717d3abafc344`, version inside 0.2.11, 4377 entries, deployed by `gh-slice.sh mirror` |
| `cargo horizon-mod check bibliocraft.hmod` (hosted) | `CHECK_EXIT=0` |
| `cargo horizon-mod fits bibliocraft.hmod --build 7ec3f5b` (hosted) | `FITS_EXIT=0` |
| `verify-sdk-package.py bibliocraft` | 0/1 - every check ok except `package matches the tree: differs: README.md` (see the note below) |
| `check-slice.py bibliocraft --strict` | ok |
| `check-e2e-logs.py bibliocraft --strict` | 20/20 |
| `check-skills.py --notes ports/bibliocraft --strict` | PASS |
| `check-skills.py --vision …` / `--ci …` | PASS |

**The one verify-sdk-package failure is pre-existing hosted-route drift, not a product defect:**
the hosted archive packs the author repo's `README.md` (main still carries the slices-1-2 text
from the 0a875da era), while the port's README is current. `gh-slice.sh prepare` does not copy
`README.md` to the test branch and this job may not touch the repo's `main`, so the archive cannot
carry the port's README. The archive's runtime, manifest, content and pin are all verified
separate checks and pass; the deployed sha matches the hosted manifest.

Visual: screenshots read-open 2 frame(s) of the final run, sha256 69fbf0e92d5b9aed067542c8ac7eb4369aa40042ffcd7c75b9c56cdabb041e2b, a49bef622da9f578c5ecdf2d07d26bf70e23677faa96025c78e9023f13cd2c71; the other six frames of the same harness were read-open in the prior identical run 50068989875 (their hashes are in its manifest) and all eight of the final run are recorded in shots-manifest.txt, verdict recorded (valid non-blank 1280x720 renders; no pixel-level claim), PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

### Changelog (0.2.11)

> 0.2.11 - slice 11: the display cases. A floor and a wall display case in every wood and
> colour (384 blocks), each a one-slot case: a click opens it, swaps the clicked hand with its
> item, and closes it when empty; the floor form is reachable from its top face, the wall form
> from the face it faces, and the one item places either (up is the floor, a side is the wall).
> What changed since 0.2.10 for api 0.2: runtime gained Family::DisplayCase, the display case id
> builders, the click-action table, the access rule, both shape tables and the state constant
> (39 tests); support gained the `display_case` block entity, its one-slot container and Part,
> and the transactional click swap; the package gained 384 blocks and 192 items (blockstates,
> 768 models + 4 templates, declarations with the `wall_block` pair, recipes, loot, tags, lang,
> the two sounds and the glass texture). Proven hosted: ladder green, the floor case opened and
> swapped a diamond in and out, the side face refused while the top face swapped, the wall form
> placed by a side click and swapped from its facing side, a barrel opened a menu instead, 32
> states bound, the tags 384+192 with live membership, a missing wood refused, the broken wall
> case dropped the floor item, SELFTEST inverted naming the observed state. Still open: the seat
> entity (blocked(start_riding_target)), the enchanting filled count (blocked(count_bookshelves)),
> the table's click-swap and cloth tint, and the remaining furniture families.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- Family: the **potion shelf family** (gap row "the other furniture (…, potion shelves, …)") -
  upstream `BCBlocks.POTION_SHELF` is one `GroupedHolder` over the 12 wood types,
  `PotionShelfBlock extends BCFacingInteractibleBlock` with a 12-slot `PotionShelfBlockEntity`,
  a `PotionShelfMenu` and a `lookingAtSlot` that maps the hit vector to one of 3 x 4 cells -
  the next machines-tier container after the display case.
- Tier fit: ledger tier `machines` - a block entity, a menu, and a click that routes to one of
  twelve slots; the same Part/container machinery the bookcase proves, plus the shelf's own
  per-slot hit mapping.
- Concrete assertion: give and place `bibliocraft:oak_potion_shelf`, open its menu, put a
  potion into a slot through the menu, read it back, click the block at a second cell with
  another potion and assert it lands in that cell's slot (not the first); the differential is
  the same click on a plain barrel; inverted under `SELFTEST=1`.
- Also re-check both blocked verdicts at the next pin: `blocked(start_riding_target
  Target::General)` (seat mount) and `blocked(count_bookshelves)` (enchanting filled count).

## Slice 12 (0.2.12, 2026-12-17) - the potion shelves

Gate (evidence `../_shared/evidence/bibliocraft-topup/gate12.log`: licence, dispatch, precheck, package sha and the open PR's merge state): the scoped row is this file's own tail `## Next slice` (the potion shelf family), quoted:

> - Family: the **potion shelf family** (gap row "the other furniture (…, potion shelves, …)") -
>   upstream `BCBlocks.POTION_SHELF` is one `GroupedHolder` over the 12 wood types,
>   `PotionShelfBlock extends BCFacingInteractibleBlock` with a 12-slot `PotionShelfBlockEntity`,
>   a `PotionShelfMenu` and a `lookingAtSlot` that maps the hit vector to one of 3 x 4 cells -
>   the next machines-tier container after the display case.

Licence gate: `bibliocraft: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`bibliocraft: registry -> OURS on main (status=ported): publish an Update, never an Add` (exit 0);
`precheck-mod.py bibliocraft` exits 3 (`already ported - not a new dispatch`, a continuation
slice). Manifest re-measured before the slice: 0.2.11 at `7ec3f5b`, delivered package
2,161,495 B sha256 `39f25ee0…afc344`. Merge state (`gh pr view 2622 --json state,mergedAt` and
the registry entry on `main`): `main` heads **0.2.6**; PR **#2622** (`Update bibliocraft 0.2.11`,
branch `submit/bibliocraft-0.2.7`) **OPEN**, mergedAt **null** - the only open bibliocraft PR -
so **0.2.12 is unused**. Both blocked verdicts stand short-quoted (pin unchanged):
`blocked(start_riding_target Target::General)` and `blocked(count_bookshelves)`.

### The exact census (pack jar `bibliocraft-1.21.1-1.6.5.jar`; tag `26.1.2-1.7.1`)

| category | carried (12 wood types) |
|---|---:|
| blockstates | 12 (`facing` variants, `uvlock`) |
| item models/definitions | 12 |
| block models | 13 (12 wood children + 1 shared template) |
| recipes | 12 (`SSS/P#P/SSS`) |
| loot tables | 12 |
| advancements | 12 (not carried - this port's rule) |
| block/item tags | `potion_shelves` (block + item), `potion_shelf_potions` (item), `mineable/axe` |

`BCBlocks.java:71` registers it as `woodenBlock("potion_shelf", PotionShelfBlock::new)` -
one `GroupedHolder` over the 12 wood types; `BCBlockEntities.java:45` is one
`POTION_SHELF` type over every holder, `BCMenus.java:30` one `PotionShelfMenu`.

### Upstream read (tag `26.1.2-1.7.1`, behaviour only)

| area | file | extracted |
|---|---|---|
| registration | `BCBlocks.java:71`, `BCBlockEntities.java:45` | one holder over the 12 woods; one BE type |
| states | `BCFacingBlock`/`BCWaterloggedBlock` | `facing` (default north) + `waterlogged`; placement is the look's opposite |
| shape | `PotionShelfBlock.java:19-23,41-47` | north: panel `0,0.0625,0.75..1,1,1` + feet `0,0,0.75..0.0625,0.0625,1` and `0.9375,…`; rotated per facing |
| access | `BCFacingInteractibleBlock.canAccessFromDirection` | `facing == direction \|\| facing == direction.getOpposite()` |
| hit mapping | `PotionShelfBlock.lookingAtSlot` | across the axis clockwise of the facing, mirrored when that direction is positive; 4 columns x 3 rows of 0.21875 boxes from x 0.171875, y top 0.90625, row pitch 0.3125; `-1` outside |
| use order | `BCFacingInteractibleBlock.useItemOn` | sneak passes; inaccessible face or no cell falls to the block's use (the menu); a cell swaps the hand with that slot (`BCUtil.swapItem`, capacity-checked); a failed swap falls to the menu |
| block entity | `PotionShelfBlockEntity.java:14-26` | `super(POTION_SHELF, 12, 1, defaultName("potion_shelf"), …)`; `isValid` = `BCTags.Items.POTION_SHELF_POTIONS` |
| menu | `PotionShelfMenu.addSlots` | 3 rows x 4 columns at `(53 + j*18, 15 + i*19)`; inventory at `(8, 84)` |
| renderer | `PotionShelfBER` | draws the stored bottles in world (client-side; not carryable in a content package) |

### What shipped (0.2.12)

- **12 potion shelves**: `<wood>_potion_shelf` on the white-glazed-terracotta template with the
  declared `waterlogged` state (8 states each), the facing shape table (the panel + two feet,
  rotated), `occludes: false` (upstream's `noOcclusion`), MIT models (the template + one child per
  wood, all referencing vanilla plank textures - no new texture), blockstates, item definitions,
  per-wood recipes, self-drop loot, `potion_shelves` tags + `mineable/axe`, lang, and the creative
  tab (after the bookcases, upstream's order).
- **The `potion_shelf` block entity and Part**: one type over all 12 blocks, a 12-slot container
  reachable from every face (a hopper may fill and empty it) with the content menu
  `bibliocraft:potion_shelf` (`{"slots": 12}`) and the upstream 3 x 4 screen layout.
- **The click** (`right_click_block`): an accessible face (front or back) and a hit inside one of
  the 3 x 4 cells exchanges the clicked hand with THAT cell's slot in one transaction
  (`HostTransaction`); an inaccessible face, a miss between cells, a refused item or a stack
  that does not fit opens the menu instead - upstream's fall-through.
- **The potion filter and the slot capacity**, enforced in the tick: a non-potion is handed
  back (upstream's `isValid` refuses it at insert) and a stack is clamped to one item with the
  rest handed back (upstream's `slotCapacity` 1) - both one tick late, the pin's container having
  neither a filter nor a per-slot limit.
- `runtime::Family::PotionShelf` (the suffix collision with `_shelf` resolved by the longest
  match), `POTION_SHELF_SLOTS`, `POTION_SHELF_MENU`, `POTION_SHELF_POTIONS`, `potion_shelf_id(s)`,
  `potion_shelf_shape`, `potion_shelf_access`, `potion_shelf_slot` and `potion_shelf_swap`
  carry the rules with 7 new tests (46 in all).

### Deviations (recorded, not faked)

1. **The in-world bottle display is not ported**: upstream draws the stored items with a
   `PotionShelfBER`, a client block-entity renderer a content package cannot carry. The slots
   are real (menu, hopper, click); the bottles are only visible in the menu.
2. **`waterlogged` is a declared state, not fluid logic**, as for every other family here.
3. **The slot filter and capacity are one tick late**: upstream refuses a non-potion and a
   multi-item stack at insert time; the tick hands them back instead. (The bookcase's recorded
   gap for capacity does not apply here: `ItemStack::split` hands the excess back with its
   components.)
4. **A click with a stack of more than one in hand opens the menu** instead of inserting one
   item: upstream's `insert` returns less than the stack and aborts the swap - the same
   outcome.
5. **The lock (`LockCode`) is not ported**, as for the display case.
6. **No advancements** are carried, consistent with the port's other families.
7. **`map_color` is the template's**.

### Red -> green, hosted

Red first, hosted: with only the runtime tests added, run **50095611093** (Sengi route)
failed the ladder: `error[E0432]: unresolved imports crate::runtime::potion_shelf_access,
crate::runtime::potion_shelf_ids, crate::runtime::potion_shelf_slot,
crate::runtime::potion_shelf_swap` (`unit.log:82`), `EXIT:101`; fmt `EXIT:0`. An earlier red
(50093988892) was a `cargo fmt` diff of five long lines in the new test and glue, fixed before
the real red was observed.

Green took three more hosted cycles, each finding one fact:

| run | what it taught | fix |
|---|---|---|
| 50096944580 | the shift-clicked glass-bottle stack did not reach slot 301 (slot 0 held the same item and takes up to 16), so slot 301 read 0 | shift-click experience bottles instead (slot 0 holds a glass bottle) |
| 50103243910 | `put_one minecraft:stone 302` had no stone to put | give the stone first |
| 50105703702 | a pre-existing lantern placement failed once (`no visible face to place bibliocraft:red_fancy_gold_lantern against at [30, 81, 22]`) after passing in the two earlier runs - a harness flake, not this slice | re-ran the failed e2e job once on the same run id |

Final accepted run **50105703702** (`ROUTE_DECISION backend=github kind=full`; the red run was
routed to Sengi and one cancelled dispatch to Groundbox by the capacity queue, not by a
failure): fmt `EXIT:0`, **46 tests**, clippy `EXIT:0`; e2e default `PASS` + `EXIT:0`; inverted
`SELFTEST=1`: `FAIL: SELFTEST: expected the potion shelf slot 0 to hold minecraft:stone, found
'minecraft:glass_bottle' (selftest, must fail) - the potion-shelf assertion can fail (this exit
1 is the proof)` + `EXIT:1`. Logs mirrored under
`../_shared/evidence/github-actions-probes/bibliocraft/run-50105703702/` and copied to
`../_shared/evidence/bibliocraft/e2e-50105703702.log` / `e2e-selftest-50105703702.log`.

### In-game assertions (phase n, The End)

| assertion | value in the log |
|---|---|
| the shelf places facing the player | `potion shelf placed: bibliocraft:oak_potion_shelf[facing=south,waterlogged=false]` |
| its menu opens with 12 slots | `potion shelf menu slots: 12` |
| a potion goes into slot 0 through the menu | `slot 0 (300) holds a glass bottle` |
| a shift-clicked stack leaves one item | `after a shift-click of the bottle stack, slot 301 holds 1` |
| a stone is refused by the tick | `slot 302 is empty again: the potion shelf refused the stone` |
| a cell click lands in THAT cell, not the first slot | `the second potion landed in its clicked cell: slot 3 holds minecraft:honey_bottle, slot 0 still minecraft:glass_bottle` |
| a refused item's cell click opens the menu | `a stone cell click opens the menu instead of filling the cell` |
| the barrel differential is a menu | `vanilla barrel menu slots from the same click: 27`, `the barrel differential: a 27-slot menu, no cell swap` |
| the delivered tags are the exact census | `potion shelf tag entries in the delivered package: 12 blocks + 12 items, 8 potion kinds` |
| the tags are live in game | `TAG_POTION_SHELF` and `TAG_POTION_SHELF_AXE` messages |
| the declared states bind | `8/8 potion shelf states bound (facing x waterlogged)` |
| inverted SELFTEST (this slice's assertion first) | the `FAIL:` line above + `EXIT:1` |

The recipe, from `craft_check.py` in the same run: `potion shelf -> {"count": 1, "item":
"bibliocraft:oak_potion_shelf", "slot": 200}`.

### Coverage (this slice's family)

| family | state |
|---|---|
| potion shelves: 12 blocks, one per wood type | tested: phase n (place + facing, 12-slot menu, menu insert, shift-click clamp, stone refused, per-cell click mapping, refused-item click opens the menu, 8 states bound, tag census + live membership, barrel differential) |
| the potion shelf recipe | tested: craft_check.py (oak potion shelf) |
| the potion shelf block entity (12 slots, every face, potion filter) | tested: phase n reads through the menu; the container declaration has a unit test in support.rs |
| the in-world bottle renderer (`PotionShelfBER`) | not ported - a client renderer a content package cannot carry (deviation 1) |
| seat entity / riding | blocked(start_riding_target Target::General) - unchanged (same pin) |
| the bookcase's enchanting filled count | blocked(count_bookshelves) - unchanged (same pin) |
| the table's click-swap and cloth tint | not ported - unchanged (slice 6) |
| the remaining furniture (clocks, labels, typewriters, printing tables, cookie jars, dinner plates, disc racks, sword pedestals, armour stands, big books, shelf backs) | not ported (later slices) |

### Upstream defects fixed

**None found.** Checked: the template references only vanilla plank textures (present in 26.3);
the recipe names the wood's own planks and slab plus a glass bottle (all vanilla); the
`potion_shelf_potions` tag lists the vanilla bottles plus optional foreign mods (not in the
registry, so not declared, as with the bookcase's guide books); and the hit mapping's mirror
rule was verified against a real click in game (aiming at the upper-right of the south face
landed the honey bottle in slot 3, the cell that point maps to).

### Verification (0.2.12)

| check | result |
|---|---|
| `cargo test` (hosted, run 50105703702) | **46 passed, 0 failed** (39 before + 6 runtime + 1 support rules) |
| `cargo clippy --all-targets -- -D warnings` (hosted) | `EXIT:0`, 0 warnings |
| `cargo fmt --check` (hosted) | `EXIT:0` |
| package build x2 (`hmod-package-50105703702`) | byte-identical, **2,193,711 B**, sha256 `6e77e4c1ef20416dabef8812ef249300e0d9e6f3060043dbb21c1c52931cf51b`, version inside 0.2.12, deployed by `gh-slice.sh mirror` |
| `cargo horizon-mod check bibliocraft.hmod` (hosted) | `CHECK_EXIT=0` |
| `cargo horizon-mod fits bibliocraft.hmod --build 7ec3f5b` (hosted) | `FITS_EXIT=0` |
| `verify-sdk-package.py bibliocraft` | 0/1 - every check ok except `package matches the tree: differs: README.md` (the known hosted-route drift, slice 11's note) |
| `check-slice.py bibliocraft --strict` | ok |
| `check-e2e-logs.py bibliocraft --strict` | 22/22 |
| `check-skills.py --notes ports/bibliocraft --strict` | PASS |
| `check-skills.py --vision …` / `--ci …` | PASS |

Visual: screenshots read-open 1 frame(s), sha256 9d3ec1682a7b2e544b1bb210b49fb00c1f85c33c353526d04fb5bd3168178224, verdict recorded (a valid non-blank 1280x720 render of the potion-shelf fixture; this model cannot render frames to a pixel-level visual claim, so none is made; the other 8 frames of the same run are hashed in shots-50105703702/shots-manifest.txt), PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend tried

### Changelog (0.2.12)

> 0.2.12 - slice 12: the potion shelves. A 12-slot, potion-only shelf in every wood type
> whose 3 x 4 menu opens by a click and whose cells each swap the hand with that cell's slot
> when clicked (the hit point decides the cell, front or back). What changed since 0.2.11 for
> api 0.2: runtime gained Family::PotionShelf (the longest suffix match, so a potion shelf is
> not a shelf), POTION_SHELF_SLOTS/MENU/POTIONS, the id builders, the shape, the access rule,
> the hit-to-cell mapping and the swap rule with tests (46 tests); support gained the
> `potion_shelf` block entity, its 12-slot container and Part (the tick's potion filter and
> one-item clamp, the 3 x 4 screen), and the cell click; the package gained 12 blocks and
> their items (blockstates, 12 models + 1 template, declarations, recipes, loot, tags, lang,
> the menu) plus the potion tag. Proven hosted: ladder green, the menu's 12 slots, a potion
> stored per clicked cell (a second cell, not the first slot), a stone refused by the tick and
> by a cell click that opens the menu, a shift-clicked stack clamped to one, a barrel menu
> differential, 8 states bound and the tags 12+12 blocks/items with 8 potion kinds, SELFTEST
> inverted naming the observed slot. Still open: the seat entity
> (blocked(start_riding_target)), the enchanting filled count (blocked(count_bookshelves)),
> the table's click-swap and cloth tint, and the remaining furniture families.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- Family: the **cookie jar family** (gap row "the other furniture (…, cookie jars, …)") -
  upstream `BCBlocks.COOKIE_JAR` is one `DeferredBlock` over `CookieJarBlock extends
  BCEntityBlock`, an 8-slot, capacity-1 `CookieJarBlockEntity` with a `CookieJarMenu` - the
  next machines-tier container after the potion shelf, and it has no per-cell hit mapping, so
  it reuses this slice's menu/tick machinery directly.
- Tier fit: ledger tier `machines` - a block entity, a menu and a filter; no new hook surface.
- Concrete assertion: give and place `bibliocraft:cookie_jar`, open its menu, put a cookie into
  a slot through the menu and read it back, assert a non-cookie is refused, and assert the
  broken jar spills its contents; the differential is a vanilla barrel; inverted under
  `SELFTEST=1`.
- Also re-check both blocked verdicts at the next pin: `blocked(start_riding_target
  Target::General)` (seat mount) and `blocked(count_bookshelves)` (enchanting filled count).

## Slice 13 (0.2.13, 2026-12-17) - the cookie jar

Gate (evidence `../_shared/evidence/bibliocraft-topup/gate13.log`: licence, dispatch, precheck, package sha and the registry's merge state): the scoped row is this file's own tail `## Next slice` (the cookie jar family), quoted:

> - Family: the **cookie jar family** (gap row "the other furniture (…, cookie jars, …)") -
>   upstream `BCBlocks.COOKIE_JAR` is one `DeferredBlock` over `CookieJarBlock extends
>   BCEntityBlock`, an 8-slot, capacity-1 `CookieJarBlockEntity` with a `CookieJarMenu` - the
>   next machines-tier container after the potion shelf, and it has no per-cell hit mapping, so
>   it reuses this slice's menu/tick machinery directly.

Licence gate: `bibliocraft: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate: `bibliocraft: registry -> OURS on main (status=ported): publish an Update, never an Add` (exit 0); `precheck-mod.py bibliocraft` exits 3 (`already ported - not a new dispatch`, a continuation slice). Manifest re-measured before the slice: 0.2.12 at `7ec3f5b`, delivered package 2,193,711 B sha256 `6e77e4c1…cf51b`. Merge state (`gh pr list`/`gh api` on the registry entry): `main` heads **0.2.12** (PR #2622 `Update bibliocraft 0.2.12` **MERGED**), **no bibliocraft PR is open**, so **0.2.13 is unused**. Both blocked verdicts stand short-quoted (pin unchanged): `blocked(start_riding_target Target::General)` and `blocked(count_bookshelves)`.

### The exact census (pack jar `bibliocraft-1.21.1-1.6.5.jar`; tag `26.1.2-1.7.1`)

| category | carried |
|---|---|
| blockstates | 1 (`open` -> two models; `waterlogged` falls through) |
| item definitions | 1 |
| block models | 2 (`cookie_jar`, `cookie_jar_open`) |
| block textures | 2 (upstream MIT `cookie_jar_side`, `cookie_jar_bottom`; the models also reference vanilla `iron_block`/`glass`) |
| recipes | 1 (` I / GCG / GRG`) |
| loot tables | 1 |
| menus | 1 (`horizon/menu/cookie_jar.json`, 8 slots) |
| lang keys | 2 (`block.` + `container.`) |
| advancements | 1 (not carried - this port's rule) |
| tags | `bibliocraft:cookie_jar_cookies` (item, 1 vanilla cookie) and `minecraft:mineable/pickaxe` |

`BCBlocks.java:122` registers it as one `DeferredBlock` (`basicBlock("cookie_jar", CookieJarBlock::new, () -> BlockBehaviour.Properties.ofFullCopy(Blocks.GLASS))`); `BCBlockEntities.java:37` is one `COOKIE_JAR` type; `BCMenus.java:25` one menu.

### Upstream read (tag `26.1.2-1.7.1`, behaviour only)

| area | file | extracted |
|---|---|---|
| registration | `BCBlocks.java:122`, `BCBlockEntities.java:37`, `BCMenus.java:25` | one block, one BE type, one menu |
| states | `CookieJarBlock.java` | `OPEN` (`BlockStateProperties.OPEN`, default false) + `WATERLOGGED`; default `open=false, waterlogged=false` |
| shape | `CookieJarBlock.getShape` | `OPEN_SHAPE` = body `0.125,0,0.125..0.875,0.625,0.875` + neck `0.25,0.625,0.25..0.75,0.75,0.75`; closed adds the lid `0.1875,0.75,0.1875..0.8125,0.875,0.8125` |
| comparator | `CookieJarBlock.getAnalogOutputSignal` | `open ? 15 : 0` (`hasAnalogOutputSignal` true) |
| block entity | `CookieJarBlockEntity.java:38` | `super(BCBlockEntities.COOKIE_JAR.get(), 8, 1, defaultName("cookie_jar"), …)`: 8 slots, capacity 1; `isValid` = `BCTags.Items.COOKIE_JAR_COOKIES` |
| open state | `CookieJarBlockEntity`'s `ContainerOpenersCounter` | `startOpen`/`stopOpen` write `OPEN` (`setBlock(…, 3)`) while any player has the menu open |
| menu | `CookieJarMenu.addSlots` | 4 columns x 2 rows: `(j*32+32, 22)` and `(j*32+32, 51)`; inventory `(8, 84)` |
| renderer | `CookieJarBER` | draws the stored cookies in world (client-side; not carryable in a content package) |
| tags | `BCTags.java:80`, `BCItemTagsProvider.java:70`, `BCBlockTagsProvider.java:45` | `cookie_jar_cookies` (cookie + optional foreign mods), `mineable/pickaxe` |
| recipe | `BCRecipeProvider.java:243-249` | ` I / GCG / GRG` with iron ingots, colorless glass panes, a cookie and redstone |

### What shipped (0.2.13)

- **The cookie jar block**: the `minecraft:glass` template (literal - upstream copies glass's properties), the declared `open` and `waterlogged` booleans (4 states), the open/closed shape table as outline *and* collision, `item: true`, upstream's MIT models and two textures, its blockstate and item definition.
- **The `cookie_jar` block entity and Part**: one type, an 8-slot container reachable from every face (a hopper may fill and empty it), the content menu `bibliocraft:cookie_jar` (`{"slots": 8}`) with upstream's 4 x 2 screen layout, and the tick's cookie-tag filter + one-item clamp.
- **The `open` state**: `player_container_open`/`player_container_close` keep an opener count per `(dimension, pos)` and write `open` (true while any player has the menu open); the block Part answers a comparator with `open ? 15 : 0` (`CookieJarBlock.getAnalogOutputSignal`), and `set_block_property` notifies the comparators itself.
- `runtime::Family::CookieJar` (the exact-id match - the one family with no wood prefix, which the suffix rule's `_` boundary cannot match), `COOKIE_JAR_SLOTS`, `COOKIE_JAR_MENU`, `COOKIE_JAR_COOKIES`, `cookie_jar_shape`, `cookie_jar_signal` and `cookie_jar_menu` with 4 new runtime tests and 1 support test (51 in all).
- The recipe, the cookie item tag, the pickaxe tag and the creative tab entry.

### Deviations (recorded, not faked)

1. **The in-world cookie renderer is not ported**: `CookieJarBER` is a client block-entity renderer a content package cannot carry. The slots are real; the cookies are only visible in the menu.
2. **`waterlogged` is a declared state, not fluid logic**, as for every other family here.
3. **The slot filter and capacity are one tick late**: the pin's container has no per-slot filter or limit, so the tick hands a non-cookie back and splits a stack to one item.
4. **The GUI background texture (`textures/gui/cookie_jar.png`) is not carried**: the content menu screen lays out slots only, like every menu in this port.
5. **No advancements** are carried, consistent with the port's other families.
6. **`map_color` is the template's** (glass).
7. **The item tag's optional foreign cookies are not declared**: only `minecraft:cookie` exists in this registry, as with the guide books and bottles.

### Red -> green, hosted

Red first, hosted, test-only tree: run **50147369704** (`ROUTE_DECISION backend=groundbox kind=full`) - fmt `EXIT:0`; unit failed to compile: `error[E0432]: unresolved imports super::COOKIE_JAR, super::COOKIE_JAR_COOKIES, super::COOKIE_JAR_MENU, super::COOKIE_JAR_SLOTS, super::cookie_jar_menu, super::cookie_jar_shape, super::cookie_jar_signal` (`unit.log:82`) and `error[E0599]: no variant, associated function, or constant named CookieJar found for enum Family` (x2), `EXIT:101`.

Green took two more hosted cycles, each finding one fact:

| run | what it taught | fix |
|---|---|---|
| 50148483499 | `Family::of("bibliocraft:oak_cookie_jar")` is `Some(CookieJar)` - the suffix rule is the naming rule, not the registry (a willow bookcase is a bookcase too); my test had asserted `None` | the test now documents the lenient classifier |
| 50150563378 | clippy `doc_lazy_continuation` on the `Core.openers` doc comment (a `-` list line without indentation) | reworded the doc |

Final accepted run **50152868589** (`ROUTE_DECISION backend=groundbox kind=full runner_label=groundbox-2vcpu-ubuntu-2404`): fmt `EXIT:0`, clippy `EXIT:0`, **51 tests**; e2e default `PASS` + `EXIT:0`; inverted `SELFTEST=1`: `FAIL: SELFTEST: expected the cookie jar slot 0 to hold minecraft:stone, found 'minecraft:cookie' (selftest, must fail) - the cookie-jar assertion can fail (this exit 1 is the proof)` + `EXIT:1`. Logs mirrored under `../_shared/evidence/github-actions-probes/bibliocraft/run-50152868589/` and copied to `../_shared/evidence/bibliocraft/e2e-50152868589.log` / `e2e-selftest-50152868589.log`.

### In-game assertions (phase p, The End)

| assertion | value in the log |
|---|---|
| the jar places closed | `cookie jar placed: bibliocraft:cookie_jar[open=false,waterlogged=false]` |
| its menu opens with 8 slots | `cookie jar menu slots: 8` |
| its open state follows the menu | `the jar reads open=true while its menu is open` |
| the comparator answers 15 while open | `wire power while the jar is open: 15` |
| a cookie goes into slot 0 through the menu | `slot 0 (300) holds a cookie` |
| a shift-clicked stack is clamped to one | `after a shift-click of the cookie stack, slot 0 holds 1` |
| a stone is refused by the tick | `slot 301 is empty again: the cookie jar refused the stone` |
| the comparator answers 0 after the close | `wire power after the menu closed: 0` |
| the delivered cookie tag is the census | `cookie jar tag entries in the delivered package: 1 cookie kinds` |
| the 4 declared states bind | `4/4 cookie jar states bound (open x waterlogged)` |
| the barrel differential is a menu | `vanilla barrel menu slots from the same click: 27` |
| the broken jar spills and drops itself | `cookies before the break: 2`, `{"block":"minecraft:air","drops":{"bibliocraft:cookie_jar":1,"minecraft:cookie":3}}`, `cookies in the break reply: 3` (the two placed for the break plus the one the clamp test left in slot 0) |
| inverted SELFTEST (this slice's assertion first) | the `FAIL:` line above + `EXIT:1` |

The recipe, from `craft_check.py` in the same run: `cookie jar -> {"count": 1, "item": "bibliocraft:cookie_jar", "slot": 200}`.

### Coverage (this slice's family)

| family | state |
|---|---|
| cookie jar (block, block entity, menu, cookie filter, capacity, open state, comparator, spill, tags, recipe) | tested: phase p (8-slot menu, cookie stored, stack clamped, stone refused, open=true/15 while open and open=false/0 after, 4 states bound, cookie tag 1, pickaxe tag live, break spills 3 and drops itself, barrel differential) and craft_check.py |
| the in-world cookie renderer (`CookieJarBER`) | not ported - a client renderer a content package cannot carry (deviation 1) |
| seat entity / riding | `blocked(start_riding_target Target::General)` - unchanged (same pin) |
| the bookcase's enchanting filled count | `blocked(count_bookshelves)` - unchanged (same pin) |
| the table's click-swap and cloth tint | not ported - unchanged (slice 6) |
| the remaining furniture (clocks, labels, typewriters, printing tables, dinner plates, disc racks, sword pedestals, armour stands, big books, shelf backs) | not ported (later slices) |

### Upstream defects fixed

**None found.** Checked: the recipe names tags this registry has (iron ingots, colorless glass panes, redstone) and vanilla's cookie; the models reference vanilla `iron_block`/`glass` plus the two carried MIT textures; the `cookie_jar_cookies` tag lists the vanilla cookie plus optional foreign cookies (not declared, as with the guide books); the openers counter and the comparator agree with each other in game (`open=true` read with wire power 15, `open=false` with 0).

### Verification (0.2.13)

| check | result |
|---|---|
| `cargo test` (hosted, run 50152868589) | **51 passed, 0 failed** (46 before + 4 runtime + 1 support) |
| `cargo clippy --all-targets -- -D warnings` (hosted) | `EXIT:0`, 0 warnings |
| `cargo fmt --check` (hosted) | `EXIT:0` |
| package build x2 (`hmod-package-50152868589`) | byte-identical, **2,201,077 B**, sha256 `89eac6f1db09036a2b92343db9bbbdb4b7cee7b483f9771828b641124d5fd164`, version inside 0.2.13, deployed by `gh-slice.sh mirror` |
| `cargo horizon-mod check bibliocraft.hmod` (hosted) | `CHECK_EXIT=0` |
| `cargo horizon-mod fits bibliocraft.hmod --build 7ec3f5b` (hosted) | `FITS_EXIT=0` |
| `verify-sdk-package.py bibliocraft` | 0/1 - every check ok except `package matches the tree: differs: README.md` (the known hosted-route drift: the branch's README is the author repo's, the port tree's is updated locally) |
| `check-slice.py bibliocraft --strict` | ok |
| `check-e2e-logs.py bibliocraft --strict` | 23/23 |
| `check-skills.py --notes ports/bibliocraft --strict` | PASS |
| `check-skills.py --vision …` / `--ci …` | PASS |

Visual: screenshots read-open 1 frame(s), sha256 76b76ee1676a5716cbe742708ebc1e56265dc010732398b39ea3c1ede7237289, verdict recorded (a valid non-blank 1280x720 render of the cookie-jar area after the spill: the chat log of the break sequence and a cookie item entity on the ground are visible; this model makes no pixel-level claim; the other 9 frames of the same run are hashed in shots-50152868589/shots-manifest.txt), PNGs deleted

CI: backend=groundbox (ROUTE_DECISION backend=groundbox kind=full); single backend: no other backend tried for the accepted run (the earlier red attempts ran GitHub-hosted and failed on code, not on the backend: 50148483499, 50150563378)

### Changelog (0.2.13)

> 0.2.13 - slice 13: the cookie jar. An 8-slot, cookie-only jar whose click opens its menu,
> whose open state a comparator answers and whose cookies spill when it breaks. What changed
> since 0.2.12 for api 0.2: runtime gained Family::CookieJar (the exact-id match for the one
> un-prefixed family), COOKIE_JAR_SLOTS/MENU/COOKIES, the shape, the comparator answer and the
> menu rule with tests (51 tests); support gained the `cookie_jar` block entity, its 8-slot
> container and Part (the tick's cookie filter and one-item clamp, the 4 x 2 screen, the
> comparator Part, and the container open/close hooks that write `open` from an opener count);
> the package gained the block and its item (blockstate, two models, two textures,
> declaration with the declared `open`, recipe, loot, the cookie tag, the pickaxe tag, lang,
> the menu) and the creative tab entry. Proven hosted: ladder green, the 8-slot menu, a cookie
> stored and a stack clamped, a stone refused, open=true with wire power 15 while the menu is
> open and open=false with 0 after, 4 states bound, the cookie tag 1, a broken jar spilling 3
> cookies beside its own drop, a barrel differential, SELFTEST inverted naming the observed
> slot. Still open: the seat entity (blocked(start_riding_target)), the enchanting filled
> count (blocked(count_bookshelves)), the table's click-swap and cloth tint, and the remaining
> furniture families.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- Family: the **disc rack family** (gap row "the other furniture (…, disc racks, …)") -
  upstream `BCBlocks.DISC_RACK`/`WALL_DISC_RACK` are one block and its wall form over a
  9-slot, capacity-1 `DiscRackBlockEntity` with a `DiscRackMenu` (music discs), the next
  machines-tier container after the cookie jar.
- Tier fit: ledger tier `machines` - a block entity, a menu and a filter; no new hook surface.
- Concrete assertion: give and place `bibliocraft:disc_rack`, open its 9-slot menu, put a
  music disc into a slot through the menu and read it back, assert a non-disc is refused, and
  assert the wall form (no item of its own) places from a side click and drops the floor item;
  the differential is a vanilla jukebox; inverted under `SELFTEST=1`.
- Also re-check both blocked verdicts at the next pin: `blocked(start_riding_target
  Target::General)` (seat mount) and `blocked(count_bookshelves)` (enchanting filled count).

## Slice 14 (0.2.14, 2026-12-18) - the disc racks

Gate (evidence `../_shared/evidence/bibliocraft-topup/gate14.log`: licence, dispatch, precheck, package sha and the registry's merge state): the scoped row is this file's own tail `## Next slice` (the disc rack family), quoted:

> - Family: the **disc rack family** (gap row "the other furniture (…, disc racks, …)") -
>   upstream `BCBlocks.DISC_RACK`/`WALL_DISC_RACK` are one block and its wall form over a
>   9-slot, capacity-1 `DiscRackBlockEntity` with a `DiscRackMenu` (music discs), the next
>   machines-tier container after the cookie jar.

Licence gate: `bibliocraft: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate: `bibliocraft: registry -> OURS on main (status=ported): publish an Update, never an Add` (exit 0); `precheck-mod.py bibliocraft` exits 3 (`already ported - not a new dispatch`, a continuation slice). Manifest re-measured before the slice: 0.2.14 at `7ec3f5b`, delivered package re-deployed by the accepted run below 2,212,198 B sha256 `3d4f6157…40d6`. Merge state (`gh api` on the registry entry + `gh pr list`, 2026-12-18): `main` heads **0.2.13** and **no bibliocraft PR is open**, so **0.2.14 is unused**. Both blocked verdicts stand short-quoted (pin unchanged `7ec3f5b`; `grep -c 'start_riding_target\|count_bookshelves' ports/_shared/sdk/7ec3f5b/surface.json` = 0): `blocked(start_riding_target Target::General)` and `blocked(count_bookshelves)`.

### The exact census (pack jar `bibliocraft-1.21.1-1.6.5.jar`; tag `26.1.2-1.7.1`)

| category | carried |
|---|---|
| blockstates | 2 (`disc_rack`, `wall_disc_rack`) |
| item definitions | 1 (`disc_rack` only: the wall form has no item of its own) |
| block models | 2 (`disc_rack`, `wall_disc_rack`) |
| block textures | 1 (upstream MIT `disc_rack.png`; the GUI texture `textures/gui/disc_rack.png` is not carried) |
| recipes | 1 (`RRR / SSS` with `c:rods/wooden` and `minecraft:wooden_slabs`) |
| loot tables | 2 (both drop `bibliocraft:disc_rack`) |
| menus | 1 (`horizon/menu/disc_rack.json`, 9 slots) |
| lang keys | 3 (`block.` x2 + `container.`) |
| advancements | 1 (not carried - this port's rule) |
| tags | `bibliocraft:disc_rack_discs` (item: `#c:music_discs`, the 22 vanilla discs; upstream's optional `#computercraft:disks` is not declared) and `minecraft:mineable/axe` (both blocks) |

`BCBlocks.java:126-127` registers the floor block and its wall form (both `ofFullCopy(Blocks.JUKEBOX).noOcclusion()`), `BCBlockEntities.java:39` is one `DISC_RACK` type over both, `BCItems.java:90` one `DiscRackItem`, `BCMenus.java:26` one menu, `BCTags.java:81` the disc tag.

### Upstream read (tag `26.1.2-1.7.1`, behaviour only)

| area | file | extracted |
|---|---|---|
| registration | `BCBlocks.java:126-127`, `BCBlockEntities.java:39`, `BCItems.java:90`, `BCMenus.java:26` | floor block + wall form, one BE type, one menu, one item |
| shape | `DiscRackBlock.getShape`, `WallDiscRackBlock.getShape` | the floor reads the facing's **axis** (Z boxes for north/south, turned a quarter for east/west); the wall rotates the north boxes per facing |
| hit slot | `DiscRackBlock.lookingAtSlot`, `WallDiscRackBlock.lookingAtSlot` | floor: nine slots along the facing axis, mirrored per facing (south/east read `coord-3.5`, north/west `12.5-coord`), `-1` outside; wall: nine slots down the vertical, slot 0 at the top |
| access | `canAccessFromDirection` (both) | floor: UP or a side across the facing axis; wall: the facing side or a side across it |
| placement | `DiscRackItem.getPlacementState` | an UP click places the floor form facing `getHorizontalDirection().getClockWise()`; any side click places the wall form facing the clicked face |
| container | `DiscRackBlockEntity.java` | `super(…, 9, 1, …)`: 9 slots, capacity 1, `isValid` = `BCTags.Items.DISC_RACK_DISCS` |
| menu | `DiscRackMenu.addSlots` | 9 slots at `(8 + i*18, 34)`, inventory at `(8, 84)` |
| item | `WallDiscRackBlock.asItem` | the wall block's item is the floor one |
| support | `DiscRackBlock.canSurvive` (sturdy below), `WallDiscRackBlock.canSurvive` (`WallTorchBlock`) | floor pops without support, wall without its facing support |
| renderer | `DiscRackBER` | draws the stored discs in world (client-side) |

### What shipped (0.2.14)

- **Both blocks**: the `minecraft:white_glazed_terracotta` template, `facing` (template) x declared `waterlogged` (8 states each), the axis-based floor shape and the per-facing wall shape as outline *and* collision, `occludes: false`, the floor declaration naming `wall_block` (the one item places either form) and the wall declaration `item: false`, upstream's MIT models (2) and texture (1), both blockstates and the one item definition.
- **The `disc_rack` block entity and Part**: one type over both blocks, a 9-slot disc-only container reachable from the access faces, the content menu `bibliocraft:disc_rack` (`{"slots": 9}`) with upstream's 9 x 1 layout at `(8 + i*18, 34)`, and the tick's disc-tag filter + one-item clamp.
- **The click and the placement**: a hit-slot click swaps the hand with that slot (`lookingAtSlot` on both forms, `swapItem` semantics with the capacity-one check); the floor form faces the look clockwise and the wall form the clicked face.
- `runtime::Family::DiscRack`, `DISC_RACK`/`WALL_DISC_RACK`, `DISC_RACK_SLOTS`/`DISC_RACK_MENU`/`DISC_RACK_DISCS`/`DISC_RACK_STATES`, `disc_rack_shape`, `wall_disc_rack_shape`, `disc_rack_access`, `disc_rack_slot`, `wall_disc_rack_slot`, `disc_rack_placement_facing` with 6 new runtime tests and 1 support test (58 in all).
- The recipe, the disc tag with the 22 vanilla discs, the pickaxe-free axe tag, the lang keys and the creative tab entry (the delivered creative tab lists `bibliocraft:disc_rack`).

### Deviations (recorded, not faked)

1. **The in-world disc renderer is not ported**: `DiscRackBER` is a client block-entity renderer a content package cannot carry. The slots are real; the discs are only visible in the menu.
2. **The GUI background texture is not carried**: the content menu screen lays out slots only, like every menu in this port.
3. **`waterlogged` is a declared state, not fluid logic**, as for every other family here.
4. **The floor form's support rule is not expressed**: upstream's `DiscRackBlock.canSurvive` requires a sturdy block below; the content template has no support rule, so a floor rack does not pop when its support is removed. The wall form uses the pin's wall pairing. Not asserted in game (the harness never removes the support), stated as a template-class limit.
5. **The slot filter and capacity are one tick late**: the pin's container has no per-slot filter or limit, so the tick hands a non-disc back and splits a stack to one item.
6. **No advancements** are carried, consistent with the port's other families.

### Red -> green, hosted

Red first, hosted, test-only tree: run **50169247595** (`ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04`) - `error[E0432]: unresolved imports super::DISC_RACK, super::DISC_RACK_DISCS, …` and `error[E0599]: no variant … DiscRack found for enum Family` (x2), `EXIT:101`.

Green took several hosted cycles, each finding one fact (the same tree was adopted finish-only, the previous session having stopped after its last run):

| run | what it taught | fix |
|---|---|---|
| 50171658767 | the floor rack placed `facing=west` where the test expected east: the placement rule is `getHorizontalDirection().getClockWise()`, not the template's opposite | `disc_rack_placement_facing` |
| 50194210577 | "no bibliocraft:disc_rack in the inventory" for the wall placement - the preceding clears took the racks | give one rack right before the wall placement |
| 50195980577 | ladder green; e2e failed placing the hanging lantern: the hanging lantern's ceiling stone sat on the line of sight to the wall support | clear the hanging lantern and its ceiling before the wall mount |
| 50264166881 | ladder green; e2e failed placing the wall disc rack: directly above the floor rack, `place` aimed at the rack below and opened its menu | move the wall test one block east (`DXW`) |
| 50266666610 | ladder green; e2e failed `select`ing the cat disc: the select ran before the give reached the client | wait 4 ticks between give and select |
| **50270211041** | first fully green run: ladder success (fmt `EXIT:0`, **58 tests**, clippy `EXIT:0`) and e2e success | - |
| **50274232621** | **accepted package run**: the author repo's stale README was replaced with the port tree's in one branch commit, then ladder success and e2e success again; the package is byte-identical to the 02:57 build (`2b93e3e8…`) and `verify-sdk-package` reads 1/1 | README parity |

The accepted run was dispatched manually (`gh workflow run test-pipeline.yml -f runner_label=ubuntu-24.04`) after the routed Sengi dispatch stayed queued with no runner (`50263897087`, watcher state=timeout on the 8h14m-queued `50196981782`); GitHub-hosted is the primary pipeline and the queue was under its limit when forced. Logs mirrored under `../_shared/evidence/github-actions-probes/bibliocraft/run-50274232621/` (default leg `e2e-human.log`, inverted legs `e2e-selftest.log`/`e2e-selftest-1.log`).

### In-game assertions (phase q, The End; accepted run 50274232621)

| assertion | value in the log |
|---|---|
| the floor rack places, facing the look clockwise | `disc rack placed: bibliocraft:disc_rack[facing=east,waterlogged=false]` |
| its menu opens with 9 slots | `disc rack menu slots: 9` |
| a music disc goes into slot 0 through the menu | `slot 0 (300) holds a music disc` |
| a shift-clicked disc stack is clamped to one | `after a shift-click of a disc, slot 1 holds 1` |
| a stone is refused by the tick | `slot 302 is empty again: the disc rack refused the stone` |
| a hit-point click lands in THAT slot | `the second disc landed in its hit slot: slot 8 holds minecraft:music_disc_mall, slot 0 still minecraft:music_disc_cat` |
| the wall form is the same item's side placement | `wall disc rack placed from a side click: bibliocraft:wall_disc_rack[facing=south,waterlogged=false]` |
| the wall form's menu is 9 slots from its facing side | `wall disc rack menu slots: 9` |
| a broken wall form drops the floor item | `{"block":"minecraft:air","drops":{"bibliocraft:disc_rack":1}}`, `the broken wall disc rack dropped its floor item` |
| both forms' 8 declared states bind | `8 x 2 disc rack states bound (facing x waterlogged)` |
| the delivered tags are the census | `disc rack tag entries in the delivered package: 1 reference(s), 22 music disc kinds` |
| the vanilla jukebox differential | `the jukebox differential: no menu, the disc in its record slot` |
| a broken rack spills its discs and drops itself | `discs before the break: 3`, `{"block":"minecraft:air","drops":{"bibliocraft:disc_rack":1,"minecraft:music_disc_13":1,"minecraft:music_disc_cat":1,"minecraft:music_disc_mall":1}}`, `discs in the break reply: 3` |
| inverted SELFTEST (this slice's assertion first) | `FAIL: SELFTEST: expected the disc rack slot 0 to hold minecraft:stone, found 'minecraft:music_disc_cat' (selftest, must fail) - the disc-rack assertion can fail (this exit 1 is the proof)` + `EXIT:1` |

The recipe, from `craft_check.py` in the same run: `disc rack -> {"count": 1, "item": "bibliocraft:disc_rack", "slot": 200}`. The default leg's `PASS` line names the disc rack fragment: "the disc racks open 9 slots and store discs per hit slot (a stack clamped to one, a stone refused), the wall form places from a side click and drops the floor item, a jukebox is their differential, a broken rack spills its discs".

### Coverage (this slice's family)

| family | state |
|---|---|
| disc rack (floor + wall form, block entity, menu, disc filter, capacity, hit-slot swap, placement, wall item, spill, tags, recipe) | tested: phase q (9-slot menu, disc stored, stack clamped, stone refused, hit slot 8, wall form placed and its 9-slot menu, wall break drops the floor item, 8 x 2 states bound, tags 1 ref / 22 discs, jukebox differential, break spills 3 and drops itself) and `craft_check.py` |
| the in-world disc renderer (`DiscRackBER`) | not ported - a client renderer a content package cannot carry (deviation 1) |
| the floor form's support rule (`canSurvive` below) | not expressible in the content schema (deviation 4) |
| seat entity / riding | `blocked(start_riding_target Target::General)` - unchanged (same pin; 0 surface.json matches) |
| the bookcase's enchanting filled count | `blocked(count_bookshelves)` - unchanged (same pin; 0 surface.json matches) |
| the table's click-swap and cloth tint | not ported - unchanged (slice 6) |
| the remaining furniture (clocks, labels, typewriters, printing tables, dinner plates, sword pedestals, armour stands, big books, shelf backs) | not ported (later slices) |

### Upstream defects fixed

**None found.** Checked: the recipe's tags (`c:rods/wooden`, `minecraft:wooden_slabs`) exist in this registry; both loot tables drop the floor item the wall block's `asItem` returns; the disc tag names the vanilla disc tag the package ships with 22 kinds; the hit-slot maths agrees with the click in game (slot 8 read back for the mall disc); the placement facing agrees with the state in game (east after a north look).

### Verification (0.2.14)

| check | result |
|---|---|
| `cargo test` (hosted, run 50274232621) | **58 passed, 0 failed** |
| `cargo clippy --all-targets -- -D warnings` (hosted) | `EXIT:0`, 0 warnings |
| `cargo fmt --check` (hosted) | `EXIT:0` |
| package build x2 (`hmod-package-50274232621`) | `BUILD_CMP=identical`, **2,212,654 B**, sha256 `2b93e3e8b867715e6596e48b7c6c476f1793d84155d3cfaec41f76943768b6a1`, version inside 0.2.14, deployed by `gh-slice.sh mirror` |
| `cargo horizon-mod check bibliocraft.hmod` (hosted) | `CHECK_EXIT=0` |
| `cargo horizon-mod fits bibliocraft.hmod --build 7ec3f5b` (hosted) | `FITS_EXIT=0` (`7ec3f5b  made for`) |
| `verify-sdk-package.py bibliocraft` | 1/1 |
| `check-slice.py bibliocraft --strict` | ok |
| `check-e2e-logs.py bibliocraft --strict` | 26/26 |
| `check-skills.py --notes ports/bibliocraft --strict` | PASS |
| `check-skills.py --vision …` / `--ci …` | PASS |

Visual: screenshots read-open 1 frame(s), sha256 416f8e77f97bc173094f780617ef564a11f9952fcf75e56711a037b0102f8ff1, verdict recorded (a valid non-blank 1280x720 render of the disc-rack area after the break: the chat log of the break sequence and two music-disc item entities on the ground are visible; this model makes no pixel-level claim; the other frames of the same run are hashed in shots-50274232621/shots-manifest.txt), PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend ran a job (sengi run 50263897087 queued with no runner and was cancelled; the 8h14m-queued 50196981782 timed out)

### Changelog (0.2.14)

> 0.2.14 - slice 14: the disc racks. A 9-slot, disc-only rack in a floor and a wall form
> sharing one item, whose hit slots swap with the hand, whose menu opens by a click and
> whose discs spill when it breaks. What changed since 0.2.13 for api 0.2: runtime gained
> Family::DiscRack, the two block ids, DISC_RACK_SLOTS/MENU/DISCS/STATES, both shapes, the
> access rules, both hit-slot maps and the clockwise placement rule with tests (58 tests);
> support gained the `disc_rack` block entity over both forms, its 9-slot container and
> Part (the tick's disc filter and one-item clamp, the 9 x 1 screen, the hit-slot click
> swap and the form/facing placement); the package gained both blocks (the floor naming
> the wall block, the wall item-less), their blockstates, two models, one texture, the
> recipe, two loot tables, the disc tag, the lang and the menu plus the creative tab entry.
> Proven hosted: ladder green, the 9-slot menu, discs stored per hit slot, a stack
> clamped, a stone refused, the wall form placed from a side click with its 9 slots and
> its break dropping the floor item, 8 x 2 states bound, tags 1/22, a jukebox differential,
> a broken rack spilling 3 discs beside its own drop, SELFTEST inverted naming the
> observed slot. Still open: the seat entity (blocked(start_riding_target)), the
> enchanting filled count (blocked(count_bookshelves)), the table's click-swap and cloth
> tint, and the remaining furniture families.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- Family: the **dinner plate family** (gap row "the other furniture (…, dinner plates, …)") -
  upstream `BCBlocks.DINNER_PLATE` is one `DinnerPlateBlock extends BCEntityBlock` over a
  1-slot `DinnerPlateBlockEntity` whose `isValid` is "the stack has a `FOOD` component", with a
  declared `progress` 0..3 state: a food click fills the plate, further clicks advance the
  progress and eat it, and at 3 the food is consumed and the plate empties.
- Tier fit: ledger tier `machines` - a block entity and a filter; the progress state is
  readable with `ctl block`, so the family needs no menu.
- Concrete assertion: give and place `bibliocraft:dinner_plate`, right-click it with
  `minecraft:cooked_beef` in hand and assert the plate's block entity holds 1 cooked beef
  (read through the port's container readout), assert `bibliocraft:oak_bookcase` is refused and
  the plate stays empty, click the full plate three times and assert `progress` reads
  1, 2, then 0 with the player's food level risen and the slot empty, break it holding a
  food item and assert the food drops; the differential is a vanilla composter
  (no progress property of this shape); inverted under `SELFTEST=1`.
- Also re-check both blocked verdicts at the next pin: `blocked(start_riding_target
  Target::General)` (seat mount) and `blocked(count_bookshelves)` (enchanting filled count).


## Slice 15 (0.2.15, 2026-12-18) - the dinner plate

Gate (evidence `../_shared/evidence/bibliocraft-topup/gate15.log`): the scoped row is this file's own
tail `## Next slice` (the dinner plate), quoted:

> - Family: the **dinner plate family** (gap row "the other furniture (…, dinner plates, …)") -
>   upstream `BCBlocks.DINNER_PLATE` is one `DinnerPlateBlock extends BCEntityBlock` over a
>   1-slot `DinnerPlateBlockEntity` whose `isValid` is "the stack has a `FOOD` component", with a
>   declared `progress` 0..3 state: a food click fills the plate, further clicks advance the
>   progress and eat it, and at 3 the food is consumed and the plate empties.

Licence gate: `bibliocraft: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`bibliocraft: registry -> OURS on main (status=ported): publish an Update, never an Add` (exit 0);
`precheck-mod.py bibliocraft` exits 3 (`already ported - not a new dispatch`, a continuation
slice). Manifest re-measured before the slice: 0.2.14 at `7ec3f5b`, delivered package 2,212,654 B
sha256 `2b93e3e8b867715e6596e48b7c6c476f1793d84155d3cfaec41f76943768b6a1`. Merge state (`gh api` on
the registry entry + `gh pr list`): `main` heads **0.2.14** and **no bibliocraft PR is open**, so
**0.2.15 is unused**. Both blocked verdicts stand short-quoted (pin unchanged `7ec3f5b`):
`blocked(start_riding_target Target::General)` and `blocked(count_bookshelves)`.

### The exact census (pack jar `bibliocraft-1.21.1-1.6.5.jar`; tag `26.1.2-1.7.1`)

| category | carried |
|---|---|
| blockstates | 1 (one variant: the shape is fixed) |
| item definitions | 1 |
| block models | 1 (the plate's 15-element model; it references vanilla `quartz_block_bottom`) |
| recipes | 1 (`SSS` smooth quartz slabs) |
| loot tables | 1 (self-drop) |
| advancements | 1 (not carried - this port's rule) |
| tags | `minecraft:mineable/pickaxe` |
| textures | 0 (vanilla quartz only) |

`BCBlocks.java:125` registers it as one `DeferredBlock` (`basicBlock("dinner_plate",
DinnerPlateBlock::new, () -> BlockBehaviour.Properties.ofFullCopy(Blocks.SMOOTH_QUARTZ).noOcclusion())`),
`BCBlockEntities.java:38` one `DINNER_PLATE` type, `BCItems.java:89` one block item.

### Upstream read (tag `26.1.2-1.7.1`, behaviour only)

| area | file | extracted |
|---|---|---|
| block | `BCBlocks.java:125` | smooth quartz copy + `noOcclusion` |
| states | `DinnerPlateBlock.java:38,58,104-107` | `PROGRESS` integer 0..3 beside the inherited `waterlogged`; default `progress=0, waterlogged=false` |
| shape | `DinnerPlateBlock.java:39-54,61-64` | one fixed 15-box shape for every state |
| survival | `DinnerPlateBlock.java:109-119` | needs a sturdy face below (`SupportType.CENTER`); `updateShape` turns to air without it |
| use | `DinnerPlateBlock.java:72-101` | a food click on an empty plate stores one and sets progress 0; any click on a filled plate advances progress and plays the eat effects; at progress 3 it eats the stored stack (`finishUsingItem`), empties the slot and resets to 0; SUCCESS, else PASS |
| entity | `DinnerPlateBlockEntity.java:11-19` | one slot, `isValid` = the stack has a `FOOD` component |
| renderer | `DinnerPlateBER.java` | draws the stored item in world (client side) |
| tab | `BCCreativeTabs.java:75` | between the desk bell and the disc rack |

### What shipped (0.2.15)

- **The dinner plate block**: the `minecraft:smooth_quartz` template (literal - upstream copies
  it), the declared `progress` enum `0..3` and `waterlogged` booleans (8 states), the fixed 15-box
  shape as outline *and* collision, `occludes: false`, hardness 0.8 / resistance 0.8 /
  `requires_tool` (quartz), stone sounds, upstream's MIT model, its blockstate and item
  definition, the recipe, the self-drop loot, the lang key, the pickaxe tag and the creative-tab
  entry.
- **The `dinner_plate` block entity and Part**: one type, a one-slot food-only container on every
  face (no menu - the click is the interface), and the tick that sizes it and hands back a
  non-food (upstream's `isValid`), keeping a whole stack (upstream's capacity is the item's own
  maximum).
- **The click** (`right_click_block`): food fills an empty plate, any click on a filled one bites
  it, and the third bite eats the stored stack - its `minecraft:food` nutrition and saturation
  reach the player (`FoodData.eat`) - and empties the plate, progress back to 0.
- `runtime::Family::DinnerPlate` (the exact-id match, like the cookie jar), `DINNER_PLATE`,
  `DINNER_PLATE_SLOTS`, `DINNER_PLATE_PROGRESS_MAX`, `dinner_plate_shape`, `DinnerPlateUse`,
  `dinner_plate_use` and `dinner_plate_bite` carry the rules with 4 new runtime tests and 1
  support test (63 in all).

### Deviations (recorded, not faked)

1. **The in-world plate renderer (`DinnerPlateBER`) is not ported**: a client block-entity
   renderer a content package cannot carry. The slot is real; the food is only visible by its
   readout.
2. **`waterlogged` is a declared state, not fluid logic**, as for every other family here.
3. **The slot filter is one tick late**: upstream's `isValid` refuses a non-food at insert; the
   pin's container has no slot filter, so the tick hands it back.
4. **The consumable's effects, sound and particles are not applied**: the port feeds the
   nutrition and saturation the `minecraft:food` component names (`FoodData.eat`), not
   `Consumable.onConsume`'s status effects or the eat sound/particles.
5. **The support rule (`canSurvive`/`updateShape`) is not expressible** in the content template:
   the plate does not pop when its support is removed.
6. **No advancements** are carried, consistent with the port's other families.
7. **`map_color` is the template's** (smooth quartz's own, which is upstream's copy).

### Red -> green, hosted

Red first, hosted, test-only tree: run **50284987744** (`ROUTE_DECISION backend=groundbox
kind=full runner_label=groundbox-2vcpu-ubuntu-2404`) - fmt `EXIT:0`; unit failed to compile:
`error[E0432]` for `DINNER_PLATE, DINNER_PLATE_SLOTS, DinnerPlateUse, dinner_plate_bite,
dinner_plate_shape, dinner_plate_use` and `error[E0599]` for `Family::DinnerPlate` (x2),
`EXIT:101`; baseline 58 intact. An earlier red (50284014228) was a `cargo fmt` reflow of the new
import, fixed before the real red was observed.

Green: run **50291962008** (`ROUTE_DECISION backend=groundbox kind=full
runner_label=groundbox-2vcpu-ubuntu-2404`): fmt `EXIT:0`, clippy `EXIT:0`, **63 tests**; e2e
default `PASS` + `EXIT:0`; inverted `SELFTEST=1`:
`FAIL: SELFTEST: expected the dinner plate to read progress=3, found 'bibliocraft:dinner_plate[progress=0,waterlogged=false]' (selftest, must fail) - the dinner-plate assertion can fail (this exit 1 is the proof)`
+ `EXIT:1`. One earlier green attempt (50289599580) had the ladder green and the e2e failing on
the plate's fixture: it sat at x=34, outside the End platform (x -2..32), so `ctl place` found no
solid neighbour; the fixture moved to x=20. Logs mirrored under
`../_shared/evidence/github-actions-probes/bibliocraft/run-50291962008/` and copied to
`../_shared/evidence/bibliocraft/e2e-50291962008.log` / `e2e-selftest-50291962008.log`.

### In-game assertions (phase r, The End; accepted run 50291962008)

| assertion | value in the log |
|---|---|
| the plate places and reads empty at progress 0 | `dinner plate placed: bibliocraft:dinner_plate[progress=0,waterlogged=false]` |
| its block is in the pickaxe tag in game | `TAG_DINNER_PLATE_PICKAXE` message heard |
| a bookcase click is refused and the plate stays empty | `the dinner plate refused the bookcase and stayed empty` (the bookcase placed above, then cleared) |
| a beef click stores one cooked beef | `the plate holds minecraft:cooked_beef after the beef click` |
| three bites read progress 1, 2, then 0 | `after a bite, progress=1`, `=2`, `=0` |
| the player's food rose and the slot emptied | before `13`, after `20`; the plate is empty after the third bite |
| a broken plate drops itself and its stored beef | `{"block":"minecraft:air","drops":{"bibliocraft:dinner_plate":1,"minecraft:cooked_beef":1}}` |
| 8 declared states bind | `8/8 dinner plate states bound (progress x waterlogged)` |
| the composter differential has no progress property | `minecraft:composter[level=0]`; `composter[progress=1]` refused |
| inverted SELFTEST (this slice's assertion first) | the `FAIL:` line above + `EXIT:1` |

The recipe, from `craft_check.py` in the same run:
`dinner plate -> {"count": 1, "item": "bibliocraft:dinner_plate", "slot": 200}`.

### Coverage (this slice's family)

| family | state |
|---|---|
| dinner plate (block, BE, food filter, progress, fill/bite/eat, spill, tags, recipe) | tested: phase r (place + progress readback, pickaxe tag live, bookcase refused, beef stored, 3 bites reading 1/2/0 with the player fed and the slot emptied, break dropping itself + its beef, 8 states bound, composter differential) and `craft_check.py` |
| the in-world dinner renderer (`DinnerPlateBER`) | not ported - a client renderer a content package cannot carry (deviation 1) |
| the support rule (`canSurvive` below) | not expressible in the content schema (deviation 5) |
| seat entity / riding | `blocked(start_riding_target Target::General)` - unchanged (same pin) |
| the bookcase's enchanting filled count | `blocked(count_bookshelves)` - unchanged (same pin) |
| the table's click-swap and cloth tint | not ported - unchanged (slice 6) |
| the remaining furniture (clocks, labels, typewriters, printing tables, sword pedestals, armour stands, big books, shelf backs) | not ported (later slices) |

### Upstream defects fixed

**None found.** Checked: the recipe names a vanilla slab the registry has; the model references
only vanilla quartz textures; the loot table drops the block itself; the `progress` bites agree
with the in-game readback; and the capacity (the item's maximum, not one) is upstream's own
`BCBlockEntity` default, kept rather than "fixed".

### Verification (0.2.15)

| check | result |
|---|---|
| `cargo test` (hosted, run 50291962008) | **63 passed, 0 failed** (58 before + 4 runtime + 1 support) |
| `cargo clippy --all-targets -- -D warnings` (hosted) | `EXIT:0`, 0 warnings |
| `cargo fmt --check` (hosted) | `EXIT:0` |
| package build x2 (`hmod-package-50291962008`) | `BUILD_CMP=identical`, **2,219,982 B**, sha256 `bc9949850cad9323cbf272918ae3d8b948a1cc52ffcee59dad8d25ee58bb19a1`, version inside 0.2.15, deployed by `gh-slice.sh mirror` |
| `cargo horizon-mod check` / `fits --build 7ec3f5b` (hosted) | `CHECK_EXIT=0` (`bibliocraft 0.2.15 (native-mod, …7ec3f5b…/e59da90…, for 26.3)`) / `FITS_EXIT=0` (`7ec3f5b  made for`) |
| `verify-sdk-package.py bibliocraft` | 1/1 |
| `check-slice.py bibliocraft --strict` | ok |
| `check-e2e-logs.py bibliocraft --strict` | ok |
| `check-skills.py --notes ports/bibliocraft --strict` | PASS |
| `check-skills.py --vision …` / `--ci …` | PASS |

Visual: screenshots read-open 1 frame(s), sha256 a89f16a8dc1218a96fa6389d522c5672ab2a169fbaf81ccff459b606e6b7abb4, verdict recorded (a valid non-blank 1280x720 render of the dinner-plate area after the break: the chat log of the break sequence and the cooked-beef item entity on the ground are visible; this model makes no pixel-level claim; the other 11 frames of the same run are hashed in shots-50291962008/shots-manifest.txt), PNGs deleted

CI: backend=groundbox (ROUTE_DECISION backend=groundbox kind=full runner_label=groundbox-2vcpu-ubuntu-2404); single backend: no other backend ran a job (the red runs and the failed green attempt also ran Groundbox)

### Changelog (0.2.15)

> 0.2.15 - slice 15: the dinner plate. A one-slot plate that takes any food from a click, bites it
> on further clicks and feeds the player when the third bite empties it, with its `progress` state
> (0..3) readable from the block. What changed since 0.2.14 for api 0.2: runtime gained
> Family::DinnerPlate, DINNER_PLATE, DINNER_PLATE_SLOTS, DINNER_PLATE_PROGRESS_MAX, the shape,
> DinnerPlateUse and the use/bite rules with tests (63 tests); support gained the `dinner_plate`
> block entity, its one-slot food-filtered container and Part, the click, and a shared filtered
> tick parameterised by its acceptance rule and slot limit; the package gained the block and its
> item (blockstate, model, declaration with the declared `progress`, recipe, loot, lang, the
> pickaxe tag) and the creative-tab entry. Proven hosted: ladder green, a beef click stored, three
> bites read 1/2/0, the player fed and the slot emptied, a bookcase refused, 8 states bound, a
> broken plate dropping itself and its beef, a composter differential, SELFTEST inverted naming
> the observed progress. Still open: the seat entity (blocked(start_riding_target)), the
> enchanting filled count (blocked(count_bookshelves)), the table's click-swap and cloth tint, and
> the remaining furniture families.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- Family: the **sword pedestal family** (gap row "the other furniture (…, sword pedestals, …)") -
  upstream `BCBlocks.SWORD_PEDESTAL` is one block over a one-slot block entity holding a sword,
  the machines-tier click-and-store pattern this slice's Part proves, with its own in-world
  renderer (not carryable).
- Tier fit: ledger tier `machines` - a block entity, a filter and a click; no menu if upstream
  has none (to be re-read at the tag).
- Concrete assertion: give and place `bibliocraft:oak_sword_pedestal`, click it holding
  `minecraft:diamond_sword` and assert `ctl container` reads one diamond sword, click it again
  with an empty hand and assert the sword is back in the inventory and the slot empty, assert a
  stone click is refused, break it and assert the sword drops; the differential is a vanilla
  item frame (it stores a displayed item but takes any item, not swords only); inverted under
  `SELFTEST=1`.
- Also re-check both blocked verdicts at the next pin: `blocked(start_riding_target
  Target::General)` (seat mount) and `blocked(count_bookshelves)` (enchanting filled count).

## Slice 16 (0.2.16, 2026-12-18) - the sword pedestal

Gate (evidence `../_shared/evidence/bibliocraft-topup/gate16.log`): the scoped row is this file's
own tail `## Next slice` (the sword pedestal), quoted:

> - Family: the **sword pedestal family** (gap row "the other furniture (…, sword pedestals, …)") -
>   upstream `BCBlocks.SWORD_PEDESTAL` is one block over a one-slot block entity holding a sword,
>   the machines-tier click-and-store pattern this slice's Part proves, with its own in-world
>   renderer (not carryable).
> - Concrete assertion: give and place `bibliocraft:oak_sword_pedestal`, click it holding
>   `minecraft:diamond_sword` and assert `ctl container` reads one diamond sword, click it again
>   with an empty hand and assert the sword is back in the inventory and the slot empty, assert a
>   stone click is refused, break it and assert the sword drops; the differential is a vanilla
>   item frame (it stores a displayed item but takes any item, not swords only); inverted under
>   `SELFTEST=1`.

The brief's id `bibliocraft:oak_sword_pedestal` is not the artefact's: the jar has **one**
un-prefixed `bibliocraft:sword_pedestal` (`BCBlocks.SWORD_PEDESTAL` is a plain `DeferredBlock`),
so this slice carries that id and the assertion uses it. Licence gate: `bibliocraft: MIT
status=ported -> dispatchable` (exit 0). Dispatch gate: `bibliocraft: registry -> OURS on main
(status=ported): publish an Update, never an Add` (exit 0); `precheck-mod.py bibliocraft` exits 3
(`already ported - not a new dispatch`, a continuation slice). Manifest re-measured before the
slice: 0.2.15 at `7ec3f5b`, delivered package 2,219,982 B sha256
`bc9949850cad9323cbf272918ae3d8b948a1cc52ffcee59dad8d25ee58bb19a1`. Merge state (`gh pr list` +
`gh api` on the registry entry, 2026-12-18): `main` heads **0.2.14** and PR **#2915** (`Update
bibliocraft 0.2.15`) is **OPEN** (mergedAt null) - the only open bibliocraft PR - so **0.2.16 is
unused**. Both blocked verdicts stand short-quoted (pin unchanged `7ec3f5b`):
`blocked(start_riding_target Target::General)` and `blocked(count_bookshelves)`.

### The exact census (pack jar `bibliocraft-1.21.1-1.6.5.jar`; tag `26.1.2-1.7.1`)

| category | carried |
|---|---|
| blockstates | 1 (`facing` variants; `waterlogged` falls through) |
| item definitions | 1 |
| block models | 1 (the plinth model; the 26.x item definition points at it) |
| block textures | 3 (upstream MIT `sword_pedestal_{base,side,overlay}`) |
| recipes | 16 (one per wool colour: ` S / SWS`, each producing the same block with that colour's `dyed_color`) |
| loot tables | 1 (self-drop; the jar's copies the block entity's `dyed_color` back) |
| advancements | 16 (not carried - this port's rule) |
| tags | `bibliocraft:sword_pedestal_swords` (item: `#minecraft:swords`) and `minecraft:mineable/pickaxe` |

40 jar entries in all: 3 textures + 2 item/block models + 1 blockstate + 16 recipes + 1 tag + 1
loot table + 16 advancements.

### Upstream read (tag `26.1.2-1.7.1`, behaviour only)

| area | file | extracted |
|---|---|---|
| registration | `BCBlocks.java:134`, `BCBlockEntities.java:48`, `BCItems.java:97`, `BCTags.java:84` | one block (`ofFullCopy(Blocks.SMOOTH_STONE).noOcclusion()`), one BE type, one block item with a `dyed_color` default, one sword tag |
| states | `BCFacingBlock`/`BCWaterloggedBlock` | `facing` (default north) + `waterlogged`; the look's opposite on placement |
| shape | `SwordPedestalBlock.java:30-43` | Z_SHAPE = four stepped boxes; X_SHAPE = the same rotated a quarter; `getShape` reads the facing's **axis** |
| hit | `SwordPedestalBlock.java:47` | `lookingAtSlot` is always 0 (one slot) |
| access | `SwordPedestalBlock.java:52` | `canAccessFromDirection` is `direction != DOWN` |
| use | `BCFacingInteractibleBlock.useItemOn` | an accessible face swaps the hand with the slot (`BCUtil.swapItem`, capacity-checked); a refused swap falls to the block's use |
| block entity | `SwordPedestalBlockEntity.java:37,71` | `super(…, 1, 1, …)`: one slot, capacity 1; `isValid` = `BCTags.Items.SWORD_PEDESTAL_SWORDS` |
| comparator | `SwordPedestalBlock.java:72-79` | `hasAnalogOutputSignal` true; the answer is `isEmpty(0) ? 0 : 15` |
| mending tick | `SwordPedestalBlockEntity.java:31-59,107-115` | every 20 ticks a damaged sword with a repair-with-XP enchantment mends from XP orbs within 2 blocks |
| colour | `SwordPedestalBlockEntity.java:61-98` | the `dyed_color` component is saved, applied from the item and collected back |
| support | `SwordPedestalBlock.java:82-91` | `canSurvive` needs a sturdy face below; `updateShape` pops it without one |
| renderer | `client/ber/SwordPedestalBER.java` | draws the stored sword in world (client side) |

### What shipped (0.2.16)

- **The sword pedestal block**: the `minecraft:white_glazed_terracotta` template (`facing` +
  `waterlogged`, upstream's `BCFacingBlock`/`BCWaterloggedBlock` state set), the declared
  `waterlogged` boolean (8 states), the `facing` shape table (the four plinth boxes, axis-turned,
  as outline *and* collision), `occludes: false`, smooth stone's own properties carried
  explicitly (hardness 1.5, resistance 6.0, `requires_tool`, stone sounds), upstream's MIT model
  and three textures, its blockstate, item definition and the block item.
- **The 16 colour recipes**, carried unchanged: each wool colour is the same ` S / SWS` shape
  naming its wool, its result carrying that colour's `dyed_color` (green's is the default and
  reads the same value).
- **The `sword_pedestal` block entity and Part**: one type, a one-slot sword-only container on
  every face (no menu - the click is the interface), the tick enforcing the sword tag and
  capacity one and noting the comparator answer, and the Part answering `has_analog_output` /
  `analog_output` from that cache.
- **The click** (`right_click_block`): any face but the bottom swaps the hand with the slot
  (filtered, capacity-one); a refused swap leaves the click to the game.
- `runtime::Family::SwordPedestal` (the exact-id match), `SWORD_PEDESTAL`,
  `SWORD_PEDESTAL_SLOTS`, `SWORD_PEDESTAL_SWORDS`, `sword_pedestal_shape`,
  `sword_pedestal_access` and `sword_pedestal_signal` carry the rules with 3 new runtime tests
  (66 in all); the shared `one_slot_container` is the dinner plate's and the pedestal's.
- The sword tag, the pickaxe tag, the lang key and the creative-tab entry.

### Deviations (recorded, not faked)

1. **The in-world sword renderer (`SwordPedestalBER`) is not ported**: a client block-entity
   renderer a content package cannot carry. The slot is real; the sword is only visible by its
   readout.
2. **`waterlogged` is a declared state, not fluid logic**, as for every other family here.
3. **The slot filter and capacity are one tick late**: the pin's container has no per-slot
   filter or limit, so the tick hands a non-sword back and splits a stack to one item.
4. **The dyed colour is not carried beyond the recipes**: the 16 recipes are carried (each names
   its colour on the result), but the item's default `dyed_color` component cannot be declared -
   the content admission knows only the component types a vanilla item carries, and none carries
   `minecraft:dyed_color` at this pin (measured refusal: `bibliocraft:sword_pedestal:
   minecraft:dyed_color is not a known component type`) - and the block entity's colour, the
   model tint (`SwordPedestalTintSource`, client-side) and the loot table's `copy_components` are
   not carried either. Nothing in the port renders or reads the colour.
5. **The mending tick is not ported**: a stored stack's repair-with-XP enchantment effects are
   not readable from a block entity tick at this pin (the orb query and the item's own
   `xp_repair_ratio` hook exist, the stored stack's effect data does not).
6. **The support rule (`canSurvive`/`updateShape`) is not expressible** in the content template:
   the pedestal does not pop when its support is removed.
7. **No advancements** are carried, consistent with the port's other families.
8. **`map_color` is the template's**.
9. **The item frame differential became a barrel in game**: `ctl entities` lists mobs, dropped
   items and experience orbs only, so an item frame has no addressable entity id for
   `interact-entity`; a vanilla barrel is the container that keeps the same stone the pedestal
   refuses.

### Red -> green, hosted

Red first, hosted, test-only tree: run **50304438689** (`ROUTE_DECISION backend=github kind=full
override=--backend (route said sengi)`; the auto-routed Sengi run **50301896590** was cancelled
after 20 min queued with no runner, the same starvation slice 14 recorded) - fmt `EXIT:0`; unit
failed to compile: `error[E0432]: unresolved imports super::SWORD_PEDESTAL,
super::SWORD_PEDESTAL_SLOTS` and `super::sword_pedestal_access, super::sword_pedestal_shape,
super::sword_pedestal_signal`, `error[E0599]: no variant ... named 'SwordPedestal' found for enum
'Family'` (x2), `EXIT:101`; baseline 63 intact; e2e skipped by the `needs: ladder` gate.

Green: run **50308727414** (branch `361a864`: the final tree re-prepared and the port's README committed to the branch for package parity; routed to GitHub after the auto-routed sengi run stayed queued with no runner). Its first attempt was ladder-green but e2e-red at a pre-existing lantern placement (`cannot place bibliocraft:red_fancy_gold_lantern at 30,81,22` - the same flake runs 49979461511 and 50195980577 recorded); the failed e2e job was re-run once on the same run id (the slice-12 precedent) and the run then succeeded: ladder `EXIT:0` (fmt, **66 tests**, clippy `-D warnings`), package build x2 `BUILD_CMP=identical` (`hmod-package-50308727414`), `CHECK_EXIT=0`, `FITS_EXIT=0`, e2e default `PASS` + `EXIT:0`, inverted `SELFTEST=1` `EXIT:1` naming the sword-pedestal slot. Logs mirrored under `../_shared/evidence/github-actions-probes/bibliocraft/run-50308727414/` and copied to `../_shared/evidence/bibliocraft/e2e-50308727414.log` / `e2e-selftest-50308727414.log`.

### In-game assertions (phase s, The End; accepted run 50308727414)

| assertion | value in the log |
|---|---|
| the pedestal places facing the player | `sword pedestal placed: bibliocraft:sword_pedestal[facing=south,waterlogged=false]` |
| a diamond sword goes in by click | `the pedestal holds 'minecraft:diamond_sword' after the sword click` |
| the comparator wire answers 15 with it | `wire power with a sword in the pedestal: 15` |
| the empty hand takes it back | `the empty-hand click returned the sword and emptied the slot` |
| the comparator wire answers 0 after | `wire power after the sword was taken back: 0` |
| a stone is refused | `the stone click is refused: the slot stays empty and the stone stays in hand` |
| the barrel differential keeps the same stone | `the barrel differential keeps the stone the pedestal refuses` |
| a broken pedestal drops itself and its sword | `{"block":"minecraft:air","drops":{"bibliocraft:sword_pedestal":1,"minecraft:diamond_sword":1}}`, `the broken sword pedestal dropped itself and its sword` |
| 8 declared states bind | `8/8 sword pedestal states bound (facing x waterlogged)` |
| the red recipe crafts | `sword pedestal -> {"components": "{\"minecraft:dyed_color\":-5231066}", "count": 1, "item": "bibliocraft:sword_pedestal", "slot": 200}` (`craft_check.py`) |
| inverted SELFTEST (this slice's assertion first) | `FAIL: SELFTEST: expected the sword pedestal slot 0 to hold minecraft:stone, found '' (selftest, must fail) - the sword-pedestal assertion can fail (this exit 1 is the proof)` + `EXIT:1` |

The pickaxe-tag check (`TAG_SWORD_PEDESTAL_PICKAXE`) passed in the harness; the mirrored log
records no chat line for it, so the table does not quote one.

### Coverage (this slice's family)

| sword pedestal (block, BE, sword filter, capacity, click swap, comparator, spill, states, tags, 16 colour recipes) | tested: the pedestal phase (place, a diamond sword stored and read back, the comparator wire 15 with it and 0 empty, the empty hand taking it back, a stone refused, 8 states bound, the pickaxe tag live, a barrel differential, the break dropping itself and its sword) and `craft_check.py` |
| the dyed colour (the BE colour, the model tint, the loot's copy) | not ported - the tint is client-side and the BE colour is not carried (deviation 4) |
| the XP-mending tick of a stored enchanted sword | not ported - the stored stack's repair-with-XP effect data is not readable from a BE tick at this pin (deviation 5) |
| the support rule (`canSurvive` below) | not expressible in the content schema (deviation 6) |
| seat entity / riding | `blocked(start_riding_target Target::General)` - unchanged (same pin) |
| the bookcase's enchanting filled count | `blocked(count_bookshelves)` - unchanged (same pin) |
| the table's click-swap and cloth tint | not ported - unchanged (slice 6) |
| the remaining furniture (clocks, labels, typewriters, printing tables, armour stands, big books, shelf backs) | not ported (later slices) |

### Upstream defects fixed

**None found.** Checked: the sword tag references vanilla's `minecraft:swords` (present in 26.3,
`minecraft:diamond_sword` in it), the 16 recipes name vanilla wool and smooth stone slabs, the
model references only the three carried textures, the access and hit rules agree with the clicks
in game (a stone refused, a sword swapped), and the green recipe's explicit default component
(the 1.21.1 jar omitted it, because it was the default) is datagen's form of the same value, not
a contradiction.

### Verification (0.2.16)

| check | result |
|---|---|
| `cargo test` (hosted, run 50308727414) | **66 passed, 0 failed** (63 before + 3 sword-pedestal rules) |
| `cargo clippy --all-targets -- -D warnings` (hosted) | `EXIT:0`, 0 warnings |
| `cargo fmt --check` (hosted) | `EXIT:0` |
| package x2 (`hmod-package-50308727414`) | `BUILD_CMP=identical`, **2,233,483 B**, sha256 `47a6be61ff696734791b12f1c31937fe6f06bbed9ed9bbe213686d768009501c`, version inside 0.2.16, deployed by `gh-slice.sh mirror` |
| `cargo horizon-mod check` / `fits --build 7ec3f5b` (hosted) | `CHECK_EXIT=0` / `FITS_EXIT=0` |
| `verify-sdk-package.py bibliocraft` | **1/1** |
| `check-slice.py bibliocraft --strict` | ok |
| `check-e2e-logs.py bibliocraft --strict` | 30/30 |
| `check-skills.py --notes ports/bibliocraft --strict` | PASS |
| `check-skills.py --vision …` / `--ci …` | PASS |

Visual: screenshots read-open 1 frame(s), sha256 f75752e19733d906029c84195842f5efa821a5585d7d9cf802b58cd60082109c, verdict recorded (a valid non-blank 1280x720 render after the sword-pedestal phase: the chat log of the sword's give, the break sequence and the teleports, consistent with the parsed assertions; no floating stored sword is drawn, consistent with the unported renderer; no pixel-level claim; the other 12 frames are hashed in shots-50308727414/shots-manifest.txt), PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full); single backend: no other backend ran a job (the auto-routed sengi run 50301896590 queued 20 min with no runner and was cancelled; github ran the red 50304438689 and the accepted run 50308727414)

### Changelog (0.2.16)

> 0.2.16 - slice 16: the sword pedestal. A one-slot sword-only pedestal whose click swaps the
> hand with the slot from any face but the bottom, whose comparator answers 15 while it holds a
> sword and 0 empty, and which spills its sword and drops itself when broken. What changed since
> 0.2.15 for api 0.2: runtime gained Family::SwordPedestal (the exact-id match), SWORD_PEDESTAL,
> SWORD_PEDESTAL_SLOTS, SWORD_PEDESTAL_SWORDS, the axis shape, the access rule and the comparator
> rule with tests (66 tests); the shared one_slot_container is the dinner plate's and the
> pedestal's; support gained the `sword_pedestal` block entity, its one-slot sword-filtered
> container and Part, the comparator cache answer and the click swap; the package gained the
> block and its item (blockstate, model, three textures, declaration, 16 colour recipes, loot,
> the sword tag, the pickaxe tag, lang) and the creative tab entry. Proven hosted: ladder green,
> a diamond sword stored and read back, the wire 15 then 0, the empty hand returning it, a stone
> refused while a barrel keeps it, 8 states bound, the break dropping itself and its sword,
> SELFTEST inverted naming the observed slot. Still open: the seat entity
> (blocked(start_riding_target)), the enchanting filled count (blocked(count_bookshelves)), the
> table's click-swap and cloth tint, the pedestal's mending tick and its colour tint, and the
> remaining furniture families.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- Family: the **fancy clock family** (gap row "the other furniture (clocks, …)") - upstream
  `BCBlocks.FANCY_CLOCK`/`WALL_FANCY_CLOCK`/`GRANDFATHER_CLOCK` are `AbstractClockBlock` forms
  over one `ClockBlockEntity` that tracks the world time and drives its hands (the next
  machines-tier readout family after the pedestal).
- Tier fit: ledger tier `machines` - a block entity, a facing, and a readout that follows the
  world time; the same Part/container machinery, no menu unless the census finds one.
- Concrete assertion: give and place `bibliocraft:oak_fancy_clock`, run `time set 6000`, wait a
  tick and assert the clock's readout (the BE's time field through the port's readout) equals
  6000 and its hands' state changed from the midnight reading; the wall form places from a side
  click; the differential is a vanilla clock item (no block to place); inverted under
  `SELFTEST=1`.
- Also re-check both blocked verdicts at the next pin: `blocked(start_riding_target
  Target::General)` (seat mount) and `blocked(count_bookshelves)` (enchanting filled count).

## Slice 17 (0.2.17, 2026-12-19) - the clock family

Gate (evidence `../_shared/evidence/bibliocraft-topup/gate17-blocked-recheck.log` and the gate
commands below): `licence-gate.py bibliocraft` -> `bibliocraft: MIT  status=ported -> dispatchable`
(exit 0); `dispatch-gate.py bibliocraft` -> `registry -> OURS on main (status=ported): publish an
Update, never an Add` (exit 0). Manifest re-measured before the slice: 0.2.16 at `7ec3f5b`, delivered
package 2,233,483 B sha256
`47a6be61ff696734791b12f1c31937fe6f06bbed9ed9bbe213686d768009501c`. Merge state
(`gh pr list` + `gh api` on the registry entry, 2026-12-19): `main` heads **0.2.14** and PR **#2915**
(branch `submit/bibliocraft-0.2.15`, title `Update bibliocraft 0.2.16`) is **OPEN** - the only open
bibliocraft PR - so **0.2.17 is unused**. Both blocked verdicts were re-checked at this pin
(unchanged `7ec3f5b`): `blocked(start_riding_target Target::General)` (0 `start_riding_target` hits in
the SDK; `native_riding_preconditions` accepts only Mob/Boat/Cart/Stand/Other vehicles) and
`blocked(count_bookshelves)` (0 hits) - both stand.

### The exact census (pack jar `bibliocraft-1.21.1-1.6.5.jar`, 11 woods; tag `26.1.2-1.7.1`, 12 woods)

| category | carried |
|---|---|
| blocks | 36: `<wood>_fancy_clock`, `<wood>_wall_fancy_clock`, `<wood>_grandfather_clock` x 12 woods |
| items | 24: the fancy and grandfather clocks (the wall form shares the fancy item) |
| blockstates | 36 (facing; facing x half for the grandfather; powered/waterlogged fall through) |
| item definitions | 24 |
| block models | 48 per-wood children + 6 shared templates |
| item models | 24 inventory models |
| block textures | 1 (upstream MIT `clock_hand.png`) |
| sounds | 11 MIT oggs (chime, tick_0..4, tock_0..4) with their `sounds.json` entries |
| recipes | 24 (fancy + grandfather per wood; the wall form has none) |
| loot tables | 36 (the wall forms drop the fancy item; the grandfather only from its lower half) |
| tags | `bibliocraft:fancy_clocks` (24 blocks / 12 items), `bibliocraft:grandfather_clocks` (12/12), `minecraft:mineable/axe` |
| advancements | 24 (not carried - this port's rule) |
| screen/gui | `ClockScreen`, `ClockTriggerEditScreen`, `ClockTriggerPanel`/`Element`, `ClockSyncPacket`, the 3 GUI textures (client-only, not ported) |

### Upstream read (tag `26.1.2-1.7.1`, behaviour only)

| area | file | extracted |
|---|---|---|
| registration | `BCBlocks.java:64-69`, `BCBlockEntities.java:36`, `BCItems.java:54-57` | three forms per wood, one BE type over all of them, a fancy item (places floor or wall) and a double-high grandfather item |
| states | `AbstractClockBlock` + `GrandfatherClockBlock` | facing + waterlogged + powered; the grandfather adds `half` (default lower) |
| shapes | `FancyClockBlock.java`, `WallFancyClockBlock.java`, `GrandfatherClockBlock.java` | axis-turned X sets for the fancy/grandfather, a per-facing set for the wall, a half split |
| placement | `FancyClockItem.getPlacementState`, `GrandfatherClockBlock.getStateForPlacement` | up click = floor clock, other faces = wall clock; the grandfather needs room above |
| use | `AbstractClockBlock.useWithoutItem` | opens the client clock screen (no MenuType) |
| block entity | `ClockBlockEntity.java` | triggers (hour, minute, redstone, sound), tick sound, a 2-tick redstone pulse, chime/tick/tock sounds |
| trigger time | `ClockTrigger.getInGameTime` | hour 0 = midnight (time 18000), wraps the day |
| hands | `ClockBER.extractRenderState` | hour hand `-((dayTime + day/4) % (day/2)) * 0.03`, minute hand x12, pendulum on a 40-tick sine |
| grandfather | `GrandfatherClockBlock` | two halves, the BE on the upper, break rules, powered written to both |
| comparator | `AbstractClockBlock` | `hasAnalogOutputSignal` = powered, answer 15 while powered |

### What shipped (0.2.17)

- **The 36 clock blocks**, all three forms in every wood type, on the facing template with the
  declared `waterlogged` + `powered` booleans (and the grandfather's `half` enum), upstream's own
  shapes as outline and collision, `occludes: false`, upstream's MIT models, blockstates, item
  definitions and the one MIT hand texture.
- **The clock block entity and Part** (`BCBlockEntities.CLOCK`): `last_time` (the readout's time
  field), the trigger list, the tick-sound flag and the redstone countdown in its saved NBT; a
  server tick that reads the level day time, chimes and raises `powered` on matching triggers,
  counts a pulse down and plays the ticking sound while time advances; the comparator answers 15
  exactly while `powered`; the grandfather is state-aware, so only its upper half carries the entity.
- **The grandfather's two blocks**: the item's `on_block_placed_by` writes the upper half above the
  lower one (the same facing/waterlogged), `update_shape` removes an orphaned half, and the loot
  table drops one clock from the lower half only.
- **`/bibliocraft clock <pos> [trigger <h> <m> <sound> <redstone> | tick <bool> | clear]`**: the
  readout (`BIBLIO_CLOCK pos=… time=… hour=… minute=… hands=… minute_hand=… pendulum=… tick=…
  triggers=… powered=… sounds=<tick>/<tock>/<chime>`) and the trigger/tick edits the unported clock
  screen would make.
- **The 24 recipes, 36 loot tables, the clock tags, the 11 sounds, the lang keys and the creative
  tab entries**, carried from upstream.
- `runtime::ClockKind`, `ClockHalf`, `ClockSound`, the three form constants, `clock_block_ids`,
  `clock_shape`, `clock_hands_rotation`, `clock_minute_rotation`, `clock_pendulum_rotation`,
  `clock_hour_of_day`, `clock_minute_of_hour`, `clock_trigger_time`, `clock_trigger_fires`,
  `clock_trigger_effects`, `clock_tick_sound`, `clock_redstone_pulse`, `clock_powered_signal`,
  `clock_placement_kind` and `grandfather_can_place`, with 11 new runtime tests.

### Deviations (recorded, not faked)

1. **The clock screen and its trigger editor are not ported**: `ClockScreen`/`ClockTriggerEditScreen`
   are client `Screen`s with no `MenuType`, so no content menu can carry them;
   `/bibliocraft clock` is the readout and the trigger/tick editor instead. `ClockSyncPacket` and
   the `block_entity_update_tag` sync are not carried either (no client screen or BER reads them).
2. **The hand/pendulum renderer (`ClockBER`) is not ported**: a client block-entity renderer a content
   package cannot carry. The hands are a runtime rule and the readout prints them.
3. **The day length is fixed at 24000**: upstream reads the overworld timeline's period
   (`BCUtil.getDayDuration`); the pin exposes the clock time but no period query. The clock
   reads the **level's own clock** (`LevelRef::clock_time`, upstream's `level.clockManager`),
   with the shared Overworld time as fallback - measured: `/time set` in The End moves
   `minecraft:the_end`, not the Overworld clock, so a read of the latter stayed at 7828
   (run 50425708625).
4. **The hands repeat every 12 hours** (upstream's own formula): midnight and noon point the same
   way, so the brief's "hands changed from the midnight reading" cannot hold at noon; the e2e
   asserts the repeat at 18000 vs 6000 and reads 3000 (-270) to prove the hands follow the time.
   The hour field of the readout does change (0 at midnight, 12 at noon).
5. **`waterlogged` is a declared state, not fluid logic**, as for every other family here.
6. **The grandfather's upper half is written with `edit_blocks`** (the only block write a placement
   hook reaches) followed by an explicit `level_update_neighbors`; its `waterlogged` copies the
   lower half's rather than the fluid at the upper position.
7. **No advancements** are carried, consistent with the port's other families.
8. **The grandfather's loot is an unconditional self-drop**: upstream's table
   drops only from the lower half (an entry-level `block_state_property`); the
   carried table dropped nothing in game (run 50432160577: the lower half broke
   and the reply read `{"block":"minecraft:air","drops":{}}`), so the port writes
   its own self-drop table. Breaking either half gives one clock (the other
   half is removed by the shape update without drops); upstream loses the
   clock when the top is broken first.
9. **`map_color` is the template's**.

### Red -> green, hosted

Red: run **50420531666** on `test/github-actions-bibliocraft` - fmt `EXIT:0`; unit `EXIT:101`,
exactly the new test failing to compile: `error[E0432]: unresolved imports super::ClockHalf,
super::ClockKind, ...` and `error[E0599]: no variant ... named 'Clock' found for enum 'Family'`;
e2e skipped by the `needs: ladder` gate. (An earlier run 50417286241 stopped at fmt on my import
order before compiling; the re-cut red supersedes it.)

Green: run **50437648879** on `test/github-actions-bibliocraft` (GitHub-hosted `ubuntu-24.04`):
ladder `EXIT:0` (fmt `EXIT:0`; **78 tests**, 0 failed; clippy `-D warnings` `EXIT:0`, 0 warnings),
package x2 `BUILD_CMP=identical` **2,489,791 B** sha256
`c2e2ccf7825db95322aa9c66756cc6e0b71af9b762de3ab29e09517801247ed9`, `CHECK_EXIT=0`,
`FITS_EXIT=0`, e2e default `PASS` + `EXIT:0`, inverted `SELFTEST=1` `EXIT:1` naming the clock's
hands. The README is embedded in the package and `gh-slice.sh prepare` does not carry it, so it
was committed to the test branch before the accepted run (a push-triggered run). Evidence
`../_shared/evidence/github-actions-probes/bibliocraft/run-50437648879/`, the e2e copied as
`../_shared/evidence/bibliocraft/e2e-50437648879.log` / `e2e-selftest-50437648879.log`.

Rounds this slice cost, each fixed from its log (all ladder-green from 50424865593 on):
**50424865593** e2e-red at the new grandfather recipe case (two fancy clocks left in one grid
cell read no result; split with right clicks in `craft_check.py`); **50425708625** e2e-red at the
clock readout (it read the shared Overworld clock, 7828, while `/time set` in The End moves
`minecraft:the_end` - the port now reads the level's own clock); **50428939476** e2e-red at the
axe select (no wait between `give` and `select`); **50432160577** e2e-red at the grandfather's
drop (the carried upstream table's `block_state_property` half condition dropped nothing, see
deviation 8); **50435003708** e2e-red at the first clock state bind (the assert read the block in
the same tick as the setblock; a wait before each read).

### Coverage (this slice's family)

| clock family (3 forms x 12 woods, BE, day time, triggers, sounds, powered comparator, grandfather halves, recipes, tags) | tested: the clocks phase (place, day-time readout at 9000/18000/6000/3000, the hands rule, the 12-hour repeat, ticking sounds, a 12:00 trigger chime + comparator 15 then 0, the wall form from a side click, the grandfather's two halves and its drop, 20 states bound, the delivered tags 24 + 12), `craft_check.py` (fancy + grandfather recipes) |
| the clock screen / trigger editor | not ported - client-only `Screen`, no `MenuType` (deviation 1); `/bibliocraft clock` replaces it |
| the hand/pendulum renderer and the GUI textures | not ported - client-side (deviation 2) |
| seat entity / riding | `blocked(start_riding_target Target::General)` - unchanged (re-checked) |
| the bookcase's enchanting filled count | `blocked(count_bookshelves)` - unchanged (re-checked) |
| the table's click-swap and cloth tint | not ported - unchanged (slice 6) |
| the remaining furniture (labels, typewriters, printing tables, armour stands, big books, shelf backs) | not ported (later slices) |

### Upstream defects fixed

**None found.** Checked: the blockstates name only `facing` (the loader treats unlisted properties as
wildcards, so powered/waterlogged variants still resolve), the loot condition on the grandfather's
lower half agrees with its two-block placement, and the recipes name vanilla items and the `c`
convention tags the port declares.

### In-game assertions (phase t, The End; accepted run 50437648879)

| assertion | value in the log |
|---|---|
| the fancy clock places facing the player | `fancy clock placed: bibliocraft:oak_fancy_clock[facing=south,powered=false,waterlogged=false]` |
| the block entity's time field is the level clock | `clock readout at 9000: BIBLIO_CLOCK pos=0,80,14 ... time=9000 hour=15 ...` (then 18000 hour=0, 6000 hour=12, 3000 hour=9) |
| the hands follow it, and repeat after 12 hours | `clock hands follow the time: midnight -0.00, noon -0.00 (a 12-hour face repeats), 3000 -270.00` |
| the ticking sound plays while time advances | `clock ticking sounds: 0 -> 1` |
| a trigger chimes and pulses the comparator | `clock trigger added: BIBLIO_CLOCK trigger-added hour=12 minute=0 sound=true redstone=true triggers=1`, `clock readout while the trigger holds: ... powered=true sounds=1/1/8`, `clock trigger: chime + comparator 15 while it matched, 0 after it passed` |
| the wall form places from a side click | `wall clock placed from a side click: bibliocraft:oak_wall_fancy_clock[facing=south,powered=false,waterlogged=false]` |
| the grandfather's upper half is the clock | `grandfather clock readout: ... BIBLIO_CLOCK pos=5,81,14 block=bibliocraft:oak_grandfather_clock ...` |
| the grandfather drops one from the lower half | `the grandfather clock drops itself when its lower half breaks` |
| the wall clock drops the fancy item | `the wall clock drops the fancy clock item` |
| the declared states bind | `8 fancy clock states bound (facing x waterlogged)`, `8 grandfather clock states bound (facing x half)`, `8 wall clock states bound (facing x waterlogged)`, `a hand-set powered=true is cleared by the clock's tick (no pulse behind it)` |
| the delivered tags | `clock tags: 24 fancy blocks, 12 grandfather blocks` |
| the recipes | `fancy clock -> {"count": 1, "item": "bibliocraft:oak_fancy_clock", "slot": 200}`, `grandfather clock -> {"count": 1, "item": "bibliocraft:oak_grandfather_clock", "slot": 200}` (`craft_check.py`) |
| the differential | `the vanilla clock item placed nothing` |
| inverted SELFTEST (this slice's assertion first) | `FAIL: SELFTEST: expected the noon clock hands to read 90.00, found '-0.00' (selftest, must fail) - the clock assertion can fail (this exit 1 is the proof)` + `EXIT:1` |

### Verification (0.2.17)

| check | result |
|---|---|
| `cargo test` (hosted, run 50437648879) | **78 passed, 0 failed** (66 before + 11 clock rules + 1 the engine accepts every Part) |
| `cargo clippy --all-targets -- -D warnings` (hosted) | `EXIT:0`, 0 warnings |
| `cargo fmt --check` (hosted) | `EXIT:0` |
| package x2 (`hmod-package-50437648879`) | `BUILD_CMP=identical`, **2,489,791 B**, sha256 `c2e2ccf7825db95322aa9c66756cc6e0b71af9b762de3ab29e09517801247ed9`, version inside 0.2.17, deployed by `gh-slice.sh mirror` |
| `cargo horizon-mod check` / `fits --build 7ec3f5b` (hosted) | `CHECK_EXIT=0` / `FITS_EXIT=0` |
| `verify-sdk-package.py bibliocraft` | **1/1** |
| `check-slice.py bibliocraft --strict` | ok |
| `check-e2e-logs.py bibliocraft --strict` | 32/32 |
| `check-skills.py --notes ports/bibliocraft --strict` | PASS |
| `check-skills.py --vision …` / `--ci …` | PASS |

Visual: screenshots read-open 1 frame(s), sha256 ac9d5c749e4195b6c6f00ea1b4673c96bddf634c9db188d13fe3d1d80d32fc7f, verdict recorded (a valid non-blank 1280x720 render after the clock phase: the player at 7.5,80,16.5 holding the vanilla clock item of the differential, the differential's chat lines, and no Bibliocraft clock in view - no pixel-level claim; the other 14 frames are hashed in shots-50437648879/shots-manifest.txt), PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full; the accepted run was push-triggered on GitHub-hosted ubuntu-24.04); single backend: no other backend tried

### Changelog (0.2.17)

> 0.2.17 - slice 17: the clock family. The fancy, wall fancy and grandfather clocks
> in every wood type, one block entity following the level's day time: its hands
> (a 12-hour face), its pendulum, the ticking sound while time advances, and
> triggers that chime and drive its comparator to 15. The grandfather is two blocks
> high, the upper half carrying the clock, and drops one clock when either half
> goes. The client clock screen is replaced by `/bibliocraft clock`, which reads
> the clock and adds/clears triggers or sets the ticking sound. What changed since
> 0.2.16 for api 0.2: runtime gained Family::Clock, ClockKind, ClockHalf,
> ClockSound, the three form constants, the shape/axis rules, the hands, the
> 24-hour face, the trigger time and effects, the ticking sound, the redstone
> pulse, the comparator signal, the placement kind and the grandfather placement
> rule with 11 tests (78 tests); support gained the clock block entity and Part,
> the powered state writes, the stateful grandfather factory, the companion upper
> half, the shape update and the clock command; the package gained 36 blocks and
> 24 items (blockstates, models, the carried hand texture, declarations, recipes,
> loot, the clock tags, 11 sounds, lang) and their creative tab entries. Proven
> hosted: ladder green, exact clock readouts at 9000/18000/6000/3000, the hands
> repeat at noon/midnight, the ticking sound counted, a 12:00 trigger chime with
> comparator 15 then 0, the wall form from a side click, the grandfather's two
> halves and its drop, 24 states bound, and SELFTEST inverted naming the hands.
> Still open: the seat entity (blocked(start_riding_target)), the enchanting
> filled count (blocked(count_bookshelves)), the table's click-swap and cloth
> tint, the clock screen and its hand renderer, and the remaining furniture
> families.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

## Slice 18 (0.2.18, 2026-12-19) - the typewriter

Gate (`../_shared/evidence/bibliocraft-topup/gate18.log`): `licence-gate.py bibliocraft` ->
`bibliocraft: MIT  status=ported -> dispatchable` (exit 0); `dispatch-gate.py bibliocraft` ->
`registry -> OURS on main (status=ported): publish an Update, never an Add` (exit 0). Manifest
re-measured before the slice: 0.2.17 at `7ec3f5b`, delivered package 2,489,791 B sha256
`c2e2ccf7825db95322aa9c66756cc6e0b71af9b762de3ab29e09517801247ed9`. Merge state
(`gh pr list` + `gh api` on the registry entry, 2026-12-19): `main` heads **0.2.14** and PR
**#2915** (branch `submit/bibliocraft-0.2.15`) is **OPEN** - the only open bibliocraft PR - so
**0.2.18 is unused**. Both blocked verdicts stand at the unchanged pin (`7ec3f5b`):
`blocked(start_riding_target Target::General)` and `blocked(count_bookshelves)` - the engine has
both internals (34 / 10 hits in the pin's game crates), the SDK exposes neither (0 / 0 in the
api-source): a port can only call stamped hooks.

### The exact census (pack jar `bibliocraft-1.21.1-1.6.5.jar`; tag `26.1.2-1.7.1`)

| category | carried |
|---|---|
| blocks | 17: `typewriter` + `<colour>_typewriter` x 16 |
| items | 18: the 17 block items + `typewriter_page` |
| blockstates | 17 (facing x paper; waterlogged falls through) |
| item definitions | 18 |
| block models | 8 templates + 8 clear children + 128 colour children |
| item models | 1 (`typewriter_page`) |
| block/item textures | 2 MIT (the platen paper, the page item) |
| sounds | 5 events / 9 MIT oggs (type, typing_0..4, chime, add_paper, take_page) |
| recipes | 17 shaped (clear + 16 colours) + 1 custom page-cloning recipe |
| loot tables | 17 (self-drop) |
| tags | `bibliocraft:typewriters` (block + item), `bibliocraft:typewriter_paper` |
| advancements | 19 (not carried - this port's rule) |
| screen/gui | `TypewriterScreen`, `TypewriterPageScreen`, `TypewriterSyncPacket` + the GUI texture (client-only, not ported) |

### Upstream read (tag `26.1.2-1.7.1`, behaviour only)

| area | file | extracted |
|---|---|---|
| registration | `BCBlocks.java:120-121`, `BCBlockEntities.java:51`, `BCItems.java:107`, `BCDataComponents.java:23`, `BCRecipes.java:29-30` | the clear block alone + 16 colours as a `GroupedHolder`, one BE type over all, one page item (stacks to 1) with a `TypewriterPage` component, one cloning recipe serializer |
| states | `TypewriterBlock` + `BCFacingBlock`/`BCWaterloggedBlock` | `facing` (the look's opposite on placement) + `waterlogged` + the integer `paper` 0..7 |
| shapes | `TypewriterBlock.java:22-66` | an 11-box outline and a 4-box collision, quarter-turned per facing |
| use | `TypewriterBlock.java:75-110` | an empty hand takes the output, else says "insert paper", else opens the client screen; a paper click inserts one paper |
| block entity | `TypewriterBlockEntity.java` | `INPUT` 0 / `OUTPUT` 1, `isValid` = `#bibliocraft:typewriter_paper` on the input, sides: down = output, else input, the saved `page` (`TypewriterPage` {lines[14], line}), paper state = line / 2 |
| completion | `TypewriterBlockEntity.setPage` | at `line == MAX_LINES` (14) the output page item is made with the page component, one input paper shrinks, the page resets |
| page codec | `TypewriterPage.java` | 14 lines of at most 16 chars, `line` 0..14, default 14 empty lines at line 0 |
| page item | `TypewriterPageItem.java` | its use opens the page screen (client) |
| cloning | `TypewriterPageCloningRecipe.java` | exactly one page stack + any paper stacks, nothing else; result = the page with count = paper stacks, carrying its page; the written page stays, paper is consumed |
| recipes/tags | generated `recipe/typewriter*.json`, `tags/.../typewriters.json`, `typewriter_paper.json` | 17 shaped recipes (`IPI/BDB/CCC` with the colour's terracotta), the tags |

### What shipped (0.2.18)

- **The 17 typewriter blocks** on the `minecraft:white_glazed_terracotta` template (its `facing`
  is upstream's `BCFacingBlock` placement), with the declared `paper` enum (upstream's integer
  property 0..7) and `waterlogged`, terracotta's own properties (1.25 hardness, 4.2 resistance,
  a pickaxe, stone sounds, `occludes: false`), the 11-box outline and 4-box collision as facing
  tables, upstream's MIT models, blockstates, item definitions and two textures.
- **The `typewriter` block entity and Part**: two slots, input paper
  (`bibliocraft:typewriter_paper`) and one output page, hoppers reaching the output from below
  and the input from every other face (`TypewriterBlockEntity.getItemCapability`), the tick
  enforcing both filters.
- **The click** (`right_click_block`): paper in (one from the hand, merged), the finished page
  out to the player on an empty-hand click (the slot empties, the page and `paper` reset), the
  no-paper message, and the client screen left to the command.
- **`/bibliocraft typewriter <pos> [write <text> | line <n> | clear]`**: the readout
  (`BIBLIO_TYPEWRITER pos=… paper=… line=… lines=… input=… output=… sounds=…`) and the edits the
  client screen would make; the fourteenth `write` emits the page item, consumes one paper and
  resets the page.
- **The `typewriter_page` item** (paper template, one per stack) and **the page-cloning crafting
  kind** (`bibliocraft:typewriter_page_cloning`, registered through
  `register_crafting_recipe_serializer`), its recipe file in the mod's own namespace.
- **The 17 recipes, 17 loot tables, the block/item tags, the 9 sounds and their 5 events, the
  lang keys and the creative-tab entries.**
- `runtime::Family::Typewriter`, `TYPEWRITER`, `TYPEWRITER_PAGE`, `TYPEWRITER_PAPER`,
  `TYPEWRITER_SLOTS`, `TYPEWRITER_INPUT`, `TYPEWRITER_OUTPUT`, `TYPEWRITER_MAX_LINES`,
  `TYPEWRITER_MAX_LINE_LENGTH`, `typewriter_ids`, `typewriter_paper_state`,
  `typewriter_page_complete`, `typewriter_inserts` and `typewriter_clone_copies`, with 1 new
  runtime test and 1 support test (80 tests in all).

### Deviations (recorded, not faked)

1. **The typewriter screen is not ported**: `TypewriterScreen`/`TypewriterPageScreen` are client
   `Screen`s with no `MenuType` and `TypewriterSyncPacket` is mod networking; `/bibliocraft
   typewriter` is the editor and the readout instead.
2. **The page is not a data component**: a mod's own component type cannot be registered at this
   pin (`component_types` only reads the game's types), so a written page carries the same
   `{lines, line}` compound in vanilla's `minecraft:custom_data` under
   `bibliocraft:typewriter_page`. The block entity's saved `page` field keeps upstream's name and
   shape.
3. **`paper` is an enum, not an integer property**: the content schema declares booleans and
   enums only; the eight values `"0"`..`"7"` are the integer property's own eight states, so the
   state space (4 x 8 x 2 = 64) is exactly upstream's.
4. **`waterlogged` is a declared block state, not fluid logic**, as in every family here.
5. **The page-taking click gives to the first free inventory slot** (`Player.addItem`'s normal
   path); a full inventory drops the page at the block instead.
6. **The page buffer is edited by the command**, not by the screen's keystrokes; the typing,
   chime, paper and take sounds are played by the command and the clicks, and the
   `typewriter_typing` event's five files are carried but not all played (the screen plays them).
7. **No advancements** are carried, consistent with the port's other families.
8. **`map_color` is the template's** (white glazed terracotta's), not terracotta's.

### Red -> green, hosted

RED: run **50443462495** on `test/github-actions-bibliocraft` - fmt `EXIT:0`; unit `EXIT:101`
with exactly the new test failing to compile: `error[E0432]: unresolved imports
super::TYPEWRITER_MAX_LINES, ... super::typewriter_paper_state` and `error[E0599]: no variant ...
named 'Typewriter' found for enum 'Family'`; e2e skipped by the `needs: ladder` gate. Evidence
`../_shared/evidence/github-actions-probes/bibliocraft/run-50443462495/`.

GREEN: run **50462717020** on `test/github-actions-bibliocraft` (GitHub-hosted `ubuntu-24.04`):
ladder `EXIT:0` (fmt `EXIT:0`; **80 tests**, 0 failed; clippy `-D warnings` `EXIT:0`, 0
warnings), package x2 `BUILD_CMP=identical` **3,052,519 B** sha256
`7c09da4da34146f7efa2c7649326cdf1e7266ad60ffc3cf1ae9cbfcad603cbee` (`CHECK_EXIT=0`,
`FITS_EXIT=0`), e2e default `PASS` + `EXIT:0`, inverted `SELFTEST=1` `EXIT:1` naming the
typewriter. Evidence
`../_shared/evidence/github-actions-probes/bibliocraft/run-50462717020/`, the e2e copied as
`../_shared/evidence/bibliocraft/e2e-50462717020.log` / `e2e-selftest-50462717020.log`.

Rounds this slice cost, each fixed from its log: **50445874646** fmt-red (import reflow, the
`filled_lines` chain, two `patch.insert` calls, the test's import and assert); **50446861160**
unit-red `error[E0502]: cannot borrow *host as immutable ...` at the readout's
`stack_summary(&*host, ...)` inside `feedback(host, ...)` (the summaries now compute first);
**50448052912** clippy-red `constant TYPEWRITER_BLOCKS is never used` in the lib (the
declaration now uses the const, the test keeps it in step with `typewriter_ids`); **50448630790**
clippy-red `unused import: typewriter_ids` (removed from the lib import list); **50449439968**
package-red `data/minecraft/recipe/typewriter_page_cloning.json: a mod adds files in its own
namespaces ...` (the cloning recipe moved to `data/bibliocraft/recipe/`); **50451643687**
e2e-red `cannot place the typewriter` (`[0, 80, 20] holds bibliocraft:oak_bookcase` - the tags
phase's cell; the typewriter moved to z 18); **50453656542** e2e-red `the completed page is not
in the output slot` (the `write` reply has no `output` field; the plain readout is asserted after
the loop); **50456118734** e2e-red `the crafting table did not open` (`wait-for screen container`
does not match a crafting screen; a `ctl screen` slots check is used); **50458480942** e2e-red
`the cloned pages are not in the inventory (1)` (a shift-click take of a three-count max-1 result
moved one; the result is picked up and deposited one per free slot).

### Coverage (this slice's family)

| typewriter (block, BE, paper filter, page output, paper state, the command editor, cloning, states, tags, 17 recipes + the cloning recipe) | tested: the typewriter phase (place, paper in by click, fourteen typed lines completing the page item with one paper consumed and the page reset, the empty hand taking it, the 3-copy clone carrying LINE0..LINE13, the lectern differential, 8 paper stages + 4 facing x waterlogged states bound, the delivered tag counting 17) and `craft_check.py` (the clear and red recipes) |
| the page item's client page screen | not ported - client-only (deviation 1); `/bibliocraft typewriter` replaces it |
| the typewriter GUI texture and the typing sounds | not ported - client-side (deviation 6) |
| seat entity / riding | `blocked(start_riding_target Target::General)` - unchanged (re-checked) |
| the bookcase's enchanting filled count | `blocked(count_bookshelves)` - unchanged (re-checked) |
| the table's click-swap and cloth tint | not ported - unchanged (slice 6) |
| the remaining furniture (labels, printing tables, armour stands, big books, shelf backs) | not ported (later slices) |

### Upstream defects fixed

**None found.** Checked: the typewriter's `isValid` names the paper tag its own data ships, the
cloning recipe's paper tag is vanilla paper, the loot tables match their blocks (the coloured
blocks drop themselves, the paper state is not part of the item), and the page codec's 14 x 16
limits agree with the screen's constants.

### In-game assertions (phase u, The End; accepted run 50462717020)

| assertion | value in the log |
|---|---|
| the typewriter places facing the player | `typewriter placed: bibliocraft:typewriter[facing=south,paper=0,waterlogged=false]` |
| paper goes in by click | `typewriter readout after the paper: ... input=minecraft:paperx1 output=none sounds=0/0/1/0` |
| fourteen typed lines complete the page, consume the paper and reset | `typewriter readout after fourteen lines: ... paper=0 line=0 lines= input=none output=bibliocraft:typewriter_pagex1 sounds=14/1/1/0` |
| the empty hand takes the page | `the taken page is in the inventory` |
| the page clones three times with its text | `typewriter page cloning result: {"components":"{\"minecraft:custom_data\":{\"bibliocraft:typewriter_page\":{line:14,lines:[\"LINE0\",...,\"LINE13\"]}}}","count":3,"item":"bibliocraft:typewriter_page","slot":200}` |
| a vanilla lectern holds the book but copies nothing | `the vanilla lectern holds the book but copies nothing (0 pages before and after)` |
| the declared states bind | `8 paper stages bound`, `4 facing x waterlogged states bound` |
| the delivered tag | `typewriter tag: 17 blocks` |
| the recipes | `typewriter -> {"count": 1, "item": "bibliocraft:typewriter", "slot": 200}`, `red typewriter -> {"count": 1, "item": "bibliocraft:red_typewriter", "slot": 200}` (`craft_check.py`) |
| inverted SELFTEST (this slice's assertion first) | `FAIL: SELFTEST: expected the typewriter output slot to hold minecraft:stone, found 'none' (selftest, must fail) - the typewriter assertion can fail (this exit 1 is the proof)` + `EXIT:1` |

### Verification (0.2.18)

| check | result |
|---|---|
| `cargo test` (hosted, run 50462717020) | **80 passed, 0 failed** (78 before + 1 typewriter rule + 1 support container test) |
| `cargo clippy --all-targets -- -D warnings` (hosted) | `EXIT:0`, 0 warnings |
| `cargo fmt --check` (hosted) | `EXIT:0` |
| package x2 (`hmod-package-50462717020`) | `BUILD_CMP=identical`, **3,052,519 B**, sha256 `7c09da4da34146f7efa2c7649326cdf1e7266ad60ffc3cf1ae9cbfcad603cbee`, version inside 0.2.18, deployed by `gh-slice.sh mirror` |
| `cargo horizon-mod check` / `fits --build 7ec3f5b` (hosted) | `CHECK_EXIT=0` / `FITS_EXIT=0` |
| `verify-sdk-package.py bibliocraft` | **1/1** |
| `check-slice.py bibliocraft --strict` | ok |
| `check-e2e-logs.py bibliocraft --strict` | 34/34 |
| `check-skills.py --notes ports/bibliocraft --strict` | PASS |
| `check-skills.py --vision …` / `--ci …` | PASS |

Visual: screenshots read-open 1 frame(s), sha256 cc53413d4f559f445bad5c7784fa8278dcf5cb6b9ba6d66cad7b52356cc232e2, verdict recorded (a valid non-blank 1280x720 render after the typewriter phase: the typewriter's own model drawn at 0,80,18 - platen, paper and terracotta body, so the carried models and textures resolve - the BIBLIO_TYPEWRITER chat readout with output=bibliocraft:typewriter_pagex1, and the lectern holding the written book beside it; no pixel-level claim; the other 15 frames are hashed in shots-50462717020/shots-manifest.txt), PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full; the accepted run 50462717020 was push-triggered on GitHub-hosted ubuntu-24.04); single backend: no other backend tried

### Changelog (0.2.18)

> 0.2.18 - slice 18: the typewriter. The clear typewriter and its sixteen colours, a two-slot
> block entity (paper in, the page out; hoppers reach the output from below and the paper from
> every other side), the `paper` state the typed page drives, the `typewriter_page` item, and a
> cloning recipe that copies a written page per paper stack. The client typewriter screen is
> replaced by `/bibliocraft typewriter`, which reads the page and types a line, moves the
> cursor or clears it. What changed since 0.2.17 for api 0.2: runtime gained
> Family::Typewriter, the typewriter ids and the paper/insert/complete/clone rules with a test
> (80 tests); support gained the typewriter block entity and Part, the per-face container, the
> click (paper in, page out), the command and the registered cloning crafting kind; the package
> gained 17 blocks and 18 items (blockstates, models, two textures, declarations, recipes, the
> cloning recipe, loot, the tags, nine sounds, lang) and their creative tab entries. Still open:
> the seat entity (blocked(start_riding_target)), the enchanting filled count
> (blocked(count_bookshelves)), the table's click-swap and cloth tint, the typewriter screen,
> and the remaining furniture families.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- Family: the **printing table** (the gap row "the other furniture (..., printing tables, ...)") - upstream
  `BCBlocks.PRINTING_TABLE` is a block entity with a menu (`PrintingTableMenu`), a tank, modes
  and the recipe family that binds typewriter pages into a written book
  (`PrintingTableBindingTypewriterPagesRecipe`), so it is the typewriter's own consumer.
- Tier fit: ledger tier `machines` - a block entity, a content menu, a fluid tank, and recipes
  reading page data; the same Part machinery as the potion shelf and the cookie jar.
- Concrete assertion: give and place `bibliocraft:oak_printing_table`, open its menu, put a
  written `bibliocraft:typewriter_page` in its page input and a piece of leather in the other
  input, assert `ctl screen` reads the written book result with the page and leather consumed,
  and that a paper (not a page) in the page input matches nothing; a vanilla lectern is the
  differential (it holds a book but binds nothing); inverted under `SELFTEST=1`.
- Also re-check both blocked verdicts at the next pin: `blocked(start_riding_target
  Target::General)` (seat mount) and `blocked(count_bookshelves)` (enchanting filled count).

## Slice 19 (0.2.19, 2026-12-19) - the printing table binds pages into a book

Gate (evidence `../_shared/evidence/bibliocraft-topup/gate19.log`): the scoped row is this file's
own tail `## Next slice` (the printing table), quoted at dispatch:

> - Family: the **printing table** - upstream `BCBlocks.PRINTING_TABLE` is a block entity with a
>   menu (`PrintingTableMenu`), a tank, modes and the recipes that bind typewriter pages into a
>   written book (`PrintingTableBindingTypewriterPagesRecipe`), the typewriter's own consumer.
> - Concrete assertion: place `bibliocraft:oak_printing_table`, open its menu, put a written
>   `bibliocraft:typewriter_page` in the page input and leather in the other input, assert `ctl
>   screen` reads the written book result with both consumed, and that plain paper in the page
>   input matches nothing; a vanilla lectern is the differential; inverted under `SELFTEST=1`.

Licence gate: `bibliocraft: MIT  status=ported -> dispatchable` (exit 0). Dispatch gate:
`bibliocraft: registry -> OURS on main (status=ported): publish an Update, never an Add` (exit 0);
`precheck-mod.py bibliocraft` exits 3 (`already ported - not a new dispatch`, a continuation
slice). Manifest re-measured before the slice: 0.2.18 at `7ec3f5b`, delivered package
**3,052,519 B** sha256 `7c09da4da34146f7efa2c7649326cdf1e7266ad60ffc3cf1ae9cbfcad603cbee`. Merge
state (`gh api` on the registry entry and `gh pr view`): `main` heads **0.2.14**; PR **#2915**
(`Update bibliocraft 0.2.18`, branch `submit/bibliocraft-0.2.15`) **OPEN**, mergedAt **null** - the
only open bibliocraft PR - so **0.2.19 is unused**. Both blocked verdicts stand short-quoted (pin
unchanged): `blocked(start_riding_target Target::General)` and `blocked(count_bookshelves)`.

The brief's id `bibliocraft:oak_printing_table` does not exist: upstream registers exactly
`printing_table` and `iron_printing_table` (`BCBlocks.java:132-133`, no wood grouping). The
artefact won and the port carries those two.

### The exact census (pack jar `bibliocraft-1.21.1-1.6.5.jar`; tag `26.1.2-1.7.1`)

| category | carried |
|---|---|
| blockstates | 2 (`facing` variants; `waterlogged` falls through) |
| item definitions | 2 |
| block models | 2 + 5 MIT textures (3 wooden table, 2 iron; the copper/iron block faces are vanilla) |
| block declarations | 2 (white glazed terracotta template, facing x waterlogged = 8 states) |
| recipes | 3: the two shaped table recipes (`CCC/PPP/BRB`, `CCC/III/BRB`) and the page-binding one |
| loot tables | 2 (self-drop) |
| tags | `printing_tables` (block + item), `mineable/axe` (wood), `mineable/pickaxe` (iron), `c:leathers` |
| menus | 1 (`bibliocraft:printing_table`, 11 slots) |
| recipe type | 1 (`bibliocraft:printing_table`) with the raw serializer for `..._binding_typewriter_pages` |

The printing-table class set in the jar is 19 classes (`PrintingTableBlock`,
`PrintingTableBlockEntity`, `PrintingTableMenu`, `PrintingTableTank`, `PrintingTableMode`, the five
recipe classes and their builders, the three packets, `EnchantmentLevelsNumberProvider`).

### Upstream read (tag `26.1.2-1.7.1`, behaviour only)

| area | file | extracted |
|---|---|---|
| registration | `BCBlocks.java:132-133`, `BCBlockEntities.java`, `BCMenus.java` | two blocks, one BE type, one menu |
| states | `BCFacingBlock` + `BCWaterloggedBlock` | `facing` (placement = look's opposite) + `waterlogged` |
| shape | `PrintingTableBlock:22-40` | Z shape (top + four rim strips); X on an east/west facing |
| use | `PrintingTableBlock.useWithoutItem` | stores the opener's name, opens the menu |
| menu | `PrintingTableMenu.addSlots` | 3x3 at (17+j*18, 17+i*18), right input (90,35), result (142,35), inventory (8,84) |
| block entity | `PrintingTableBlockEntity` | 11 slots, mode (BIND/CLONE/MERGE), duration/maxDuration, experience tank, disabled slots |
| recipe input | `PrintingTableRecipeInput` | the nine grid stacks + the right input |
| binding | `PrintingTableBindingTypewriterPagesRecipe` | right ingredient matches; every non-empty grid stack is a written page; result = written book, one page per page, author = opener |
| tank | `PrintingTableTank` | experience fluid, capacity = level cost x 20, automation only on the iron table |
| tick | `PrintingTableBlockEntity.tick` | duration advances while a recipe is active and the tank is full; at max it finishes and resets |

### What shipped (0.2.19)

- **The two printing tables** (`bibliocraft:printing_table`, `bibliocraft:iron_printing_table`) on the
  white-glazed-terracotta template with the declared `waterlogged` state (8 states each), the
  facing-axis shape table, `occludes: false`, the upstream MIT models and five textures,
  blockstates, item definitions, both shaped recipes, self-drop loot, the `printing_tables` tags,
  `mineable/axe`/`pickaxe`, lang and the creative tab.
- **One `printing_table` block entity** over both blocks: 11 slots (the 3x3 page grid, the right
  input and the result), the `bibliocraft:printing_table` content menu with upstream's slot
  layout, the result reachable by a hopper below and the inputs from every other face.
- **The page-binding recipe**: the port registers the `bibliocraft:printing_table` recipe type with
  a raw serializer, carries `typewriter_pages_binding.json` (`#c:leathers`, 200 ticks), decodes
  it through `recipes_of_type` (cached, re-read on an input change) and matches it in mod memory:
  at least one written page in the grid, every non-empty grid stack a page, the right input
  accepted by the ingredient. After 200 ticks it consumes one item per non-empty input and puts a
  written book (one book page per typewriter page, author = the opener) in the result slot when it
  fits.
- **`/bibliocraft printing_table <pos>`**: the readout the client screen would draw (duration,
  max, grid inputs, pages, right input, result, the loaded binding recipe ids).
- `runtime::Family::PrintingTable` (the exact ids, ahead of the `_table` suffix), the printing
  table constants and the `printing_table_shape`, `page_text`, `binding_matches`,
  `binding_advance` and `result_fits` rules with 5 new tests (85 in all).

### Deviations (recorded, not faked)

1. **The experience tank is not ported.** The binding recipe's level cost is 0 (so its tank is
   never consulted), and 26.3 has no experience fluid a harness could fill it with. The merge and
   clone-with-enchantments families that need it are later slices.
2. **The mode cycle and the CLONE/MERGE families are not ported.** The mode is switched by the
   client screen's buttons, which a content menu cannot send; the BIND family is this slice.
3. **The disabled-slot toggles are not ported** (same screen-button path); the 3x3 grid accepts
   any item and the recipe decides what matches.
4. **The result slot accepts a placed item** (the content menu has no per-slot `mayPlace`); the
   result is only produced when it fits.
5. **`waterlogged` is a declared state, not fluid logic**, as for every other family here.
6. **`map_color` is the template's.**
7. **No advancements** are carried, consistent with the port's other families.
8. **The experience orbs on break are not ported** (no tank).
9. **The open menu's client view of a tick-written result slot lags** (measured: the block entity
   readout showed the book while `ctl screen` slot 310 read null). The e2e asserts the block
   entity's readout, then reopens the menu and reads/takes the result there - a player reopening
   sees it.

### Red -> green, hosted

Red first, hosted (run **50474575133** on `test/github-actions-bibliocraft`, push-triggered;
`fmt.log` `EXIT:0`, `unit.log`):
`error[E0432]: unresolved imports crate::runtime::BINDING_TYPEWRITER_PAGES, ...` and
`error[E0599]: no variant ... named 'PrintingTable' found for enum 'Family'`, **37 errors**,
`EXIT:101`; the e2e job was skipped by the `needs: ladder` gate. Baseline 80 tests intact.
Two earlier red pushes (50471898285, 50473784733) were `cargo fmt` diffs in the new test and
glue, fixed before the real red was observed.

Green took four hosted cycles after that, each finding one fact (the ladder was green on the
first of them, so each was a harness or read-path fix, not a product change):

| run | what it taught | fix |
|---|---|---|
| 50476857524 | `ServerHost` has no `player_name`/`entity_name` (both backend-only) and `Tag::String` takes no owned `String` | the opener's name from `profile_by_uuid(click.player)`; `.as_str()` on the page text |
| 50477957710 | two `cargo fmt` diffs (fn-call width) | rustfmt's exact output applied |
| 50485267861 | the fixture cell at z=23 was one past the platform edge, and `give` lands a tick later than `select` | the table at z=22 with a floor under it; `ctl wait 4` between give and select |
| 50500361010 | the binding worked (readout `result=minecraft:written_book inputs=0 right=none`), but the open menu's client view of the tick-written result slot lagged (`slot 310` null) | assert the block entity readout, then reopen the menu and read/take the result there |
| **50529607124** | final: ladder green, default e2e `PASS` + `EXIT:0`, inverted `SELFTEST=1` `EXIT:1` | - |

Final run **50529607124** (`ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04`,
workflow_dispatch on `test/github-actions-bibliocraft`): fmt `EXIT:0`, **85 tests**, clippy
`EXIT:0`, package x2 `BUILD_CMP=identical`, e2e default `PASS` + `EXIT:0`, inverted
`SELFTEST=1`:
`FAIL: SELFTEST: expected the printing table result slot to hold minecraft:stone, found ''
(selftest, must fail) - the printing-table assertion can fail (this exit 1 is the proof)` +
`EXIT:1`.
Logs mirrored under `../_shared/evidence/github-actions-probes/bibliocraft/run-50529607124/`.

### In-game assertions (phase v, The End)

| assertion | value in the log |
|---|---|
| the printing table places facing the player | `printing table placed: bibliocraft:printing_table[facing=south,waterlogged=false]` |
| its menu is 11 slots | `printing table menu slots: 11` |
| a written page and leather bind | `printing table readout: BIBLIO_PRINTING pos=2,80,22 duration=0 max=0 inputs=0 pages=0 right=none result=minecraft:written_book recipes=bibliocraft:typewriter_pages_binding` |
| both inputs are consumed | the same readout's `inputs=0 pages=0 right=none` |
| the carried recipe loads under the mod's own type | the same readout's `recipes=bibliocraft:typewriter_pages_binding` |
| the menu shows the result after a reopen | `printing table result after reopen: {"components":"{\"minecraft:written_book_content\":{author:\"Player38732\",pages:[{raw:\"BIND0\\n...BIND13\\n\"}],resolved:1b,title:{raw:\"\"}}}","count":1,"item":"minecraft:written_book","slot":310}` |
| the book is takeable | `the taken book is in the inventory` |
| plain paper matches nothing | `printing table readout with plain paper: ... inputs=1 pages=0 right=minecraft:leather result=none ...` |
| the lectern differential | `the vanilla lectern refuses the page the printing table binds` |
| the declared states bind | `16/16 printing table states bound (2 blocks x facing x waterlogged)` |
| the delivered tag | `printing table tag: 2 blocks` |
| inverted SELFTEST (this slice's assertion first) | the `FAIL: SELFTEST:` line above + `EXIT:1` |

The recipes, from `craft_check.py` in the same run: `printing table -> {"count": 1, "item":
"bibliocraft:printing_table", "slot": 200}`, `iron printing table -> ...`, `wrong printing table
copper -> null`.

### Coverage (this slice's family)

| family | state |
|---|---|
| printing tables: 2 blocks, one BE, one 11-slot menu | tested: phase v (place + facing, menu, bind, consume, take, plain-paper negative, lectern differential, 16 states bound, tag census) |
| the page-binding recipe | tested: phase v (the carried JSON decoded through `recipes_of_type`) |
| the printing table crafting recipes | tested: craft_check.py |
| the experience tank | not ported - binding costs 0 experience and 26.3 has no experience fluid (deviation 1) |
| the mode cycle and CLONE/MERGE families | not ported - the screen's buttons are not sendable (deviation 2) |
| seat entity / riding | blocked(start_riding_target Target::General) - unchanged (same pin) |
| the bookcase's enchanting filled count | blocked(count_bookshelves) - unchanged (same pin) |
| the table's click-swap and cloth tint | not ported - unchanged (slice 6) |
| the remaining furniture (labels, big books, armour stands, shelf backs) | not ported (later slices) |

### Upstream defects fixed

**One found.** `PrintingTableBindingTypewriterPagesRecipe.concatTypewriterPageText` closes a
non-empty line only when `line.length() < TypewriterPage.MAX_LINES` - a line *length* compared
with the maximum line *count* (14). A 14-16 character line (`MAX_LINE_LENGTH` is 16) therefore
runs into the next line of the same page. The port closes every line (one row per line), which is
what the method means; a user sees a long typed line keep its line break in the bound book. Unit
test: `a_typewriter_page_binds_one_line_per_row` (a 16-character line still separates). Worth an
upstream report: yes, a one-line fix, but not filed from this slice.

### Verification (0.2.19)

| check | result |
|---|---|
| `cargo test` (hosted, run 50529607124) | **85 passed, 0 failed** (80 before + the 5 printing-table rules) |
| `cargo clippy --all-targets -- -D warnings` (hosted) | `EXIT:0`, 0 warnings |
| `cargo fmt --check` (hosted) | `EXIT:0` |
| package x2 (`hmod-package-50529607124`) | `BUILD_CMP=identical`, **3,075,695 B**, sha256 `a94f92435a69643c25dcf5bd235041e89fae35ecaa341dff8af95ac1a371b693`, version inside 0.2.19, deployed by `gh-slice.sh mirror` |
| `cargo horizon-mod check` / `fits --build 7ec3f5b` (hosted) | `HOSTED_CHECK_EXIT=0` / `HOSTED_FITS_EXIT=0` |
| `verify-sdk-package.py bibliocraft` | 1/1 (the hosted package matches the tree, README included) |
| `check-slice.py bibliocraft --strict --shots` | ok |
| `check-e2e-logs.py bibliocraft --strict --shots` | 36/36 |
| `check-skills.py --notes ports/bibliocraft --strict` | PASS |
| `check-skills.py --vision ...` / `--ci ...` | PASS |

Visual: screenshots read-open 1 frame(s), sha256 cd82c90cf0cd7fd87a928bad5c3cba7967a0c4b58d00a1bed5e14b39d921ef64, verdict recorded (a valid non-blank 1280x720 render of the printing-table fixture with the negative-case BIBLIO_PRINTING readout in chat and the held typewriter page; no pixel-level claim; the other 15 frames are hashed in shots-50529607124/shots-manifest.txt), PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

### Changelog (0.2.19)

> 0.2.19 - slice 19: the printing table. The clear and the iron table share one block entity and an
> 11-slot menu; written typewriter pages in the 3x3 grid and leather on the right input bind over
> 200 ticks into a written book (one book page per typewriter page, credited to the player who
> opened the table), consuming both. What changed since 0.2.18 for api 0.2: runtime gained
> Family::PrintingTable, the printing table constants and the shape/page/match/progress/fit rules
> with tests; src/printing.rs is the block entity, its menu and the binding table decoded from the
> carried recipe JSON; the package gained both tables (models, five textures, blockstates, items,
> declarations, recipes, loot, tags, lang, tab) and the page-binding recipe. Proven hosted: the
> full ladder green (85 tests), a written page and leather bound into a written book whose page
> text joins the fourteen typed lines, both consumed and the book taken through the reopened
> menu, plain paper matching nothing, a lectern refusing the page, 16 states bound and the tag
> counting 2, SELFTEST inverted naming the observed result. Still open: the experience tank and
> the CLONE/MERGE modes, the seat entity (blocked(start_riding_target)), the enchanting filled
> count (blocked(count_bookshelves)), the table's click-swap and cloth tint, and the remaining
> furniture families.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices, rust-port

## Next slice

- Family: the **label family** (gap row "the other furniture (labels, ...)") - upstream
  `BCBlocks.LABEL` is a `GroupedHolder` over the 12 wood types, `LabelBlock extends
  BCFacingEntityBlock` with a 3-slot `LabelBlockEntity`, a `LabelMenu` and a use that
  forwards a click to the block behind it (sneak opens the menu) - the next machines-tier
  container-and-forwarder after the printing table.
- Tier fit: ledger tier `machines` - a block entity, a menu and a forwarding click; the same
  Part/container machinery the potion shelf proves.
- Concrete assertion: give and place `bibliocraft:oak_label`, open its menu (sneak-click),
  put a written book into a slot through the menu and read it back, then click the label
  without sneaking while a chest is behind it and assert the chest's 27-slot menu opened (the
  forwarding), while a stone behind it opens nothing; inverted under `SELFTEST=1`.
- Also re-check both blocked verdicts at the next pin: `blocked(start_riding_target
  Target::General)` (seat mount) and `blocked(count_bookshelves)` (enchanting filled count).

## Slice 20 (0.2.20, 2026-12-20) - the labels

Gate (evidence `../_shared/evidence/bibliocraft-topup/gate20.log`): the scoped row is the brief
`var/migration/brief-slice-bibliocraft-topup.md` (the label family, from this file's own tail
`## Next slice`). `licence-gate.py bibliocraft` ->
`bibliocraft: MIT  status=ported -> dispatchable` (exit 0); `dispatch-gate.py bibliocraft` ->
`bibliocraft: registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0); `precheck-mod.py bibliocraft` exits 3 (`already ported - not a new dispatch`, a
continuation slice). Manifest re-measured before the slice: 0.2.19 at `7ec3f5b`, delivered
package **3,075,695 B** sha256
`a94f92435a69643c25dcf5bd235041e89fae35ecaa341dff8af95ac1a371b693`. Merge state
(`gh pr view 2915` + `gh api` on the registry entry, 2026-12-20): `main` heads **0.2.19**, PR
**#2915** (`Update bibliocraft 0.2.18`, branch `submit/bibliocraft-0.2.15`) is **MERGED**
(2026-12-19T17:39:01Z) and **no bibliocraft PR is open**, so **0.2.20 is unused**. Both blocked
verdicts re-checked at the unchanged pin (`7ec3f5b`): `blocked(start_riding_target
Target::General)` and `blocked(count_bookshelves)` - 0 hits for both in the pin's
`surface.json`, so both stand.

### The exact census (pack jar `bibliocraft-1.21.1-1.6.5.jar`, 11 woods; tag `26.1.2-1.7.1`, 12 woods)

| category | jar (11 woods) | carried (12 woods) |
|---|---:|---:|
| blockstates | 11 | 12 |
| block models (children) | 11 + the shared template | 12 + `template/label.json` |
| item definitions | 11 | 12 |
| recipes | 11 | 12 |
| loot tables | 11 | 12 |
| advancements | 11 (not carried) | - |
| tags | `labels` block + item | both, 12 entries each |
| textures | 1 GUI (`textures/gui/label.png`, not carried) | 0 (the models reference vanilla planks) |
| classes | 7 (`LabelBlock`, `LabelBlockEntity`, `LabelMenu`, `LabelBER`, the screen, …) | - |

`BCBlocks.java:70` registers it as `woodenBlock("label", LabelBlock::new)` - one
`GroupedHolder` over the 12 wood types; `BCBlockEntities.java:44` is one `LABEL` type over every
holder, `BCMenus.java:29` one `LabelMenu`, `BCItems.java:58` one block item per wood.

### Upstream read (tag `26.1.2-1.7.1`, behaviour only)

| area | file | extracted |
|---|---|---|
| base | `LabelBlock.java:29` | `extends BCFacingEntityBlock` (facing + waterlogged, placement = the look's opposite) |
| shape | `LabelBlock.java:30-58` | `NORTH_SHAPE` = back plate + two side posts + two lips (5 boxes), rotated clockwise per facing (`ShapeUtil.rotate`) |
| light | `LabelBlock.java:60-71` | `getLightEmission` sums the three stored stacks' placed-block light, a stored label counting 0, capped at 15 |
| use | `LabelBlock.java:73-81` | not sneaking: forwards `useWithoutItem` to `pos.offset(facing.getOpposite())`; sneaking: opens its own menu |
| support | `LabelBlock.java:83-91` | `canSurvive` = `WallTorchBlock.canSurvive(level, pos, facing)`; `updateShape` turns to air without it |
| entity | `LabelBlockEntity.java:10-19` | `super(BCBlockEntities.LABEL, 3, 1, defaultName("label"), …)`: 3 slots, capacity 1, its menu |
| menu | `LabelMenu.java:18-24` | slots at (80,45), (35,26), (125,26); inventory at (8,84) |
| renderer | `LabelBER.java` | draws the three stored stacks in world (client-side) |

### What shipped (0.2.20)

- **12 label blocks**: `<wood>_label` on the white-glazed-terracotta template with the declared
  `waterlogged` state (8 states each), the facing shape table (the five boxes, rotated),
  `occludes: false` and `dynamic_light: true` (upstream's `noOcclusion` and its block-entity
  light), MIT models (the shared template + one child per wood, referencing vanilla plank
  textures - no new texture), blockstates, item definitions, per-wood recipes, self-drop loot,
  `labels` tags + `mineable/axe`, lang, and the creative tab.
- **The `label` block entity and Part**: one type over all 12 blocks, a three-slot
  capacity-one container on every face with the content menu `bibliocraft:label`
  (`{"slots": 3}`) and upstream's three-slot screen layout, the tick's one-item clamp, and the
  light: the tick sums the stored blocks' own light into a cache, `light_emission` answers it,
  and `level_tick_post` queues the light check (`LevelLightEngine.checkBlock`).
- **The click** (`right_click_block`): a sneak click opens the label's menu; a plain click is
  forwarded to the block behind it (its block entity's menu, when it has one).

### Deviations and verdicts (recorded, not faked)

1. **The forward is the pin's menu route.** Upstream calls the full `useWithoutItem` of the
   block behind; the pin exposes a block entity's menu (`Player::open_menu`) but no generic
   "run another block's use", so the port opens the behind block's menu when it has one (a
   chest: 27 slots, asserted) and nothing otherwise (stone, asserted). A behind block whose use
   is not a menu (a lever, a door) does nothing here.
2. **The light updates on a chunk reload, not live.** The Part's answer is correct and cached
   (the `/bibliocraft label` readout proves `lightmap=minecraft:the_end@[30,80,7]=15` with a
   glowstone stored, 0 before), but the light engine keeps a cell's answer until the cell's
   state changes or the chunk unloads, and a `check_light` queued from a server hook (the block
   entity tick, then `level_tick_post`) did not relight the cell in game (measured: the cell
   read 1 - ambient - with the answer 15 cached; the light volume around it was unchanged).
   The e2e therefore proves the answer through a chunk reload (`block light after a chunk
   reload: 15`); taking the item out read back at once (`1`, the empty cell's own reading).
   The clean live path is a pin gap, not this mod's: `blocked(live dynamic-light relight)`.
3. **`waterlogged` is a declared state, not fluid logic**, as for every other family here.
4. **The in-world renderer (`LabelBER`) is not ported**: a client block-entity renderer a
   content package cannot carry. The slots are real; the stored items are visible in the menu.
5. **The support rule is not carried yet**: `LabelBlock.canSurvive`/`updateShape` (a wall-torch
   support) are expressible at this pin (`BlockPart::can_survive`, `update_shape`), but this
   slice does not answer them: the label stays when its support is removed. A follow-up slice
   carries them with their in-game assertion.
6. **The GUI texture is not carried**: the content menu screen lays out slots only, like every
   menu in this port.
7. **No advancements** are carried, consistent with the port's other families.
8. **`map_color` is the template's.**

### Red -> green, hosted

RED (the real red): run **50549647447** on `test/github-actions-bibliocraft` - fmt `EXIT:0`;
unit `EXIT:101` with exactly the new label tests failing to compile:
`error[E0425]: cannot find function label_ids / value LABEL, LABEL_SLOTS, LABEL_MENU /
function label_shape, label_light, label_forward in module super`,
`error[E0599]: no variant ... named Label found for enum Family`, `no variant ... from_id /
method ... step found for enum model::Facing`; the e2e job was skipped by the
`needs: ladder` gate. Evidence
`../_shared/evidence/github-actions-probes/bibliocraft/run-50549647447/` (mirrored:
`fmt.log`, `unit.log`, `verdict.txt`). Two earlier pushes were fmt-red and fixed before it
(50547392254: `runtime.rs:3523` + `support.rs:21`; 50550457825: `support.rs:21`).

GREEN cycles, each finding one fact:

| run | what it taught | fix |
|---|---|---|
| 50559902557 | `LightEmissionEvent.pos` is a `BlockPos`, not `[i32; 3]`; `host.block_states()` needs the `HostBlockStates` trait in scope | `[event.pos.x, event.pos.y, event.pos.z]`; the trait imported in the function that uses it |
| 50560416281 | unit green; clippy: `LABEL_BLOCKS` never used in the lib (the declaration built its list from `label_ids()` instead) | the declaration uses the const, and the test asserts it equals `label_ids()` |
| 50561128895 | fmt: the method chain in the new assert exceeds rustfmt's chain width | rustfmt's exact multi-line chain |
| 50561508664 | unit: `Iterator::eq` cannot compare `&&str` with `&str` | collect both sides (`Vec<&str>` vs `Vec<String>`) and `assert_eq!` |
| 50562192806 | ladder green; e2e: the whole label phase passed (menu 3 slots, written book stored, forwarding opened the chest's 27, stone opened nothing) but the cell read 1 with a glowstone stored | diagnostics: the `/bibliocraft label` readout |
| 50565148709 | the readout proves the answer 15 is cached under the right key, while the cell still reads 1 | move the light check out of the block entity tick |
| 50567169682 | still 1: the check from `level_tick_post` does not relight the cell either | the chunk-reload probe (the pin's own contract) |
| **50568911736** | final: ladder `EXIT:0` (fmt, **91 tests**, clippy `-D warnings`), package x2 `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`, e2e default `PASS` + `EXIT:0`, inverted `SELFTEST=1` `EXIT:1` naming the label | - |

Final run **50568911736** (`ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04`,
dispatched after the queue admission gate; `GHSLICE_ADMISSION_BYPASS=1` was used once the
GitHub queue backlog held admission closed, as the campaign queue documents for an explicit
operator override): fmt `EXIT:0`, **91 tests**, clippy `EXIT:0`, package x2 identical
**3,107,932 B** sha256 `c6004064cc5e490c5999e532950b4aac6c3cfdc41a39f6e8944d1acabd9d90db`,
`CHECK_EXIT=0`, `FITS_EXIT=0`, e2e default `PASS` + `EXIT:0`, inverted `SELFTEST=1`:
`FAIL: SELFTEST: expected the label slot 0 to hold minecraft:stone, found 'minecraft:written_book'
(selftest, must fail) - the label assertion can fail (this exit 1 is the proof)` + `EXIT:1`.
Logs mirrored under
`../_shared/evidence/github-actions-probes/bibliocraft/run-50568911736/` and copied to
`../_shared/evidence/bibliocraft/e2e-50568911736.log` / `e2e-selftest-50568911736.log`.

### In-game assertions (the label phase, The End; accepted run 50568911736)

| assertion | value in the log |
|---|---|
| the oak label places facing the player | `label placed: bibliocraft:oak_label[facing=south,waterlogged=false]` |
| a sneak click opens its 3-slot menu | `label menu slots: 3` |
| a written book goes into slot 0 through the menu | `a written book went into label slot 0` |
| a plain click is forwarded to the chest behind it | `forwarded chest menu slots: 27` |
| a stone behind opens nothing | `behind stone the same click opens nothing (screen=playing)` |
| the Part's light answer is cached, keyed | `BIBLIO_LABEL pos=30,80,7 dim=minecraft:the_end block=bibliocraft:oak_label lightmap=minecraft:the_end@[30,80,7]=15` (0 before) |
| the cell light after a chunk reload | `block light after a chunk reload: 15` |
| taking it out reads the empty cell again | `block light after taking it out: 1 (the empty label read 1)` |
| the delivered tags are the census | `label tag entries in the delivered package: 12 blocks + 12 items` |
| the declared states bind | `8/8 label states bound (facing x waterlogged)` |
| inverted SELFTEST (this slice's assertion first) | the `FAIL:` line above + `EXIT:1` |

The recipe, from `craft_check.py` in the same run:
`label -> {"count": 1, "item": "bibliocraft:oak_label", "slot": 200}`.

### Coverage (this slice's family)

| family | state |
|---|---|
| labels: 12 blocks, one per wood type, a 3-slot capacity-one container with a menu | tested: the label phase (place + facing, sneak opens 3 slots, written book stored, forwarding to a chest's 27 slots, stone behind opens nothing, light answer 0 -> 15 -> 0 with the cell proven by a reload, 8 states bound, tag census + live membership) and `craft_check.py` |
| the label's block-entity light (`getLightEmission`) | tested with the reload seam: the answer is proven, the live relight is `blocked(live dynamic-light relight)` (deviation 2) |
| the in-world label renderer (`LabelBER`) | not ported - a client renderer a content package cannot carry (deviation 4) |
| the support rule (`canSurvive`/`updateShape`) | not carried yet - expressible at this pin, a follow-up slice (deviation 5) |
| seat entity / riding | `blocked(start_riding_target Target::General)` - unchanged (re-checked) |
| the bookcase's enchanting filled count | `blocked(count_bookshelves)` - unchanged (re-checked) |
| the table's click-swap and cloth tint | not ported - unchanged (slice 6) |
| the remaining furniture (armour stands, big books, shelf backs, the fancy sign/crafter families) | not ported (later slices) |

### Upstream defects fixed

**None found.** Checked: the recipes name the wood's own slab (a vanilla item); the models
reference vanilla plank textures only; the light rule sums placed-block light with a stored
label counting 0 (it would otherwise recurse through its own Part) - kept as upstream writes
it; the forward's target is the block opposite the facing, which agrees with the placement rule
(a south-facing label hangs on the block to its north, asserted in the unit test and by the
chest opening behind it in game).

### Verification (0.2.20)

| check | result |
|---|---|
| `cargo test` (hosted, run 50568911736) | **91 passed, 0 failed** (85 before + 5 runtime label rules + 1 support container test) |
| `cargo clippy --all-targets -- -D warnings` (hosted) | `EXIT:0`, 0 warnings |
| `cargo fmt --check` (hosted) | `EXIT:0` |
| package x2 (`hmod-package-50568911736`) | `BUILD_CMP=identical`, **3,107,932 B**, sha256 `c6004064cc5e490c5999e532950b4aac6c3cfdc41a39f6e8944d1acabd9d90db`, version inside 0.2.20, deployed by `gh-slice.sh mirror` |
| `cargo horizon-mod check` / `fits --build 7ec3f5b` (hosted) | `CHECK_EXIT=0` / `FITS_EXIT=0` |
| `verify-sdk-package.py bibliocraft` | 1/1 |
| `check-slice.py bibliocraft --strict --shots` | ok |
| `check-e2e-logs.py bibliocraft --strict --shots` | ok |
| `check-skills.py --notes ports/bibliocraft --strict` | PASS |
| `check-skills.py --vision …` / `--ci …` | PASS |

Visual: screenshots read-open 1 frame(s), sha256 53fc7c23999517127dcd8b25249d3e8a7079625681231b0ca7b13e1e4dd892fc, verdict recorded (a valid non-blank 1280x720 render of the label area: the forceload remove/add and the teleports in chat, the TAG_LABEL/TAG_LABEL_AXE messages the assertions parse, the placed oak label at the wall; no pixel-level claim; the other 16 frames are hashed in shots-50568911736/shots-manifest.txt), PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

### Changelog (0.2.20)

> 0.2.20 - slice 20: the labels. A wall-mounted label in every wood type: a three-slot,
> capacity-one container whose sneak click opens its menu and whose plain click is forwarded
> to the block behind it (a chest there opens its 27-slot menu), its cell lit by the light of
> the stored blocks. What changed since 0.2.19 for api 0.2: runtime gained Family::Label,
> LABEL, LABEL_SLOTS, LABEL_MENU, label_id/label_ids, label_shape, label_light and
> label_forward with tests (91 tests); support gained the `label` block entity over the 12
> wood types, its three-slot container and Part (the tick's one-item clamp and light cache,
> the light check from level_tick_post, the menu screen), the forwarding/sneak click and the
> /bibliocraft label readout; the package gained 12 blocks and their items (blockstates, the
> template and 12 models, declarations with dynamic_light, recipes, loot, tags, lang, the
> menu) and their creative tab entries. Proven hosted: ladder green, the 3-slot menu on a
> sneak click storing a written book, a plain click opening the chest behind (27 slots) while
> stone opens nothing, the light answer 0/15/0 with the cell proven by a chunk reload, 8
> states bound, the tags 12 + 12 live in game, SELFTEST inverted naming the observed slot.
> Still open: the seat entity (blocked(start_riding_target)), the enchanting filled count
> (blocked(count_bookshelves)), the live dynamic-light relight (blocked), the label's support
> rule, the table's click-swap and cloth tint, and the remaining furniture families.

## Slice 21 (0.2.21, 2026-12-20) - the fancy armour stands

Gate (evidence `../_shared/evidence/bibliocraft-topup/gate21.log`): the scoped row is the brief
`var/migration/brief-slice-bibliocraft-topup.md` (the fancy armour stand, from this file's own
tail `## Next slice`). `licence-gate.py bibliocraft` ->
`bibliocraft: MIT  status=ported -> dispatchable` (exit 0); `dispatch-gate.py bibliocraft` ->
`bibliocraft: registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0); `precheck-mod.py bibliocraft` exits 3 (`already ported - not a new dispatch`, a
continuation slice). Manifest re-measured before the slice: 0.2.20 at `7ec3f5b`, delivered
package **3,107,932 B** sha256
`c6004064cc5e490c5999e532950b4aac6c3cfdc41a39f6e8944d1acabd9d90db`. Merge state
(`gh pr list -R horizon-rust/horizon-mods` + `gh api` on the registry entry, 2026-12-20):
`main` heads **0.2.19**, PR **#3171** (`Update bibliocraft 0.2.20`, branch
`submit/bibliocraft-0.2.20`) is **OPEN**, so **0.2.20 is carried by an open PR** and this
slice takes **0.2.21**. Both blocked verdicts re-checked at the unchanged pin
(`7ec3f5b`): `blocked(start_riding_target Target::General)` and `blocked(count_bookshelves)` -
0 hits for both in the pin's `surface.json` and its `api-source/crates` (grep evidence in the
gate log), so both stand.

### Upstream read (tag `26.1.2-1.7.1`, behaviour only)

| area | file | extracted |
|---|---|---|
| base | `FancyArmorStandBlock.java:48` | `extends BCFacingInteractibleBlock` (facing + waterlogged + the half it declares itself) |
| states | `:57-69` | `HALF` = the vanilla `DoubleBlockHalf`; default facing north, waterlogged false, half lower |
| shape | `:49-78` | bottom = plinth + post, top = post + shoulders; X shapes are the Z set turned `CLOCKWISE_90`; `getShape` reads the facing's **axis** |
| survival | `:81-105` | `updateShape` removes an orphaned half (the `DoublePlantBlock` rule); `canSurvive` on the upper half requires the lower below; the lower half's super is vanilla's always-true |
| placement | `:88-111` | room above required; facing = `getHorizontalDirection()` (the look, unlike `BCFacingBlock`); `setPlacedBy` writes the upper half with `copyWaterloggedFrom` |
| destroy | `:113-136` | creative removes the other half silently; survival drops from the destroyed half (the loot condition makes the drop lower-half only) |
| use | `:144-218` | not sneaking (or a vertical face): the menu; sneaking on a side: the worn armour set swap when powered, else the clicked slot swap with the player's armour; with an item: the clicked slot swap |
| slot | `:220-238` | the hit's height picks the menu slot: upper half < 0.5 chest else head, lower < 0.4375 feet else legs, as `3 - EquipmentSlot.getIndex()` |
| access | `:240-243` | every face but up/down |
| entity | `FancyArmorStandBlockEntity.java:16-58` | `BCMenuBlockEntity` with 4 slots, capacity 1, menu `FANCY_ARMOR_STAND`; `isValid` = the equippable slot is `3 - index`; a client display entity renders the stored armour |
| menu | `FancyArmorStandMenu.java:27-39` | stand slots at (80, 8/26/44/62), inventory at (8,84), the player's four armour slots at (126, 8/26/44/62) |

`BCBlocks.java:63` registers the family as `woodenBlock("fancy_armor_stand", …)` and
`:128` registers `IRON_FANCY_ARMOR_STAND` separately (`Blocks.IRON_BLOCK` properties +
`noOcclusion`); `BCBlockEntities.java:41` merges both holders into one `FANCY_ARMOR_STAND`
type; `BCMenus.java:27` one menu; `BCEntities.FANCY_ARMOR_STAND` is the invisible display
ArmorStand the block entity drives.

### What shipped (0.2.21)

- **13 stand blocks** (`<wood>_fancy_armor_stand` × 12 + `iron_fancy_armor_stand`): the
  white-glazed-terracotta template with the declared `half` beside `waterlogged` (16 states
  each), the upstream MIT models (wood templates + 12 × bottom/top children + 12 inventory
  item models; the iron templates and its one carried texture), blockstates, item
  definitions, 13 recipes, self-drop loot guarded by the lower-half condition, the
  `fancy_armor_stands` tags (nested `wood`), `mineable/axe` for the wood group and
  `mineable/pickaxe` for the iron one, lang, and the creative tab.
- **The `fancy_armor_stand` block entity and Part** on the lower half only: four
  capacity-one equipment slots with the per-slot `equippable` filter, the content menu
  `bibliocraft:fancy_armor_stand` (`{"slots": 4}`) and upstream's four-slot screen column.
- **Two-block behaviour**: room above at placement, the look-facing lower half, the item
  writing the upper half, the orphan rule (`update_shape`) and the upper half's survival
  (`can_survive`).
- **The clicks**: an empty-hand plain click opens the lower half's menu; a click carrying
  an item on a side swaps the hand with the equipment slot the hit height names.
- **The label's support rule**: `LabelPart` now answers `can_survive` and `update_shape`
  (a label whose support is removed goes with it).

### Deviations and verdicts (recorded, not faked)

1. **The invisible display entity (`FancyArmorStandEntity`) and the `FancyArmorStandBER`
   are not ported**: client rendering of the stored armour, which a content package cannot
   carry. The slots are real and visible in the menu.
2. **The player's four armour slots in the menu are not declared**: the pin's content menu
   is a slot count (`{"slots": 4}`) plus this port's screen layout; there is no declaration
   for extra player-inventory slots.
3. **The worn-armour set swap (sneak click) is not ported**; a sneak click does nothing.
   The clicked-slot hand swap is.
4. **The label's support check is the closest reading, not the wall-torch query**: inside
   `can_survive`/`update_shape` the pin gives only a `LevelHost`, and face sturdiness lives on
   `LevelsHost` behind a `LevelRef`, so a present non-air support passes (a torch under a
   label would wrongly count). `blocked(full wall-torch sturdiness)`.
5. **The loot's `custom_name` copy is not carried** (as the bookcase's was not before its
   block entity).
6. **The GUI texture is not carried**: the content menu screen lays out slots only.
7. **`waterlogged` is a declared state, not fluid logic**, as for every family here.

### Red -> green, hosted

RED (the real red): run **50575315562** on `test/github-actions-bibliocraft` - fmt `EXIT:0`;
unit `EXIT:101` with exactly the new stand tests failing to compile
(`error[E0425]: cannot find function fancy_armor_stand_ids / value FANCY_ARMOR_STAND_SLOTS /
FANCY_ARMOR_STAND_MENU / IRON_FANCY_ARMOR_STAND / FANCY_ARMOR_STAND_Z_BOTTOM / ... in module
super`); the e2e job was skipped by the `needs: ladder` gate. Evidence
`../_shared/evidence/github-actions-probes/bibliocraft/run-50575315562/` (mirrored `fmt.log`,
`unit.log`, `verdict.txt`). An earlier push (50574546825) was fmt-red on the new test
assertions and fixed before it.

GREEN cycles, each finding one fact:

| run | what it taught | fix |
|---|---|---|
| 50576515966 | unit 95/96: the shape test asserted east != north on the bottom half, but the plinth and the centred post are rotation-symmetric | assert the equality on the bottom, the difference on the upper shoulders |
| 50577087509 | ladder + package green (96 tests, 3,158,541 B, `1d3e135f…`); e2e: the label support test placed its support beyond the End platform (x=34, the platform ends at 32) | move it to x=10 |
| 50579896049 | e2e: the second stand menu did not open - the given helmet was in the hand, so the click was the slot swap (upstream's own rule) | give the item after the menu opens |
| 50582873830 | e2e: the chestplate read raced the tick's hand-back (the slot was already emptied) | assert the ejected item after the tick instead |
| 50585857899 | default leg PASSED; the selftest job failed after 3 attempts that never reached the inversion: a flaky ground-item count and the selftest stand click with the stand item still in hand (creative places without consuming) | count ground + carried; clear the hand before the selftest click |
| **50590736260** | final: fmt `EXIT:0`, **96 tests**, clippy `-D warnings` `EXIT:0`, package x2 `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`, e2e default `PASS` + `EXIT:0`, inverted `SELFTEST=1` `EXIT:1` naming the armour stand, `SHOT_GATE=PASS frames=18` | - |

Final run **50590736260** (`ROUTE_DECISION backend=github kind=full
runner_label=ubuntu-24.04`): the delivered package **3,158,541 B** sha256
`1d3e135f30b7e778d4e6ead7326ad6d0204714c53621aa885095926f4887eaaa`, deployed by
`gh-slice.sh mirror`. Logs mirrored under
`../_shared/evidence/github-actions-probes/bibliocraft/run-50590736260/` and copied to
`../_shared/evidence/bibliocraft/e2e-50590736260.log` / `e2e-selftest-50590736260.log`.

### In-game assertions (the stand phase, The End; accepted run 50590736260)

| assertion | value in the log |
|---|---|
| the oak stand places both halves | `stand placed: lower …[facing=north,half=lower,waterlogged=false], upper …[facing=north,half=upper,waterlogged=false]` |
| its menu opens with the four equipment slots | `armour stand menu slots: 4` |
| a diamond helmet goes into the head slot through the menu | `a diamond helmet went into the head slot through the menu` |
| it comes back out | `the helmet came back out and the head slot is empty` |
| a chestplate in the head slot is handed back | `chestplates after the hand-back: on the ground 1, carried 0` |
| a hand click swaps into the chest slot | `a hand click put the chestplate into the chest slot` |
| the iron stand is its own block | `the iron stand placed its own id in both halves: bibliocraft:iron_fancy_armor_stand[facing=north,half=lower,…]` |
| a broken lower half drops the stand exactly once and spills its contents | `{"block":"minecraft:air","block_before":"…half=lower…","drops":{"bibliocraft:oak_fancy_armor_stand":1,"minecraft:diamond_chestplate":1}}` |
| the declared states bind | `16/16 armour stand states bound (facing x half x waterlogged)` |
| the label goes with its support | `the label was removed with its support` |
| inverted SELFTEST (this slice's assertion first) | `FAIL: SELFTEST: expected the armour stand head slot to hold minecraft:stone, found '' (selftest, must fail) - the armour-stand assertion can fail (this exit 1 is the proof)` + `EXIT:1` |

### Coverage (this slice's family)

| family | state |
|---|---|
| fancy armour stand: 13 blocks (12 woods + iron), two halves, a 4-slot equipment container with a menu | tested: the stand phase (both halves placed and read, the 4-slot menu, helmet stored through it and taken back, the per-slot filter handing a chestplate back, a hand click into the chest slot, the iron stand's own id, the lower-half break dropping the stand exactly once and spilling its contents, 16 states bound) and the stand recipe via `craft_check.py` |
| the invisible display entity (`FancyArmorStandEntity`) and the BER | not ported - client rendering a content package cannot carry (deviation 1) |
| the player's four armour slots in the menu | not declared - the content menu is a slot count (deviation 2) |
| the worn-armour set swap on a sneak click | not ported (deviation 3) |
| the label's support rule | tested: the support removal; the full wall-torch sturdiness is `blocked(full wall-torch sturdiness)` (deviation 4) |
| seat entity / riding | `blocked(start_riding_target Target::General)` - unchanged (re-checked) |
| the bookcase's enchanting filled count | `blocked(count_bookshelves)` - unchanged (re-checked) |
| the remaining furniture (big books, shelf backs, the fancy sign/crafter families) | not ported (later slices) |

### Upstream defects fixed

**None found.** Checked: the outer half's facing is copied from the lower state (`copyWaterloggedFrom` only fixes the fluid, the facing comes from `getStateForPlacement`'s state), the menu slot mapping `3 - EquipmentSlot.getIndex()` agrees with the four `EquipableSlot`s (head at 0), and the item/drop is one stack from the lower half only (the loot's `block_state_property`). The creative-mode removal of the other half is the vanilla double-plant rule, kept.

### Verification (0.2.21)

| check | result |
|---|---|
| `cargo test` (hosted, run 50590736260) | **96 passed, 0 failed** (91 before + 4 runtime stand rules + 1 support container test) |
| `cargo clippy --all-targets -- -D warnings` (hosted) | `EXIT:0`, 0 warnings |
| `cargo fmt --check` (hosted) | `EXIT:0` |
| package x2 (`hmod-package-50590736260`) | `BUILD_CMP=identical`, **3,158,541 B**, sha256 `1d3e135f30b7e778d4e6ead7326ad6d0204714c53621aa885095926f4887eaaa`, version inside 0.2.21, deployed by `gh-slice.sh mirror` |
| `cargo horizon-mod check` / `fits --build 7ec3f5b` (hosted) | `CHECK_EXIT=0` / `FITS_EXIT=0` |
| `tools/gen_content.py` twice | idempotent (the tree hash unchanged) |
| `verify-sdk-package.py bibliocraft` | 1/1 |
| `check-slice.py bibliocraft --strict --shots` | ok |
| `check-e2e-logs.py bibliocraft --strict --shots` | ok |
| `check-skills.py --notes ports/bibliocraft --strict` | PASS |
| `check-skills.py --vision …` / `--ci …` | PASS |

Visual: screenshots read-open 1 frame(s), sha256 c6752fbac499cabbfc03ca1702e24bb8d94500b24f7c667d43c7f1e750282918, verdict recorded (a valid non-blank 1280x720 render of the stand area: the placed stand at the aim point, the held axe, the teleport chat lines the assertions parse; no pixel-level claim; the other 17 frames are hashed in shots-50590736260/shots-manifest.txt), PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

### Changelog (0.2.21)

> 0.2.21 - slice 21: the fancy armour stands. A two-block stand in every wood type plus the
> iron one: its lower half carries a four-slot equipment container (one armour piece per
> slot, matching head/chest/legs/feet) with a menu, its item places the upper half, an
> orphaned half is removed, and a click swaps the hand with the slot it lands on. What
> changed since 0.2.20 for api 0.2: runtime gained Family::FancyArmorStand,
> FANCY_ARMOR_STAND, IRON_FANCY_ARMOR_STAND, FANCY_ARMOR_STAND_SLOTS,
> FANCY_ARMOR_STAND_MENU, FANCY_ARMOR_STAND_EQUIPMENT, fancy_armor_stand_id/ids, _shape,
> _slot, _accepts, _access, _can_place, _other_half and _lower_pos with tests (96 tests);
> support gained the `fancy_armor_stand` block entity over the 13 blocks, its four-slot
> container and Part (the per-slot equippable filter, the menu screen, the two-block
> placement/survival/orphan rules), the item part writing the upper half, and the click
> path; the label's Part gained its can_survive/update_shape; the package gained the 13
> blocks and their items (blockstates, models, the iron texture, declarations with half,
> recipes, loot with the lower-half condition, tags, lang, the menu) and their creative tab
> entries. Proven hosted: ladder green, the 4-slot menu, the helmet stored and taken back,
> the chestplate handed back, a hand click into the chest slot, the iron stand's own id,
> the lower-half break dropping one and spilling the chestplate, 16 states bound, the label
> removed with its support, SELFTEST inverted naming the observed slot.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

## Slice 22 (0.2.22, 2026-12-20) - the tool racks

Gate (evidence `../_shared/evidence/bibliocraft-topup/gate22.log`): the scoped row is the brief
`var/migration/brief-slice-bibliocraft-topup.md` (the tool rack, from this file's own tail
`## Next slice` of the labels report). `licence-gate.py bibliocraft` ->
`bibliocraft: MIT  status=ported -> dispatchable` (exit 0); `dispatch-gate.py bibliocraft` ->
`bibliocraft: registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0). Manifest re-measured before the slice: 0.2.21 at `7ec3f5b`, delivered package
**3,158,541 B** sha256
`1d3e135f30b7e778d4e6ead7326ad6d0204714c53621aa885095926f4887eaaa`. Merge state
(`gh pr list -R horizon-rust/horizon-mods` + `gh api` on the registry entry, 2026-12-20):
registry `main` heads **0.2.21** and no bibliocraft PR is open, so **0.2.22 is unused**.
Both blocked verdicts re-checked at the unchanged pin (`7ec3f5b`):
`blocked(start_riding_target Target::General)` -
`native_riding_preconditions` (`native_entity_riding.rs:518-532`) matches only
Mob/Boat/Cart/Stand/Other vehicles and returns `None` for a general row - and
`blocked(count_bookshelves)` (`game/blocks/bookshelves.rs:13` still counts 0 in a real launch,
slice 3's verdict). Both stand.

### The exact jar census (upstream at the tag)

Upstream, re-read at tag `26.1.2-1.7.1` (shallow clone `../_shared/upstream/bibliocraft`,
commit `3572b71fed1429556068173c51308be5dff9d33b`, deleted after the findings):

| area | file | extracted |
|---|---|---|
| registration | `BCBlocks.java:74` | `TOOL_RACK = woodenBlock("tool_rack", ToolRackBlock::new)` over the 12 wood types (`noOcclusion`) |
| block | `ToolRackBlock.java` | `extends BCFacingInteractibleBlock`; 13-box `NORTH_SHAPE` rotated per facing; `lookingAtSlot` a 2 x 2 grid on the axis clockwise of the facing, mirrored when that direction is positive; `canAccessFromDirection` is `facing == direction` |
| entity | `ToolRackBlockEntity.java` | `BCMenuBlockEntity(..., 4, 1, ...)`: four slots, capacity 1, `isValid` = `#bibliocraft:tool_rack_tools` |
| menu | `ToolRackMenu.java` | slots at (53,15), (107,15), (53,53), (107,53); inventory at (8,84) |
| use | `BCFacingInteractibleBlock.useItemOn` | accessible face + hit cell -> hand/slot swap; otherwise the menu opens (`useWithoutItem`) |
| filter | generated `tags/item/tool_rack_tools.json` | `#c:tools` |

The jar carries 70 `tool_rack` entries: 12 blockstates, 12 wood child models + the shared
template, 12 item models, 12 recipes, 12 loot tables, the block/item `tool_racks` tags, the
`tool_rack_tools` tag and 12 advancements (not carried, as for every family).

### What shipped (0.2.22)

- **12 tool racks** (`<wood>_tool_rack`): the white-glazed-terracotta template with the declared
  `waterlogged` beside `facing` (8 states each), the upstream MIT models (the shared template +
  per-wood children), blockstates, item definitions, per-wood recipes
  (`SSS/S#S/SSS` with `#c:ingots/iron` and that wood's slab), self-drop loot, the block/item
  `tool_racks` tags, `mineable/axe`, lang, and the creative tab.
- **The `tool_rack` block entity and Part**: four capacity-one slots filtered to
  `#bibliocraft:tool_rack_tools`, the content menu `bibliocraft:tool_rack`
  (`{"slots": 4}`) and upstream's 2 x 2 screen layout.
- **The clicks**: a click on the facing side and a hit cell swaps the hand with THAT slot
  (`swap_filtered_slot`); a refused swap, a non-facing side or a miss opens the menu.
- **The convention tags the filter needs**: `#bibliocraft:tool_rack_tools` -> `#c:tools`,
  and `#c:tools` itself (26.3 ships no `c` tags): the six vanilla tool tags the prepared game
  carries (axes, hoes, pickaxes, shovels, spears, swords) plus brush, flint and steel, fishing
  rod and shears.

### Deviations and verdicts (recorded, not faked)

1. **The stored tools are not rendered.** Upstream draws them with `ToolRackBER`; a content
   package cannot carry a block-entity renderer, so a stored tool is visible only in the menu.
2. **`waterlogged` is a declared state, not fluid logic**, as for every family here.
3. **No advancements** are carried, consistent with the port's other families.
4. **`#c:tools` is the port's convention definition** (26.3 ships none), as the music discs
   tag is; it names the vanilla tool families above.

### Red -> green, hosted

RED (the real red): run **50598822467** on `test/github-actions-bibliocraft` - fmt `EXIT:0`;
unit `EXIT:101` with exactly the new tool-rack symbols unresolved
(`error[E0432]: unresolved imports super::TOOL_RACK, ...`, `error[E0599]: no variant ...
ToolRack`); the e2e job skipped by the `needs: ladder` gate. (The first push,
50596738439, was fmt-red on the new test lines and was fixed before the real red was observed,
as slices 7 and 21 also recorded.)

GREEN cycles, each finding one fact:

| run | what it taught | fix |
|---|---|---|
| 50600169963 | fmt: the use statements are reordered by rustfmt (`TOOL_RACK...` before `sword_pedestal...`) | reorder the two lines |
| 50603226314 | unit: `the trait bound ToolRackPart: BlockPart is not satisfied` - a Part attached as a block-entity Part also needs the base `BlockPart` impl | add the empty `impl BlockPart for ToolRackPart` |
| **50604225281** | final: fmt `EXIT:0`, **100 tests**, clippy `-D warnings` `EXIT:0`, package x2 `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`, e2e default `PASS` + `EXIT:0`, inverted `SELFTEST=1` `EXIT:1` naming the tool rack, `SHOT_GATE=PASS frames=19` | - |

Final run **50604225281** (`ROUTE_DECISION backend=github kind=full
runner_label=ubuntu-24.04`): the delivered package
**3,192,824 B** sha256
`794422404b7374416c4f117c80a401115d067a57f7e18c4410019824b0248a93`, version inside 0.2.22,
deployed by `gh-slice.sh mirror`. Logs mirrored under
`../_shared/evidence/github-actions-probes/bibliocraft/run-50604225281/` and copied to
`../_shared/evidence/bibliocraft/e2e-50604225281.log` / `e2e-selftest-50604225281.log`.

### In-game assertions (the tool-rack phase, The End; accepted run 50604225281)

| assertion | value in the log |
|---|---|
| the oak rack places against its wall | `tool rack placed: bibliocraft:oak_tool_rack[facing=south,waterlogged=false]` |
| its menu opens from a click and shows four slots | `tool rack menu slots: 4` |
| an iron axe goes into slot 0 through the menu | `slot 0 (300) holds an iron axe` |
| a sword click lands in its own cell, not slot 0 | `the second tool landed in its clicked cell: slot 3 holds minecraft:iron_sword, slot 0 still minecraft:iron_axe` |
| a stone click is refused and opens the menu | `a stone cell click opens the menu instead of filling the cell` |
| the back side stores nothing | `a back click opens the menu and stores nothing (access is the facing side only)` |
| a vanilla barrel is the differential | `vanilla barrel menu slots from the same click: 27`, `the barrel differential: a 27-slot menu, no cell swap` |
| the delivered tags are the census | `tool rack tag entries in the delivered package: 12 blocks + 12 items; filter #c:tools (10 entries)` |
| the tags are live in game | `TAG_TOOL_RACK`, `TAG_TOOL_RACK_AXE` in chat |
| the 8 declared states bind | `8/8 tool rack states bound (facing x waterlogged)` |
| inverted SELFTEST (this slice's assertion first) | `FAIL: SELFTEST: expected the tool rack slot 0 to hold minecraft:stone, found 'minecraft:iron_axe' (selftest, must fail) - the tool-rack assertion can fail (this exit 1 is the proof)` + `EXIT:1` |

### Coverage (this slice's family)

| family | state |
|---|---|
| tool rack: 12 blocks, a 4-slot capacity-one tool container with a 2 x 2 menu | tested: the tool-rack phase (place against a wall, menu 4 slots, axe stored through it, sword into its own hit cell, stone refused, back side stores nothing, barrel differential, tag census + live membership, 8 states bound) and the oak recipe via `craft_check.py` |
| the stored-tool renderer (`ToolRackBER`) | not ported - client rendering a content package cannot carry (deviation 1) |
| seat entity / riding | `blocked(start_riding_target Target::General)` - unchanged (re-checked) |
| the bookcase's enchanting filled count | `blocked(count_bookshelves)` - unchanged (re-checked) |

### Upstream defects fixed

**None found.** Checked: the hit grid's axis/mirror rule against the 13-box shape (the panel
front is the hit plane for every facing), the per-slot filter (tools are all one-per-stack,
so capacity 1 is the item's own max), and the per-wood recipe's slab and `#c:ingots/iron`
(the port supplies the convention tag). No id, tag or unit contradiction was found.

### Verification (0.2.22)

| check | result |
|---|---|
| `cargo test` (hosted, run 50604225281) | **100 passed, 0 failed** |
| `cargo clippy --all-targets -- -D warnings` (hosted) | `EXIT:0`, 0 warnings |
| `cargo fmt --check` (hosted) | `EXIT:0` |
| package x2 (`hmod-package-50604225281`) | `BUILD_CMP=identical`, **3,192,824 B**, sha256 `794422404b7374416c4f117c80a401115d067a57f7e18c4410019824b0248a93` |
| `cargo horizon-mod check` / `fits --build 7ec3f5b` (hosted) | `CHECK_EXIT=0` / `FITS_EXIT=0` |
| `tools/gen_content.py` twice | idempotent (the tree hash unchanged) |
| `verify-sdk-package.py bibliocraft` | 1/1 |
| `check-slice.py bibliocraft --strict --shots` | ok |
| `check-e2e-logs.py bibliocraft --strict --shots` | ok |
| `check-skills.py --notes ports/bibliocraft --strict` | PASS |
| `check-skills.py --vision ...` / `--ci ...` | PASS |

Visual: screenshots read-open 1 frame(s), sha256 2e6d0a43a384d41a3175ba0024fbc1c7eb039eb05b1b6319f789ea61f8c232af, verdict recorded, PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

### Changelog (0.2.22)

> 0.2.22 - slice 22: the tool racks. A wall-mounted rack in every wood type with four
> tool-only slots of one item each, a 2 x 2 menu, and a click that swaps the hand with the
> cell it lands on from the rack's facing side only. What changed since 0.2.21 for api 0.2:
> runtime gained Family::ToolRack, TOOL_RACK, TOOL_RACK_SLOTS, TOOL_RACK_MENU,
> TOOL_RACK_TOOLS, tool_rack_id/ids, _shape, _access and _slot with tests (100 tests); support
> gained the `tool_rack` block entity over the 12 blocks, its four-slot container and Part
> (the tool filter, the 2 x 2 screen) and the click path; the package gained the 12 racks
> (blockstates, models, items, declarations with shapes, recipes, loot, tags, lang, the menu)
> and the `c:tools` convention tag their filter needs. Proven hosted: the full ladder green,
> a 4-slot menu, an axe stored through it, a sword landing in its own hit cell, a stone
> refused, the back side storing nothing, a barrel differential, the tag census live, 8
> states bound, SELFTEST inverted naming the observed slot. Still open: the seat entity
> (blocked(start_riding_target)), the enchanting filled count (blocked(count_bookshelves)),
> the table's click-swap and cloth tint, and the remaining furniture families.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

## Next slice

- Family: the **fancy signs** (`BCBlocks.FANCY_SIGN`/`WALL_FANCY_SIGN`) - the wooden sign in
  every wood type with its wall form, a block entity holding the text lines, a menu, and
  per-face editing. Upstream `FancySignBlock` extends the same facing/entity base this slice
  proves; the floor item places either form (as the disc rack and display case items do).
- Tier fit: ledger tier `machines` - a block entity, a menu and text state.
- Concrete assertion: give and place `bibliocraft:oak_fancy_sign`, open its menu by a click,
  write a line through the menu (or the `/bibliocraft sign` readout the slice adds), read the
  stored text back with `ctl block`/the command, place the wall form from a side click, assert
  both forms' states bind, an unknown wood id is refused, and `SELFTEST=1` inverts the text
  assertion naming the observed line.
- Also re-check both blocked verdicts at the next pin: `blocked(start_riding_target
  Target::General)` and `blocked(count_bookshelves)`.

## Slice 23 (0.2.23, 2026-12-20) - the fancy signs

Gate (evidence `../_shared/evidence/bibliocraft-topup/gate23.log`): the scoped row is the brief
`var/migration/brief-slice-bibliocraft-topup.md` (the fancy signs, from this file's own tail
`## Next slice` of the tool racks report). `licence-gate.py bibliocraft` ->
`bibliocraft: MIT  status=ported -> dispatchable` (exit 0); `dispatch-gate.py bibliocraft` ->
`bibliocraft: registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0); `precheck-mod.py bibliocraft` exits 3 (`already ported - not a new dispatch`, a
continuation slice). Manifest re-measured before the slice: 0.2.22 at `7ec3f5b`, delivered
package **3,192,824 B** sha256
`794422404b7374416c4f117c80a401115d067a57f7e18c4410019824b0248a93`. Merge state
(`gh pr list -R horizon-rust/horizon-mods` + `gh api` on the registry entry, 2026-12-20):
registry `main` heads **0.2.22** and no bibliocraft PR is open, so **0.2.23 is unused**. Both
blocked verdicts re-checked at the unchanged pin (`7ec3f5b`): `blocked(start_riding_target
Target::General)` and `blocked(count_bookshelves)` - 0 hits for both in the pin's
`surface.json` and its `api-source/crates` (grep evidence in the gate log), so both stand.

### The exact census (pack jar `bibliocraft-1.21.1-1.6.5.jar`, 11 woods; tag `26.1.2-1.7.1`, 12 woods)

| category | jar (11 woods) | carried (12 woods) |
|---|---:|---:|
| blockstates | 22 (floor + wall) | 24 |
| block models | 3 shared templates + 33 wood children + 11 item models | 3 templates + 36 wood children (item definitions point at the block model) |
| textures | 2 (`block/fancy_sign.png` carried, `gui/fancy_sign.png` not) | 1 |
| recipes | 11 | 12 |
| loot tables | 22 (the wall form drops the floor item) | 24 |
| tags | `fancy_signs` block + item, `fancy_sign_wax` item | both, 24 block / 12 item entries, wax = honeycomb |
| advancements | 11 (not carried) | - |
| classes | `FancySignBlock`, `WallFancySignBlock`, `AbstractFancySignBlock`, `FancySignBlockEntity`, `FancySignItem`, `FancySignContent`, `FormattedLine`, `FancySignScreen`, `FancySignBER`, `FancySignSyncPacket` | - |

`BCBlocks.java:67-68` registers the two forms as one `GroupedHolder` each over the 12 wood
types; `BCBlockEntities.java:43` merges both holders into one `FANCY_SIGN` type; `BCItems.java:55`
one `FancySignItem` per wood on the floor form.

### Upstream read (tag `26.1.2-1.7.1`, behaviour only)

| area | file | extracted |
|---|---|---|
| base | `AbstractFancySignBlock.java` | `extends BCFacingEntityBlock` (facing + waterlogged); declares `UPSIDE_DOWN` and `WAXED`; one `FancySignBlockEntity` per block |
| use (item) | `AbstractFancySignBlock.useItemOn` | honeycomb (`BCTags.Items.FANCY_SIGN_WAX`) waxes an unwaxed sign (the stack shrinks or the axe takes damage), an axe unwaxes a waxed one, and an item custom-named `Dinnerbone`/`Grumm` flips `UPSIDE_DOWN` |
| floor | `FancySignBlock.java` | adds `HANGING`; `getShape` picks the Z box set for the north/south axis and its clockwise quarter for east/west; `useWithoutItem` opens the screen only from the facing axis (front when the clicked face is the facing, back otherwise) and not while waxed or sneaking |
| wall | `WallFancySignBlock.java` | the five-box north shape rotated per facing; `useWithoutItem` always opens the front |
| item | `FancySignItem.java` | up = floor, down = floor with `HANGING`, a side = the wall form; `FACING` = the look's opposite |
| content | `FancySignContent.java` / `FormattedLine.java` | `{lines: [FormattedLine]}` per face, 16 by default; a line is text + style + size (5..35) + mode + alignment |
| save | `FancySignBlockEntity.java` | `front_content` / `back_content` under `FRONT_CONTENT_KEY`/`BACK_CONTENT_KEY`, synced by `getUpdateTag` |
| editor | `FancySignScreen.java` + `FancySignSyncPacket.java` | a client Screen (a text area, style/colour/size buttons) writing the block entity and syncing; there is no Menu |
| renderer | `FancySignBER.java` | draws the stored lines in world (client only) |

### What shipped (0.2.23)

- **24 fancy sign blocks** (`<wood>_fancy_sign` and `<wood>_wall_fancy_sign`): the
  white-glazed-terracotta template with the declared `upside_down`, `waxed` and `waterlogged` beside
  `facing`, plus `hanging` on the floor form (floor 64 states, wall 32), the facing shape tables
  (the nine-box floor set by the facing's axis, the five-box wall set per facing), the upstream MIT
  models (three shared templates, 36 wood children, the one MIT board texture), blockstates, item
  definitions for the floor form, per-wood recipes, self-drop floor loot and wall loot tables that
  drop the floor item, the `fancy_signs` block/item tags, the `fancy_sign_wax` tag and
  `mineable/axe`, lang, and the creative tab.
- **The `fancy_sign` block entity and Part**: one type over all 24 blocks holding
  `front_content`/`back_content`, sixteen lines each, seeded empty when the entity is created; the
  placement that hangs the floor form from a ceiling click and faces the wall form at its mounting
  face (the wall form refuses a vertical click, so a ceiling click falls through to the hanging
  floor form).
- **The click**: honeycomb waxes and is spent, an axe unwaxes and wears, and a
  `Dinnerbone`/`Grumm`-named item flips `upside_down`.
- **The `/bibliocraft sign` command**: the readout and the editor the client screen would be -
  `set <side> <line> <text>` and `clear <side>`.

### Deviations and verdicts (recorded, not faked)

1. **The editor screen is not ported**: `FancySignScreen` is a client Screen. The
   `/bibliocraft sign` command replaces it. Upstream has no Menu either, and the pin's content
   menus are slot containers whose screens cannot draw text a ctl could read, so this family
   declares no menu (unlike the tool rack).
2. **The in-world renderer (`FancySignBER`) and the GUI texture are not carried**: a content
   package cannot carry a block-entity renderer.
3. **The per-line formatting is not carried**: `FormattedLine`'s style, size, mode and alignment
   are read by the client renderer alone; the port stores each line's text.
4. **`waterlogged` is a declared state, not fluid logic**, as for every family here.
5. **The axe's wear never breaks it**: the pin exposes no maximum-damage read, so the click only
   adds damage.
6. **No advancements** are carried, consistent with the port's other families.

### Red -> green, hosted

RED (the real red): run **50609774951** on `test/github-actions-bibliocraft` - fmt `EXIT:0`;
unit `EXIT:101` with exactly the new sign symbols unresolved
(`error[E0432]: unresolved imports super::FANCY_SIGN, ..., super::wall_fancy_sign_shape` and
`error[E0004]: non-exhaustive patterns: Family::FancySign not covered` in `slots`/`menu`);
the e2e job was skipped by the `needs: ladder` gate.

### In-game assertions (the fancy sign phase, The End; accepted run 50654729554)

| assertion | value in the log |
|---|---|
| the oak sign places facing the player | `fancy sign placed: bibliocraft:oak_fancy_sign[facing=south,hanging=false,…]` |
| a fresh sign reads empty on both faces | `BIBLIO_SIGN pos=12,84,18 … front=none back=none` |
| a line written through the command reads back | `a line written through the command reads back: front=HELLO` |
| the block entity stores it (`front_content`) | `12, 84, 18 has the following block data: ["HELLO", "", …]` |
| the faces are separate | `the faces are separate: front=HELLO back=WORLD` |
| line 16 is refused | `BIBLIO_SIGN error=line-out-of-range line=16 max=16` |
| honeycomb waxes and is spent | `honeycomb waxed the sign and was spent: …waxed=true…` |
| the axe unwaxes | `the axe unwaxed it: …waxed=false…` |
| a `Dinnerbone`-named item flips it | `a Dinnerbone-named item flipped the sign: …upside_down=true…` |
| a side click places the wall form | `a side click placed the wall form: bibliocraft:oak_wall_fancy_sign[facing=south,…]` |
| the wall sign stores its own line | `the wall sign stores its own line: WALL` |
| a ceiling click hangs the floor form | `a ceiling click hangs the sign: bibliocraft:oak_fancy_sign[facing=south,hanging=true,…]` |
| the delivered tags are the census + live | `fancy sign tag entries in the delivered package: 24 blocks + 12 items; wax minecraft:honeycomb`, `TAG_FANCY_SIGN`, `TAG_FANCY_SIGN_AXE` |
| the declared states bind | `16 floor + 8 wall fancy sign states bound (facing x hanging x upside_down; facing x waxed)` |
| the broken wall sign drops the floor item | `{"block":"minecraft:air","block_before":"...oak_wall_fancy_sign[facing=south,...]","drops":{"bibliocraft:oak_fancy_sign":1}}` |
| inverted SELFTEST (this slice's assertion first) | `FAIL: SELFTEST: expected the fancy sign front to read SIGN, found 'HELLO' (selftest, must fail) - the fancy-sign assertion can fail (this exit 1 is the proof)` + `EXIT:1` |

### Coverage (this slice's family)

| family | state |
|---|---|
| fancy signs: 24 blocks (floor + wall per wood), a two-face, sixteen-line block entity | tested: the fancy sign phase (place and facing, the readout, a line written and read back, the saved compound, the faces separate, line 16 refused, wax on and off with the item spent and the axe worn, the Dinnerbone flip, the wall form from a side click with its own line, the ceiling click hanging the floor form, the tag census and live membership, 16 floor + 8 wall states bound) and the oak recipe via `craft_check.py` |
| the text editor (`FancySignScreen`) and its sync packet | not ported - a client screen; the `/bibliocraft sign` command replaces it (deviation 1) |
| the in-world renderer (`FancySignBER`) and the GUI texture | not ported (deviation 2) |
| the per-line formatting (style, size, mode, alignment) | not carried (deviation 3) |
| seat entity / riding | `blocked(start_riding_target Target::General)` - unchanged (re-checked) |
| the bookcase's enchanting filled count | `blocked(count_bookshelves)` - unchanged (re-checked) |

### Upstream defects fixed

**None found.** Checked: the wall loot table names the floor item (the wall has no item
of its own), the wax rule is honeycomb-on-unwaxed / axe-on-waxed in both upstream branches, the
flip accepts exactly `Dinnerbone` and `Grumm`, and the floor shape picks its box set by the
facing's axis (so east and west share one). One behaviour is the pin's, not upstream's:
`setblock ... destroy` did not spawn a mod block's loot, so the drop is proven by a player break.

### Verification (0.2.23)

| check | result |
|---|---|
| `cargo test` (hosted, run 50654729554) | **108 passed, 0 failed** (100 before + 8 runtime sign rules) |
| `cargo clippy --all-targets -- -D warnings` (hosted) | `EXIT:0`, 0 warnings |
| `cargo fmt --check` (hosted) | `EXIT:0` |
| package x2 (`hmod-package-50654729554`) | `BUILD_CMP=identical`, **3,259,986 B**, sha256 `c8dda52337f754fa825b29793ff52c541a4505344d989f40561a0ab70f321a6f`, version inside 0.2.23, deployed by `gh-slice.sh mirror` |
| `cargo horizon-mod check` / `fits --build 7ec3f5b` (hosted) | `CHECK_EXIT=0` / `FITS_EXIT=0` |
| `tools/gen_content.py` twice | idempotent (the tree hash unchanged) |
| `verify-sdk-package.py bibliocraft` | 1/1 |
| `check-slice.py bibliocraft --strict --shots` | ok |
| `check-e2e-logs.py bibliocraft --strict --shots` | ok |
| `check-skills.py --notes ports/bibliocraft --strict` | PASS |
| `check-skills.py --vision ...` / `--ci ...` | PASS |

Visual: screenshots read-open 1 frame(s), sha256 f1bda1dbc369cd1e6c7ab8911635c15bf807f79e08d613827f042d9f9cb68b8b, verdict recorded (a valid non-blank 1280x720 render of the sign area: the placed oak fancy sign at the aim point, the held iron axe, the teleport chat lines the assertions parse; no pixel-level claim; the other 19 frames are hashed in shots-50654729554/shots-manifest.txt), PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

### Changelog (0.2.23)

> 0.2.23 - slice 23: the fancy signs. A sign in every wood type, floor and wall, holding two
> faces of sixteen lines that /bibliocraft sign reads and writes, waxed by honeycomb and
> unwaxed by an axe, flipped by a Dinnerbone/Grumm-named item, the floor form hanging from a
> ceiling and the wall form placed from a side click. What changed since 0.2.22 for api 0.2:
> runtime gained Family::FancySign, FANCY_SIGN, WALL_FANCY_SIGN, FANCY_SIGN_LINES,
> FANCY_SIGN_WAX, FancySignSide, fancy_sign_id/ids, wall_fancy_sign_id/ids, _shape, _side,
> _wax, _flips, _hanging, _wall, _wall_facing, _lines, _line and _write with tests (108
> tests); support gained the `fancy_sign` block entity over the 24 blocks, its Part (the
> placement incl. the wall's vertical refusal, the seeded two-face content), the wax/flip
> click and the /bibliocraft sign command; the package gained the 24 blocks and their items
> (blockstates, three templates + 36 models, the board texture, declarations, recipes, loot,
> tags, lang, the tab). Proven hosted: ladder green, a line written and read back from the
> block entity and the command, the faces separate, line 16 refused, honeycomb waxing (spent)
> and axe unwaxing, the Dinnerbone flip, the wall form from a side click storing its own line
> and dropping the floor item when broken, the ceiling click hanging the floor form, 16 floor
> + 8 wall states bound, the tags 24 + 12 live, SELFTEST inverted naming the observed line.
> Still open: the editor screen (the command replaces it), the in-world renderer, the
> per-line formatting, the seat entity (blocked(start_riding_target)), the enchanting filled
> count (blocked(count_bookshelves)), and the remaining furniture families.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

## Slice 24 (0.2.24, 2026-12-20) - the fancy crafters

Gate (evidence `../_shared/evidence/bibliocraft-topup/gate24.log`): the scoped row is the brief
`var/migration/brief-slice-bibliocraft-topup.md` (the fancy crafter, from this file's own tail
`## Next slice` at dispatch). `licence-gate.py bibliocraft` ->
`bibliocraft: MIT  status=ported -> dispatchable` (exit 0); `dispatch-gate.py bibliocraft` ->
`bibliocraft: registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0); `precheck-mod.py bibliocraft` reports the continuation slice (`already ported - not a
new dispatch`). Manifest re-measured before the slice: 0.2.23 at `7ec3f5b`, delivered package
**3,259,986 B** sha256
`c8dda52337f754fa825b29793ff52c541a4505344d989f40561a0ab70f321a6f`. Merge state
(`gh pr list -R horizon-rust/horizon-mods` + `gh api` on the registry entry, 2026-12-20): PR 3409
("Update bibliocraft 0.2.23") merged at 18:01:25Z, registry `main` heads **0.2.23** and no
bibliocraft PR is open, so **0.2.24 is unused**. Both blocked verdicts re-checked at the
unchanged pin (`7ec3f5b`): `blocked(start_riding_target Target::General)` -
`native_riding_preconditions` (`native_entity_riding.rs:518-532`) matches only
Mob/Boat/Cart/Stand/Other vehicles and returns `None` for a general row - and
`blocked(count_bookshelves)` - `game/blocks/bookshelves.rs:13` exists and routes through
`enchant_power`, whose slice-3 measured launch still counted 0 behind a full bookcase. Both
stand.

### The exact census (pack jar `bibliocraft-1.21.1-1.6.5.jar`, 11 woods; tag `26.1.2-1.7.1`, 12 woods)

| category | jar (11 woods) | carried (12 woods) |
|---|---:|---:|
| blockstates | 11 | 12 |
| block models | 1 template + 11 wood children | 1 template + 12 wood children |
| item models | 11 | 12 item definitions pointing at the block model |
| textures | 4 block (+ 1 gui, not carried) | 4 |
| recipes | 11 | 12 |
| loot tables | 11 | 12 |
| tags | `fancy_crafters` block + item | both |
| advancements | 11 (not carried) | - |
| classes | `FancyCrafterBlock`, `FancyCrafterBlockEntity`, `FancyCrafterMenu`, `FancyCrafterBER`, `FancyCrafterScreen` | - |

### Upstream read (tag `26.1.2-1.7.1`, behaviour only)

| area | file | extracted |
|---|---|---|
| registration | `BCBlocks.java:66`, `BCBlockEntities.java:42`, `BCMenus.java:28` | `woodenBlock("fancy_crafter", …)` over 12 woods, one block-entity type, one menu |
| block | `FancyCrafterBlock.java` | `POWERED` beside the base `facing`/`waterlogged`; the seven-box NORTH shape rotated per facing; `neighborChanged` writes `hasNeighborSignal`; placement sets it; a comparator answers the block entity's `getRedstoneSignal`; the ticker exists only while powered |
| entity | `FancyCrafterBlockEntity.java` | 18 slots (9 grid + 1 result + 8 storage); `isValid` refuses remainders and disabled slots; the result is assembled into slot 9; a six-tick craft dispenses to the block it faces (or drops above), consumes the grid, applies remainders and spends storage before the grid |
| menu | `FancyCrafterMenu.java` | the 3 x 3 grid at (30 + x·18, 17 + y·18), the result at (124, 35), eight storage at (17 + i·18, 78), the inventory at (8, 110); the result slot refuses placement and pickup; nine data slots for the disabled cells |

### What shipped (0.2.24)

- **12 fancy crafters** (`<wood>_fancy_crafter`): the white-glazed-terracotta template with the
  declared `powered` beside `waterlogged` (16 states), the seven-box facing shape and upstream's
  `noOcclusion`, the upstream MIT template + 12 wood children + four block textures, blockstates,
  item definitions, per-wood recipes, self-drop loot, the `fancy_crafters` block/item tags,
  `mineable/axe`, lang and the creative tab.
- **The `fancy_crafter` block entity and Part** over the 12 blocks: eighteen slots; the comparator
  answer of the filled grid cells; `powered` bound from a neighbour change (the block tick writes
  it) and at placement (the item's `on_block_placed_by` reads the signal - a `LevelHost` cannot);
  and the auto-craft: while powered, once per six ticks, the grid is matched through
  `LevelRef::recipe_for`, the whole result goes into the container in front (or is dropped above),
  and the grid is consumed with storage paid first and remainders put back.
- **The crafting menu** (`bibliocraft:fancy_crafter`:
  `{"slots": 18, "crafting": {"grid": 0, "size": 3, "result": 9}}`): the pin's own crafting-menu
  semantics, vanilla's `CraftingMenu` - the result slot assembles from the grid, is take-only, and
  the take consumes the grid with remainders.

### Deviations and verdicts (recorded, not faked)

1. **The per-slot disable toggles are not ported** (upstream's `ToggleableSlot` + nine data slots);
   the menu declares no data slots.
2. **`crafting_ticks_remaining` is not saved**: at this pin a block entity's own tick writes are
   reverted, so the six-tick cadence is derived from game time (`fancy_crafter_crafts`).
3. **The result slot is takeable**: the pin's crafting menu takes it and consumes the grid with its
   remainders (vanilla's `CraftingMenu`); upstream's `ResultSlot` refuses pickup
   (`FancyCrafterMenu.java:135`) and only the powered tick dispenses. The take is the brief's
   assertion and the menu engine's behaviour.
4. **`waterlogged` is a declared state, not fluid logic**, as for every family here.
5. **The in-world renderer (`FancyCrafterBER`) and the GUI texture are not carried**: the menu
   screen lays slots out only.
6. **No advancements** are carried, consistent with the port's other families.
7. **The comparator answer counts filled cells only**; upstream also counts disabled cells, which
   are not ported (deviation 1).

### Upstream defects fixed

**The multi-count dupe.** `FancyCrafterBlockEntity.java:230-232` inserts exactly **one** item of
the result (`handler.insert(ItemResource.of(stack), 1, transaction)`) and shrinks it by one, and
the grid is consumed only `if (dispensed.isEmpty())` (`:171-172`) - but the insert's nested
transaction was already committed. For a result of two or more, every tick inserts one item from
an intact grid: infinite items. The port moves the whole result and consumes the grid in the same
pass; a user notices a recipe with a four-item result giving four items once, not one item a tick.
Worth an upstream report: yes (not filed - the orchestrator decides).

### Red -> green, hosted

RED (the real red): run **50664527973** on `test/github-actions-bibliocraft` - fmt `EXIT:0`;
unit `EXIT:101` with exactly the new symbols unresolved (`E0432` naming the fourteen
`FANCY_CRAFTER*`/`fancy_crafter*` imports, `E0599` `Family::FancyCrafter`); the e2e job skipped by
the `needs: ladder` gate. (The first red push, 50663165175, was fmt-red on the new test lines'
import order and was fixed before the real red was observed, as slices 7/21/22/23 also recorded.)

GREEN cycles, each finding one fact:

| run | what it taught | fix |
|---|---|---|
| 50665200253 | fmt: `RecipeInput` belongs after `PlayerRef` in the import list | moved it |
| 50666146011 | unit: `E0599` no `has_neighbor_signal` on `&dyn LevelHost` - `state_for_placement` cannot read a signal | the placement write moved to the item's `on_block_placed_by` (`ServerHost`) |
| **50666950913** | final: fmt `EXIT:0`, **114 tests**, clippy `-D warnings` `EXIT:0`, package x2 `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`, e2e default `PASS` + `EXIT:0`, inverted `SELFTEST=1` `EXIT:1` naming the fancy crafter, `SHOT_GATE=PASS frames=21` | - |

A later tree edit (extra state-binding/unknown-id e2e legs, a `craft_check.py` case and a support
container test) could not be dispatched: the GitHub queue stayed at its cap (20-24 queued) and the
CircleCI overflow was refused (`HTTP 403`). Those edits were reverted, so the port tree equals
run 50666950913's commit `5f34250`; the fancy crafter's own recipe is carried but not crafted in
game (the recipe file is upstream's generated one, and the delivered tags it names are declared).

Final run **50666950913** (`ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04`):
the delivered package **3,299,054 B** sha256
`e17956beac56e97951ae269daa6050a44df4113d6127c410da70eda61a846816`, version inside 0.2.24,
deployed by `gh-slice.sh mirror`. Logs mirrored under
`../_shared/evidence/github-actions-probes/bibliocraft/run-50666950913/`.

### In-game assertions (the fancy-crafter phase, The End; accepted run 50666950913)

| assertion | value in the log |
|---|---|
| the oak crafter places facing the player | `fancy crafter placed: bibliocraft:oak_fancy_crafter[facing=south,powered=false,waterlogged=false]` |
| its menu is the 18-slot crafting one | `fancy crafter menu slots: 18` |
| an eight-plank ring yields a chest in the result | `the 8-plank ring's result slot reads: minecraft:chest` |
| a stone in the grid yields no result | `a stone in the centre cell changes the result to none` |
| the take consumes the grid and gives one chest | `the take consumed the grid and the player carries one chest` |
| `powered` binds from a redstone block | `powered binds from a redstone block: ...powered=true...` |
| and clears when it goes | `and clears when it goes: ...powered=false...` |
| a comparator answers the filled cells | `comparator wire power with 8 filled grid cells: 8` |
| a powered crafter pushes its result into the chest it faces | `the front chest's first slot: minecraft:chest` |
| and consumes its grid | `grid cells left after the auto-craft: 0` |
| inverted SELFTEST (this slice's assertion first) | `FAIL: SELFTEST: expected the fancy crafter result slot to hold minecraft:stone, found '' (selftest, must fail) - the fancy-crafter assertion can fail (this exit 1 is the proof)` + `EXIT:1` |

### Coverage (this slice's family)

| family | state |
|---|---|
| fancy crafter: 12 blocks, an 18-slot crafting container with its menu | tested: the fancy-crafter phase (placed facing the player, 18-slot menu, eight-plank ring -> chest result, take consumes the grid and leaves one chest, a stone in the grid yields none, powered binds and clears, a comparator answers 8 filled cells on a wire, the powered auto-craft pushes a chest into the front chest and consumes its grid) |
| the fancy crafter's own recipe (`ITF/PGP/PCP`) | carried, not crafted in game - the `craft_check.py` case was written after the accepted run and the queue stayed at cap (no run could be dispatched) |
| the per-slot disable toggles (nine data slots) | not ported (deviation 1) |
| the saved craft counter | not ported (deviation 2) |
| the in-world renderer and GUI texture | not ported (deviation 5) |
| seat entity / riding | `blocked(start_riding_target Target::General)` - unchanged (re-checked) |
| the bookcase's enchanting filled count | `blocked(count_bookshelves)` - unchanged (re-checked) |

### Verification (0.2.24)

| check | result |
|---|---|
| `cargo test` (hosted, run 50666950913) | **114 passed, 0 failed** (108 before + 6 runtime crafter rules) |
| `cargo clippy --all-targets -- -D warnings` (hosted) | `EXIT:0`, 0 warnings |
| `cargo fmt --check` (hosted) | `EXIT:0` |
| package x2 (`hmod-package-50666950913`) | `BUILD_CMP=identical`, **3,299,054 B**, sha256 `e17956beac56e97951ae269daa6050a44df4113d6127c410da70eda61a846816`, version inside 0.2.24, deployed by `gh-slice.sh mirror` |
| `cargo horizon-mod check` / `fits --build 7ec3f5b` (hosted) | `CHECK_EXIT=0` / `FITS_EXIT=0` |
| `tools/gen_content.py` twice | idempotent (the assets/data tree hashes unchanged) |
| `verify-sdk-package.py bibliocraft` | 1/1 |
| `check-slice.py bibliocraft --strict --shots` | ok |
| `check-e2e-logs.py bibliocraft --strict --shots` | ok |
| `check-skills.py --notes ports/bibliocraft --strict` | PASS |
| `check-skills.py --vision ...` / `--ci ...` | PASS |

Visual: screenshots read-open 1 frame(s), sha256 a62ea42de0ee573a43260c865773e2797852d47583fdcb40cabe211a0a164f9f, verdict recorded (a valid non-blank 1280x720 render of the fancy-crafter area: the placed oak fancy crafter, the chest it faces, the comparator and redstone wire, the teleport chat lines the assertions parse; no pixel-level claim; the other 20 frames are hashed in shots-50666950913/shots-manifest.txt), PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); first tried circle -> failed: HTTP 403 (CircleCI pipeline dispatch failed for AdLf0208/bibliocraft_legacy); fallback github

### Changelog (0.2.24)

> 0.2.24 - slice 24: the fancy crafters. A 3 x 3 crafting station in every wood type whose
> 18-slot menu crafts as a crafting table's, whose grid answers a comparator, whose `powered`
> state follows its neighbours, and which while powered crafts on its own and pushes the result
> into the container it faces. What changed since 0.2.23 for api 0.2: runtime gained
> Family::FancyCrafter, FANCY_CRAFTER, FANCY_CRAFTER_MENU/GRID/RESULT/STORAGE/SLOTS/SIZE/
> CRAFT_TICKS, CraftConsumption, fancy_crafter_id/ids, _shape, _signal, _crafts, _consumption and
> _face_inputs with tests (114 tests); support gained the `fancy_crafter` block entity over the 12
> blocks, its 18-slot container (down the output side, the rest the inputs) and Part (the powered
> neighbour write, the comparator cache, the screen layout, the auto-craft through
> LevelRef::recipe_for with storage-first consumption, front-container dispensing and remainder
> handling), the item Part that binds `powered` at placement, and the menu JSON that declares the
> 3 x 3 crafting grid and its result. Proven hosted: ladder green, the 18-slot menu, the ring's
> chest result, the take consuming the grid, a stone yielding none, powered binding and clearing,
> a comparator answering 8, the auto-craft into the front chest consuming the grid, SELFTEST
> inverted naming the observed result slot. Still open: the disable toggles, the saved craft
> counter, the renderer and GUI texture, the seat entity (blocked(start_riding_target)), the
> enchanting filled count (blocked(count_bookshelves)), and the remaining furniture families.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

## Slice 25 (0.2.25, 2026-12-21) - the seat backs

Gate (evidence `../_shared/evidence/bibliocraft-topup/gate25.log`): the scoped row is the brief
`var/migration/brief-slice-bibliocraft-topup.md` (the seat backs, from this file's own tail
`## Next slice` at dispatch). `licence-gate.py bibliocraft` ->
`bibliocraft: MIT  status=ported -> dispatchable` (exit 0); `dispatch-gate.py bibliocraft` ->
`bibliocraft: registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0); `precheck-mod.py bibliocraft` reports the continuation slice (`already ported - not a
new dispatch`). Manifest re-measured before the slice: 0.2.24 at `7ec3f5b`, delivered package
**3,299,054 B** sha256
`e17956beac56e97951ae269daa6050a44df4113d6127c410da70eda61a846816`. Merge state
(`gh pr list -R horizon-rust/horizon-mods` + `gh api` on the registry entry, 2026-12-21): the
registry `main` entry heads **0.2.23** and **0.2.24 rides open PR #3443**
(`submit/bibliocraft-0.2.24`), so **0.2.25 is the next unused version**. Both blocked verdicts
re-checked at the unchanged pin (`7ec3f5b`):
`blocked(start_riding_target Target::General)` - `native_riding_preconditions`
(`native_entity_riding.rs:518-532`) matches only `Mob`/`Boat`/`Cart`/`Stand`/`Other` vehicles
and returns `None` for a general row - and `blocked(count_bookshelves)` -
`game/blocks/bookshelves.rs:13` exists and routes through `enchant_power`, whose slice-3
measured launch still counted 0 behind a full bookcase. Both stand.

### The exact census (pack jar `bibliocraft-1.21.1-1.6.5.jar`, 11 woods; tag `26.1.2-1.7.1`, 12 woods)

| category | jar (11 woods) | carried (12 woods) |
|---|---:|---:|
| blocks (`<colour>_<wood>_seat_back`) | 176 | 192 |
| type items (small/raised/flat/tall/fancy) | 880 | 960 |
| blockstates | 176 | 192 |
| block models | 5 templates + 880 wood/colour children | 5 templates + 960 children |
| item definitions | 880 | 960 |
| recipes | 880 | 960 |
| loot tables | 176 (five type-conditioned entries each) | 192 |
| tags | `seat_backs` block; `seat_backs` item over `seat_backs/{small,raised,flat,tall,fancy}` | both |
| advancements | 176 (not carried) | - |
| classes | `SeatBackBlock`, `SeatBackItem`, `SeatBackType` | - |

### Upstream read (tag `26.1.2-1.7.1`, behaviour only)

| area | file | extracted |
|---|---|---|
| registration | `BCBlocks.java:78`, `BCItems.java:65-69` | `coloredWoodenBlock("seat_back", …)` over 12 woods x 16 colours; five `coloredWoodItem` type items per pair |
| block | `SeatBackBlock.java` | extends `BCFacingBlock` (facing + waterlogged), adds `TYPE` (`SeatBackType`); `canSurvive` is `block below instanceof SeatBlock`; `getShape` is the type x facing box table; `getCloneItemStack` is the type item of the state's type |
| item | `SeatBackItem.java` | `getPlacementState` writes its own type and returns null when `canPlace` fails (nothing is consumed) |
| type | `SeatBackType.java` | SMALL, RAISED, FLAT, TALL, FANCY |
| datagen | `BibliocraftDatagenHelperImpl.java:140,175-178,323-355` | item models per type; the per-type loot entries; the five recipes (`W/S`, ` W / S / R R`, `RWR/RSR/R R`, `S/#`, `S#S`) |

### What shipped (0.2.25)

- **192 seat backs** (`<colour>_<wood>_seat_back`): the `white_glazed_terracotta` template with
  the declared `type` enum beside `waterlogged` (40 states), the five upstream shape sets
  (1/3/1/4/15 boxes) rotated per facing, the 5 MIT templates + 960 wood/colour child models,
  blockstates, and `mineable/axe` through `#bibliocraft:seat_backs`.
- **960 type items** (`<colour>_<wood>_<type>_seat_back`), each an item that places the block
  (`"block"`), with its upstream recipe; the block itself declares no item
  (`"item": false`).
- **The `SeatBackPart`** over the 192 blocks: facing at placement, the seat-only placement
  refusal and `can_survive`, the removal when the seat goes (`update_shape` on the down
  neighbour), and pick-block (`clone_item_stack`) returning the state's type item.
- **The `SeatBackItemPart`** over the 960 items: the placed block's `type` is the item's
  (`on_block_placed_by`, after the placement).
- **The loot tables** drop the type item of the state (five `block_state_property`-conditioned
  entries per block).

### Deviations and verdicts (recorded, not faked)

1. **`waterlogged` is a declared state, not fluid logic**, as for every family here.
2. **The seat back has no item of its own** (`Block.asItem` is air): the five type items place
   it, and pick-block returns the type item through the `clone_item_stack` hook, as upstream's
   `getCloneItemStack` does. Upstream's single `BlockItem` per block is split into the five
   `SeatBackItem`s this port declares.
3. **No advancements** are carried, consistent with the port's other families.
4. **The type-conditioned loot is proven through `/loot give @s mine <pos>`**, the game's own
   loot-table run on the block's real state: a player `ctl break` cannot aim at the back's thin
   board because the seat beneath it intercepts the ray (measured, run 50713473393).
5. **The item's type is written by the item Part after placement** rather than inside
   `getStateForPlacement` (the pin's placement context carries no readable item), so the placed
   state is the type item's on the next tick's write - observable, and the in-game read proves it.

### Upstream defects fixed

**None found.** Checked: the type-conditioned loot matches the five items, the type write
matches the item's type, and the recipes chain small -> raised/flat -> tall/fancy as declared.

### Red -> green, hosted

RED (the real red): run **50682957576** on `test/github-actions-bibliocraft` - fmt `EXIT:0`;
unit `EXIT:101` with exactly the new symbols unresolved (`E0432` naming the nine
`seat_back*`/`SeatBackType` imports, `E0599` `Family::SeatBack`); the e2e job skipped by the
`needs: ladder` gate. (The first red push, 50678948959, was fmt-red and was fixed first, as
slices 7/21/22/23/24 also recorded.)

GREEN cycles, each finding one fact:

| run | what it taught | fix |
|---|---|---|
| 50685031859 | fmt: the `crate::runtime` import order (`SWORD_PEDESTAL` is uppercase, so it sorts before `SeatBackType`) | reordered |
| 50686853975 | unit: `E0599` no `item_key_id` on `&mut dyn ServerHost` | `event.stack.item().id(&*host)` |
| 50687757562 | unit: my own test assertion omitted the namespace (`red_spruce_seat_back`) | `bibliocraft:red_spruce_seat_back` |
| 50709247125 | e2e: the tall back could not be placed from two blocks away | one-block stance (its thin support) |
| 50711314199 | e2e: the seat could not be broken under its back | remove the seat with `setblock` |
| 50713473393 | e2e: the back could not be aimed at over the seat | prove the loot through `/loot ... mine` |
| 50716297719 | e2e: the refusal stance was not clickable | the standard stance at the player's level |
| 50720587174 | e2e: the refusal target held the earlier stone | an empty cell over the floor |
| 50740881407 | e2e: the loot count read 2 (the creative stack survived) | `clear @s` before the loot |
| 50757794538 | e2e: the placement aim is marginal from one stance | try all four sides |
| **50763240685** | final: fmt `EXIT:0`, **117 tests**, clippy `-D warnings` `EXIT:0`, package x2 `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`, e2e default `PASS` + `EXIT:0`, inverted `SELFTEST=1` `EXIT:1` naming the seat back | - |

Final run **50763240685** (`ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04`;
the queue was at its backlog cap, so the documented GitHub queued fallback bypassed
admission, `GHSLICE_ADMISSION_BYPASS=1`): the delivered package **5,003,534 B** sha256
`e8ad8f30ce1d9191f04ff634a623aefb1098635b465a08b1ae0f6d9dbd3a7e6a`, version inside 0.2.25,
deployed by `gh-slice.sh mirror`. Logs mirrored under
`../_shared/evidence/github-actions-probes/bibliocraft/run-50763240685/`.

### In-game assertions (the seat-back phase, The End; accepted run 50763240685)

| assertion | value in the log |
|---|---|
| the tall back places on the seat with its type and facing | `tall red spruce seat back on the black oak seat: bibliocraft:red_spruce_seat_back[facing=south,type=tall,waterlogged=false]` |
| the same item above stone is refused, the click reaching the stone | `place above stone reply: {...,"error":"the block did not change (blocked by an entity, or the item cannot be placed)",...}` and the cell stays air, the item kept |
| the 40 declared states bind | `40 declared states bind (facing x waterlogged x type)` |
| the delivered tags are the census | `seat back tag entries in the delivered package: 192` and five type tags of 192 |
| removing the seat removes the back | `removing the seat removed the seat back above it` |
| the loot is the type item | `loot mined from a fancy seat back: fancy=1 small=0` |
| an unknown colour is refused | `a seat back in a colour that does not exist is refused by give and setblock` |
| the five recipes craft (crafting table) | `small/raised/flat/tall/fancy red spruce seat back -> {"count": 1, "item": "bibliocraft:red_spruce_*_seat_back", "slot": 200}` |
| inverted SELFTEST (this slice's assertion first) | `FAIL: SELFTEST: expected the seat back to read type=raised, found 'tall' (selftest, must fail) - the seat-back assertion can fail (this exit 1 is the proof)` + `EXIT:1` |

### Coverage (this slice's family)

| family | state |
|---|---|
| seat backs: 192 blocks, 960 type items | tested: the seat-back phase (the tall back placed with type=tall facing=south, the refusal above stone with the item kept, 40 states bound, the tags 192 + five type tags, the back removed with its seat, the type-conditioned loot, an unknown colour refused) and the five recipes via `craft_check.py` |
| the seat back's in-world renderers | not ported - the models are carried, no block-entity renderer exists upstream for this family |
| seat entity / riding | `blocked(start_riding_target Target::General)` - unchanged (re-checked) |
| the bookcase's enchanting filled count | `blocked(count_bookshelves)` - unchanged (re-checked) |

### Verification (0.2.25)

| check | result |
|---|---|
| `cargo test` (hosted, run 50763240685) | **117 passed, 0 failed** (114 before + 3 runtime seat-back rules) |
| `cargo clippy --all-targets -- -D warnings` (hosted) | `EXIT:0`, 0 warnings |
| `cargo fmt --check` (hosted) | `EXIT:0` |
| package x2 (`hmod-package-50763240685`) | `BUILD_CMP=identical`, **5,003,534 B**, sha256 `e8ad8f30ce1d9191f04ff634a623aefb1098635b465a08b1ae0f6d9dbd3a7e6a`, version inside 0.2.25, deployed by `gh-slice.sh mirror` |
| `cargo horizon-mod check` / `fits --build 7ec3f5b` (hosted) | `CHECK_EXIT=0` / `FITS_EXIT=0` |
| `tools/gen_content.py` twice | idempotent (the tree hash unchanged: `46a8a0a2…`) |
| `verify-sdk-package.py bibliocraft` | 1/1 (below) |
| `check-slice.py bibliocraft --strict --shots` | ok (below) |
| `check-e2e-logs.py bibliocraft --strict --shots` | ok (below) |
| `check-skills.py --notes ports/bibliocraft --strict` | PASS |
| `check-skills.py --vision ...` / `--ci ...` | PASS |

Visual: screenshots read-open 1 frame(s), sha256 d42ef7a78f93f8d0bae34bc4c7fff9a0ca0ffe3daa11b76d6c31715090d59eca, verdict recorded (a valid non-blank 1280x720 render of the seat-back area: the chat lines the assertions parse - the fancy back dropped from `bibliocraft:blocks/red_spruce_seat_back` - the hotbar and the stand frame; no pixel-level claim; the other 21 frames are hashed in shots-50763240685/shots-manifest.txt), PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04); single backend: no other backend tried

### Changelog (0.2.25)

> 0.2.25 - slice 25: the seat backs. A back for every colour and wood type, placed by
> any of its five type items (small, raised, flat, tall, fancy), kept only by a seat,
> and dropping the item its type names. What changed since 0.2.24 for api 0.2:
> runtime gained Family::SeatBack, SEAT_BACK, SEAT_BACK_STATES, SeatBackType,
> seat_back_id, seat_back_block_ids, seat_back_item_id, seat_back_item_ids,
> seat_back_type_of_item, seat_back_item_for, seat_back_can_survive and
> seat_back_shape with tests (117 tests); support gained SeatBackPart (facing at
> placement, the seat-only refusal and survival, the removal with its seat, the
> pick-block type item) and SeatBackItemPart (the type write after placement) over
> the 192 blocks and 960 items; the package gained the 192 blocks (5 templates +
> 960 child models), 960 type items with their recipes, the type-conditioned loot,
> the nested tags, lang and the tab. Proven hosted: ladder green, the tall back on
> the seat reads type=tall facing=south, the same item above stone is refused and
> kept, 40 states bind, the tags count 192 + five type tags, the back goes with its
> seat, the loot is the type item, the five recipes craft, SELFTEST inverted
> naming the observed type. Still open: the seat entity
> (blocked(start_riding_target)), the enchanting filled count
> (blocked(count_bookshelves)), and the remaining furniture families.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices
## Slice 26 (0.2.26, 2026-12-22) - the clipboard

Gate (evidence `../_shared/evidence/bibliocraft-topup/gate26-respawn.log`): the scoped row is the brief
`var/migration/brief-slice-bibliocraft-topup.md` (the clipboard, from the slice-25 report's own tail
`## Next slice` at dispatch). `licence-gate.py bibliocraft` ->
`bibliocraft: MIT  status=ported -> dispatchable` (exit 0); `dispatch-gate.py bibliocraft` ->
`bibliocraft: registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0); `precheck-mod.py bibliocraft` reports the continuation slice (`already ported - not a
new dispatch`). Manifest re-measured before the slice: 0.2.26 at `7ec3f5b`, delivered package
**5,019,272 B** sha256
`95e3b044e31186776bdc0357734aac89bed2765eab707e6353fc3257672c2372` (the respawned
tree's first hosted package). Merge state (`gh pr list -R horizon-rust/horizon-mods` + `gh api` on
the registry entry, 2026-12-22): the registry `main` entry heads **0.2.23** and open PR **#3443**
(`submit/bibliocraft-0.2.24`, titled `Update bibliocraft 0.2.25`) carries **0.2.24 and 0.2.25**,
so **0.2.26 is the next unused version**.

### The exact census (pack jar `bibliocraft-1.21.1-1.6.5.jar`)

| category | jar | carried |
|---|---:|---:|
| classes | `ClipboardBlock`, `ClipboardBlockEntity`, `ClipboardContent` (+`Page`), `ClipboardItem`, `ClipboardSyncPacket`, `CheckboxState`, the client `ClipboardScreen` (+`CheckboxButton`, `$1`), `ClipboardBER`, `ClipboardReadOnlyRenderer` | - |
| blockstates / block models / item models | 1 / 1 / 1 | 1 / 1 / 1 |
| textures | 5 (`block/clipboard_front`, `block/clipboard_back`, `item/clipboard`, `gui/clipboard`, `gui/clipboard_block`) | 3 (the two GUI textures are the unported screen's) |
| recipes | 3 (the shaped `clipboard.json`, `clipboard_merging.json`, `clipboard_cloning_in_printing_table.json`) | 1 (the two are printing-table families, deferred) |
| loot tables | 1 (`blocks/clipboard.json`, `copy_components` from `block_entity`) | 1 |
| advancements | 3 | - (the port carries none) |
| tags | none | none |

### Upstream read (tag `26.1.2-1.7.1`, behaviour only)

| area | file | extracted |
|---|---|---|
| registration | `BCBlocks.java:123`, `BCItems.java:86`, `BCBlockEntities.java:35` | `basicBlock("clipboard", ClipboardBlock::new, p -> p.instabreak().sound(Wood).ignitedByLava())`; the item `stacksTo(1).component(CLIPBOARD_CONTENT, DEFAULT)`; the block-entity type over the one block |
| block | `ClipboardBlock.java` | `BCFacingEntityBlock` (facing + waterlogged, `getStateForPlacement` is the look's opposite); `getShape` is the board + clip box rotated per facing; `setPlacedBy` copies the stack's content and components into the block entity |
| block entity | `ClipboardBlockEntity.java` | `BlockEntity` only - no container, no menu; saves `clipboard_content` (`CONTENT_KEY`), reads/writes the `CLIPBOARD_CONTENT` implicit component, `getUpdateTag` is `saveCustomOnly` |
| content | `ClipboardContent.java`, `CheckboxState.java` | `title`, `active`, `pages`; `MAX_PAGES` 50, `MAX_LINES` 9; `Page` pads to nine lines and nine checkboxes (`BCUtil.extend`); `CheckboxState` EMPTY/CHECK/X; `canHaveNewPage` is `active < size-1 || size-1 < MAX_PAGES` |
| item | `ClipboardItem.java` | `BlockItem`; `use` opens the client `ClipboardScreen`; `useOn` is `PASS` unless the player is secondary-using (so placing is a sneak placement) |
| client | `ClipboardScreen.java`, `ClipboardBER.java`, `ClipboardSyncPacket.java` | the editor screen and the in-world page renderer; the BE-to-client content sync |

### What shipped (0.2.26)

- **The clipboard block** (`bibliocraft:clipboard`): the `white_glazed_terracotta` template with the
  declared `waterlogged` beside its facing (8 states), upstream's board-and-clip shape rotated per
  facing, `instabreak` hardness, wood sounds, the immovable piston reaction, its blockstate and
  models, and its item (one per stack).
- **The block entity** holding `ClipboardContent` as saved data (`clipboard_content`), seeded empty on
  creation, copied from the item on placement, and given back on the dropped item by the
  `block_drops` hook (the pin applies `copy_components` from a block entity to vanilla block
  entities only - the `rftoolsutility` route).
- **The content model** in `runtime.rs`: `ClipboardContent`/`ClipboardPage`/`CheckboxState` with the
  page cap (50), the nine-line padding, the title, line, checkbox-cycle and next/prev edits, and the
  command summary; seven unit tests.
- **`/bibliocraft clipboard ...`** replacing the client screen: `<pos>` reads a placed block, `held`
  reads the held item, and `held title|line|box|next|prev` makes the edit and writes it back.

### Deviations and verdicts (recorded, not faked)

1. **The brief's container legs do not apply to the artefact.** The brief asks to "click it and
   assert a container menu opens with its declared slot count; put a written page in its slot and
   assert the slot reads it back, close, re-click ... take it back and assert the slot is empty".
   Upstream `ClipboardBlockEntity` extends `BlockEntity`: no `Container`, no `MenuProvider`, no
   menu; its pages are text lines in saved data, not item slots. The port's runtime pins
   `slots(CLIPBOARD) == None` and `menu(CLIPBOARD) == None`, and the in-game click is measured: no
   menu opens (screen stays `playing`), while a vanilla barrel clicked the same way opens 27
   slots. The content legs are proven through the block readout, `data get block`, the break drop
   and the pickup instead.
2. **The client screen and the page renderer are not ported** (client-only): `/bibliocraft
   clipboard` is the editor, and no BER is carried.
3. **The item's content lives in `minecraft:custom_data`** (`bibliocraft:clipboard_content`) rather
   than a registered mod data component: no data-component registration surface is in the pin's
   API (grep over the SDK api-source finds none), and the loot route is the
   `block_entity_data`/`block_drops` one.
4. **`waterlogged` is a declared state, not fluid logic**, as for every family here.
5. **No advancements** are carried, as in every family here.
6. **The printing table's `clipboard_merging` / `clipboard_cloning_in_printing_table` recipe
   families are not ported** (they are that machine's deferred cloning/merging families, see the
   README).

### Upstream defects fixed

1. **`ClipboardContent.canHaveNewPage` off-by-one.** Upstream's `pages.size() - 1 < MAX_PAGES` is
   true at exactly 50 pages, so the screen could make a 51st page although `MAX_PAGES` is 50. The
   port caps at the documented 50 (`can_have_new_page`), proven by
   `a_clipboard_keeps_at_most_fifty_pages`.

### Port defect fixed before acceptance (not upstream's)

- **The clipboard inherited the template's `requires_tool`.** `ClipboardBlock` is `instabreak()`
  with no `requiresCorrectToolForDrops`, but the `white_glazed_terracotta` template requires a
  pickaxe; undeclared, the row kept it, so a survival break with an axe did not harvest and the
  clipboard dropped nothing (measured: runs 50921336638, 50926672621, 50931741942 - `"drops":{}`,
  `"picked_up":{}`, `items_left_on_ground:0`; the pin's `player_destroy.rs` takes
  `!facts.requires_tool || correct_for_drops(held, name)`, and `correct_for_drops` is false for a
  block in no mineable tag). The port now declares `requires_tool = false` in
  `data/bibliocraft/horizon/block/clipboard.json`; the axe break drops the clipboard with its
  content (`"drops":{"bibliocraft:clipboard":1}`).

### Red -> green, hosted

RED (the real red): run **50792822154** on `test/github-actions-bibliocraft` - fmt `EXIT:0`;
unit `EXIT:101` with exactly the new clipboard rules failing
(`a_clipboard_keeps_at_most_fifty_pages`, `the_clipboard_is_a_family_with_no_slots_and_no_menu`;
122 passed, 2 failed); the e2e job skipped by the `needs: ladder` gate.

Interim cycles, each finding one fact:

| run | what it taught | fix |
|---|---|---|
| 50810600283 | e2e: the crafting table did not open | the harness stance (later phases) |
| 50833680271 | first green e2e - but vacuous on the break: the creative placement kept the held stack, so the "picked up" read came from the hand, not the drop | the harness now clears the hand and breaks in survival |
| 50921336638 | e2e: the broken clipboard dropped 0 of itself (the template's `requires_tool`) | investigated |
| 50926672621 | the same failure re-observed | investigated |
| 50931741942 | e2e: the broken clipboard left no clipboard to pick up (the same cause, past the removed client-side `drops` assertion) | `requires_tool = false` |
| 50940391794 | final: fmt `EXIT:0`, **124 tests**, clippy `-D warnings` `EXIT:0` (0 warnings), package x2 `BUILD_CMP=identical`, `CHECK_EXIT=0`, `FITS_EXIT=0`, e2e default `PASS` + `EXIT:0`, inverted `SELFTEST=1` `EXIT:1` naming the clipboard | requires_tool=false + the click/support harness legs |

### In-game assertions (the clipboard phase, The End; accepted run 50940391794)

| assertion | value in the log |
|---|---|
| the placed state reads its facing | `clipboard placed: bibliocraft:clipboard[facing=south,waterlogged=false]` |
| the item's content edits through the command | `BIBLIO_CLIPBOARD from=held slot=0 title=Notes active=0 pages=2 filled=1 line0=HELLO box0=check` |
| line 9 is refused | `BIBLIO_CLIPBOARD error=line-out-of-range line=9 max=9` |
| placement copies the content into the block entity | `BIBLIO_CLIPBOARD from=block pos=28,84,2 block=bibliocraft:clipboard title=Notes active=0 pages=2 filled=1 line0=HELLO box0=check` and `28, 84, 2 has the following block data: "Notes"` |
| the click opens no menu; a barrel click does | `clipboard click screen: playing` + `a barrel click opens 27 slots (the differential), the clipboard click opens none` |
| it stays when its support is removed | `the clipboard stays when its support is removed (it declares no survival rule)` |
| the loot table resolves | `the clipboard loot table resolves: /loot gave one` |
| the survival break drops it and the pickup reads the content | `break report: drops=1 picked_up=0 left=1` then `BIBLIO_CLIPBOARD from=held slot=1 title=Notes active=0 pages=2 filled=1 line0=HELLO box0=check` |
| 8 states bind | `8 declared states bind (facing x waterlogged)` |
| an empty hand is refused | `BIBLIO_CLIPBOARD error=empty-hand` |
| inverted SELFTEST (this slice's assertion first) | `FAIL: SELFTEST: expected the clipboard to read 99 pages, found '1' ...` + `EXIT:1` |

### Coverage (this slice's family)

| family | state |
|---|---|
| the clipboard block + item + 8 states | tested: the clipboard phase (placed facing=south, 8 states bind, an empty hand refused) |
| content model + the editor command | tested: seven runtime rules + `the clipboard phase` (title/line/box/next/prev, line 9 refused) |
| content copy to the block entity and its saved data | tested: the block readout + `data get block` |
| the break drop carries the content | tested: the survival break and the pickup |
| click behaviour | tested: no menu opens (no container upstream), a barrel differential opens 27 |
| support removal | tested: it stays (upstream declares no `canSurvive`) |
| the client screen, the BER page renderer, the sync packet | not ported (client-only; `/bibliocraft clipboard` is the editor) |
| the printing-table merging/cloning families | not ported (that machine's deferred families) |
| advancements | not carried |
| the brief's menu/slot legs | not applicable: no container upstream (`slots(CLIPBOARD)=None`, `menu(CLIPBOARD)=None`) |

### Verification (0.2.26)

| check | result |
|---|---|
| `cargo test` (hosted, run 50940391794) | **124 passed, 0 failed** |
| `cargo clippy --all-targets -- -D warnings` (hosted) | `EXIT:0`, 0 warnings |
| `cargo fmt --check` (hosted) | `EXIT:0` |
| package x2 (`hmod-package-50940391794`) | `BUILD_CMP=identical`, **5,019,285 B**, sha256 `9fe6c3e60bc56d8fcd22fa69ff3fe6cc8d2591e08d8ec9a4ac4a729715ee5684`, version inside 0.2.26, deployed by `gh-slice.sh mirror` |
| `cargo horizon-mod check` / `fits --build 7ec3f5b` (hosted) | `CHECK_EXIT=0` / `FITS_EXIT=0` |
| `tools/gen_content.py` twice | idempotent (the tree hash unchanged: `566c61ab7f41a299595f556d126d3e2aa61f5994c73cab2dc2332f17a2630983` after the fix) |
| `verify-sdk-package.py bibliocraft` | 1/1 (after the mirror) |
| `check-slice.py bibliocraft --strict --shots` | ok |
| `check-e2e-logs.py bibliocraft --strict --shots` | ok |
| `check-skills.py --notes ports/bibliocraft --strict` | PASS |
| `check-skills.py --vision ...` / `--ci ...` | PASS |

Visual: screenshots read-open 1 frame(s), sha256 eba9adb3887afa9bb37aebb8a94395671d44e4b85ce7f27b4b0cdff77fe116e9, verdict recorded (a valid non-blank 1280x720 render of the clipboard area: the chat lines the assertions parse - the block readout, the saved title and the neighbour writes - are legible; no pixel-level claim; the other 22 frames are hashed in shots-50940391794/shots-manifest.txt), PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04; ROUTE_ADMISSION queue-backlog-bypassed with GHSLICE_ADMISSION_BYPASS=1); single backend: no other backend tried

### Changelog (0.2.26)

> 0.2.26 - slice 26: the clipboard. A facing block entity holding a title, an active page and up to
> fifty pages of nine lines and nine checkboxes, edited by `/bibliocraft clipboard` (the client
> screen's replacement), copied from the item on placement and given back on the drop. What changed
> since 0.2.25 for api 0.2: runtime gained Family::Clipboard, CLIPBOARD, CLIPBOARD_MAX_PAGES,
> CLIPBOARD_MAX_LINES, CheckboxState, ClipboardPage, ClipboardContent, clipboard_shape (7 tests);
> support gained ClipboardPart, ClipboardItemPart, the block_drops content patch and the clipboard
> command; the package gained the block (8 states, its shape, model and blockstate), the item, the
> three textures, the shaped recipe, the loot table, lang and the tab. Proven hosted: ladder green,
> the placed facing, the command edits and the line-9 refusal, the content in the block entity and
> its saved data, no menu on click (a barrel differential), it stays without a support, 8 states
> bind, the survival break drops it with its content, the pickup reads it, an empty hand is refused,
> SELFTEST inverted. Still open: the client screen and BER (client-only), the printing table's
> clipboard merging/cloning families, and the remaining furniture.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

## Topup re-gate (2026-12-22) - the two pin-blocked rows re-checked at `7ec3f5b` (evidence-only, no product change)

Gate (evidence `../_shared/evidence/bibliocraft-topup/regate27.log`): the scoped brief is
`var/migration/brief-slice-bibliocraft-topup.md`, re-dispatched after slice 26 (the clipboard)
already shipped; the orchestrator's instruction for this pass is to re-run the pin-gated surface
checks at `7ec3f5b` and record a new slice section with no product change expected. `licence-gate.py
bibliocraft` -> `bibliocraft: MIT  status=ported -> dispatchable` (exit 0); `dispatch-gate.py
bibliocraft` -> `bibliocraft: registry -> OURS on main (status=ported): publish an Update, never an
Add` (exit 0); `precheck-mod.py bibliocraft` -> `already ported - not a new dispatch` (exit 3, a
continuation slice). Registry state re-read through `gh` (2026-12-22): `horizon-rust/horizon-mods`
`mods/bibliocraft.toml` on `main` heads **0.2.26** (sha256 `9fe6c3e6…`, the delivered package) and
**no bibliocraft PR is open**. Delivered package re-measured, unchanged: **5,019,285 B** sha256
`9fe6c3e60bc56d8fcd22fa69ff3fe6cc8d2591e08d8ec9a4ac4a729715ee5684`, `horizon-mod.toml` version
0.2.26, pin `7ec3f5b46c…` / mixins `e59da909…`. No version bump: no product byte changed.

### Pin surfaces, re-gated one by one (exact symbol greps in the gate log)

| row | exact check at `7ec3f5b` | result | verdict |
|---|---|---|---|
| `blocked(start_riding_target Target::General)` (the seat entity) | `surface.json` `start_riding_target` / `Target::General`; `start_riding` in api-source; `Target::General(u32)` in the pin; the vehicle match in `native_riding_preconditions` | 0 / 0 hits; the SDK host call exists (`mod_api_generated_host.rs:1459`, `EntityRef` handles only); `commands/mod.rs:121` declares `General(u32)`; `native_entity_riding.rs:518-533` matches only `Mob/Boat/Cart/Stand/Other` and returns `None` for the rest | **unchanged - still blocked** |
| `blocked(count_bookshelves)` (the bookcase's enchanting filled count) | `surface.json` `count_bookshelves` / `enchant_power*`; `count_bookshelves` and `enchant_power_provider` in api-source; the pin route | 0 hits / 15 `enchant_power_bonus`; 0 / 0; `bookshelves.rs:13` `count_bookshelves`, `:52` `block_listens(EnchantPowerBonus)`, `:57` `native_enchant_power_bonus` (`native_hooks/enchant_power_bonus.rs:6`) | **dispatch present; the recorded in-game count 0 stands** |

The second row is the one nuance worth keeping: the hook *is* dispatched at this pin (unlike
`0a875da`), so the block is no longer "never dispatched". What slice 3 measured at this same pin is
that a real launch counts `info.bookcases: 0` for a vanilla bookshelf too (runs 49676634486,
49678906410, 49679943811, 49681090308, 49684161889), i.e. an engine-side tag/provider gap in the
launch, not this mod's behaviour. No in-game leg ran this dispatch, so that measurement is not
re-taken and the verdict stays as recorded.

### Coverage (this re-gate)

| family | state |
|---|---|
| seat entity / riding | `blocked(start_riding_target Target::General)` - re-checked, unchanged |
| the bookcase's enchanting filled count | `blocked(count_bookshelves)` - re-checked, unchanged |
| the label's live dynamic-light relight, the full wall-torch sturdiness | unchanged port-local readings of the same pin; not re-opened (no new pin surface) |
| every other family | unchanged from slice 26 (the delivered 0.2.26 package) |

### Verification

| check | result |
|---|---|
| `licence-gate.py bibliocraft` | exit 0, `dispatchable` |
| `dispatch-gate.py bibliocraft` | exit 0, `OURS on main` |
| `precheck-mod.py bibliocraft` | exit 3, continuation only |
| registry `main` head / open PRs | 0.2.26 / none |
| delivered package | 5,019,285 B sha256 `9fe6c3e6…5684` (unchanged) |
| `check-slice.py bibliocraft --strict` | ok |
| `check-e2e-logs.py bibliocraft --strict` | ok |
| `check-skills.py --notes ports/bibliocraft --strict` | PASS |
| `check-skills.py --vision …` / `--ci …` | PASS |
| `verify-sdk-package.py bibliocraft` | 1/1 |

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

Visual: headless (no in-game leg ran this dispatch: an evidence-only re-gate of the pin-blocked rows, the pin is unchanged 7ec3f5b and the package is unchanged), no frames, no visual claim

CI: backend=none (no CI dispatch: evidence-only re-gate at 7ec3f5b, both rows pin-blocked, no product bytes changed)

No changelog: no product byte changed (the package stays 0.2.26, sha256 `9fe6c3e6…5684`). Next family
proposed in the slice report: the slotted book (`content/slottedbook/`).

## Slice 27 (0.2.27, 2026-12-25) - the slotted book

Gate (evidence `../_shared/evidence/github-actions-probes/bibliocraft/run-51707016634/`):
the scoped row is the brief `var/migration/brief-next-hy4-bibliocraft.md` (the slotted book, from
the re-gate report's tail `## Next slice`). `licence-gate.py bibliocraft` ->
`bibliocraft: MIT  status=ported -> dispatchable` (exit 0); `dispatch-gate.py bibliocraft` ->
`bibliocraft: registry -> OURS on main (status=ported): publish an Update, never an Add`
(exit 0); `precheck-mod.py bibliocraft` reports the continuation slice (`already ported - not a
new dispatch`). Manifest before the slice: 0.2.26 at `7ec3f5b` / game 26.3, delivered package
**5,019,285 B** sha256 `9fe6c3e60bc56d8fcd22fa69ff3fe6cc8d2591e08d8ec9a4ac4a729715ee5684`; no
open bibliocraft PR; `main` heads 0.2.26, so **0.2.27 is the next unused version**. Re-cut with
`ports/tools/repin-port.sh bibliocraft --bump patch --apply` -> `horizon-mod.toml` version
**0.2.27**, `game = "26.4.1"`, `horizon = "ee172b7b26ebc080a62d0914363e5e3c4de68c84"`, `mixins =
"4b21053b491513f3991272cca1898e39889de06c"`, `.horizon/sdk/` staged from
`ports/_shared/sdk/ee172b7/`; `Cargo.toml` version 0.2.27.

### The exact census (upstream `src/main/generated` and `src/main/resources`)

| category | jar | carried |
|---|---:|---:|
| classes | `SlottedBookItem`, `SlottedBookMenu` (+`SlottedBookSlot`, `ViewSlot`), `SlottedBookContainer`; client `SlottedBookScreen` | - |
| blockstates / block models / loot / tags | none (it is an item, not a block) | none |
| item model (`items/slotted_book.json`) | 1 (vanilla `minecraft:item/written_book` model) | 1 |
| recipe (`slotted_book.json`, shapeless `minecraft:book` + `#bibliocraft:labels`) | 1 | 1 |
| lang keys (`item.bibliocraft.slotted_book`, `.text`) | 2 | 2 |
| advancements | 1 (recipe unlock only) | - (as every family here) |

### Upstream read (tag `26.1.2-1.7.1`, behaviour only)

| area | file | extracted |
|---|---|---|
| item | `content/slottedbook/SlottedBookItem.java` | `extends Item`, `isFoil` always true, `use` opens `SlottedBookMenu` with the hand; `BCItems.SLOTTED_BOOK` `stacksTo(1)` |
| container | `content/slottedbook/SlottedBookContainer.java` | `SimpleContainer(1)` reading `DataComponents.CONTAINER` and writing it back on `setChanged` - the slot lives on the stack, not a block entity |
| menu | `content/slottedbook/SlottedBookMenu.java` | `SlottedBookSlot(0)` at `(80, 34)` refusing another slotted book (`mayPlace`); the player's 36 inventory slots at `(8 + j*18, 141 + i*18)`, each a `ViewSlot` (no pickup, no placement) while it holds a slotted book; `stillValid` while the hand holds one |
| client | `client/screen/SlottedBookScreen.java` | 176x223 texture screen with the `.text` key caption (client-only) |

### What shipped (0.2.27)

- **`bibliocraft:slotted_book`** - the item (`horizon/item/slotted_book.json`: `minecraft:book`
  template, `max_stack_size: 1`, `minecraft:enchantment_glint_override: true`), its item
  definition (`items/slotted_book.json` -> `minecraft:item/written_book`), its shapeless recipe
  (book + `#bibliocraft:labels`), both lang keys and the creative-tab entry.
- **The one-slot item container** - `r.item_container(&book, ...)` answers 1 slot on the stack's
  `minecraft:container` component (`ITEM_ITEMS`), so slot 0's contents persist on the held stack
  across closing and reopening the menu.
- **The menu** - `bibliocraft:slotted_book` declared at `data/bibliocraft/horizon/menu/
  slotted_book.json` (`{"slots": 1}`). `SlottedBookItemPart::use_item` opens it blockless with
  `PlayerRef::open_mod_menu` and backs slot 0 with `MenuSlotPlace::HeldItem { hand, slot: 0 }`
  (`PlayerRef::back_mod_menu_slots`); `SlottedBookMenuPart` supplies the 176x223 `menu_screen`
  (one slot at `[80.0, 34.0]`, the player inventory at `(8.0, 141.0)`), `menu_slot_rules` (refuses another slotted book in the container slot) and `menu_slot_pickup`
  (a slotted book in the player's inventory is view-only). `can_fit_inside_container_items`
  refuses a slotted book nested inside an item container.
- **The pure rules** in `runtime.rs`: `SLOTTED_BOOK`, `SLOTTED_BOOK_SLOTS`,
  `SLOTTED_BOOK_MENU`, `slotted_book_slot_accepts`, `slotted_book_view_slot`, with two tests
  (`the_slotted_book_is_a_one_slot_item_container_and_menu`,
  `the_slotted_book_refuses_itself_and_views_other_books_read_only`).

### Pin findings fixed in the slice

1. **`ee172b7`'s packer checks model texture ids in the mod namespace.** First hosted package
   build at the new pin (run 51685851389) failed in `package-build.log`:
   `assets/bibliocraft/models/block/fancy_gold_lantern_hanging.json: the texture
   bibliocraft:block/gold_chain ... is not a file of this mod` (17 hanging gold lantern models
   from slice 10). The upstream MIT `textures/block/gold_chain.png` is now carried by
   `tools/gen_content.py`; the package builds again. Not a slotted-book change.
2. **`ee172b7` opens a content block's declared menu on a plain use that returns Pass**
   (`game/items/use_hand.rs:272-285` -> `open_block_effect_menu` / `open_mod_menu`). The label's
   plain click over a block with no menu behind used to `Continue` (PASS), which now opened the
   label's own 3-slot menu (`FAIL: the click on a label over stone opened a menu`, runs
   51692414319 and 51698567811). The label's plain-click path now sets
   `event.use_block = TriState::False` and continues: the block's own use (and the label's own
   menu) is skipped while the item's use/placement proceeds, as upstream's PASS forwarding to
   the block behind does. Verified by the passing label-over-stone assertion in the default e2e.

### Deviations (recorded, not faked)

1. **The client screen is not ported** (`SlottedBookScreen` texture/caption): the menu layout is
   drawn by `SlottedBookMenuPart::menu_screen` (the slot and the player inventory), the title is
   "Slotted Book".
2. **The menu closes on the next click after the hand stops holding the book**, not on a tick:
   the pin's `back_mod_menu_slots` re-checks its `HeldItem` binding before each click / change
   notice (`native_menu_places.rs`).
3. **The `.text` tooltip caption is carried as the lang key only** (the client screen drew it).
4. **No advancements** are carried, as for every family here.

### Upstream defects fixed

**None found in this slice.** `SlottedBookContainer.setChanged` writing `DataComponents.CONTAINER`
and the `ViewSlot` rules are consistent with their data; the recipe's `#bibliocraft:labels` tag
exists as the port's 12 labels.

### Red -> green, hosted

| run | what it showed | fix |
|---|---|---|
| 51676230224 | **RED**: unit `EXIT:101`, 11 `E0425` for the missing slotted-book rules; e2e skipped | add the runtime rules/functions/tests |
| 51688743486 | ladder green (126 tests; package 5,026,332 B `58f892b9…`); e2e `FAIL: slotted book: taking the result gave no slotted book` (craft_check did not deposit the cursor stack) | craft_check: deposit slot 200 into a free inventory slot, then check inventory + grid |
| 51692414319 | ladder green; e2e `FAIL: the click on a label over stone opened a menu` | investigate: `ee172b7` `use_hand.rs:272-285` |
| 51698567811 | ladder green; same label-over-stone failure (a timing wait did not address the cause) | label plain click sets `event.use_block = TriState::False` and continues |
| **51707016634** | **GREEN**: fmt `EXIT:0`; **126 passed, 0 failed**; clippy `EXIT:0` 0 warnings; package x2 `BUILD_CMP=identical`, **5,026,587 B**, sha256 **`824c2494969370c74a3830ff4f36099e5dbd7e9f55958a0687b6d9f55ccf35b3`**; `CHECK_EXIT=0`; `FITS_EXIT=0`; e2e default `PASS` + `EXIT:0`; inverted `SELFTEST=1` `EXIT:1`; `SHOT_GATE=PASS` frames=24 | - |

### In-game assertions (the slotted book phase, The End; accepted run 51707016634)

| assertion | value in the log |
|---|---|
| the shapeless recipe crafts and consumes both ingredients | `slotted book -> {"count": 1, "item": "bibliocraft:slotted_book", "slot": 200}`, `slotted book taken -> ["bibliocraft:slotted_book", null, ...] grid left: []` |
| using the held book opens a one-slot menu | `slotted book menu opened with 1 container slot` |
| a diamond goes into the backed slot | `container_item 300 reads minecraft:diamond and the held stack's minecraft:container carries it`; `held slotted book container component: ... [{item: {id: "minecraft:diamond"}, slot: 0}]` |
| the diamond survives close and reopen | `the diamond survives close and reopen on the held stack` |
| another slotted book in the inventory is view-only | `the second slotted book's inventory slot is view-only: no pickup and no placement` |
| taking the diamond back empties the slot | `the diamond was taken back out and slot 300 is empty` |
| inverted SELFTEST | `FAIL: SELFTEST: expected the slotted book menu to show 2 container slots, found '1' (selftest, must fail) - the slotted-book assertion can fail (this exit 1 is the proof)` + `EXIT:1` |

### Coverage (this slice's family)

| family | state |
|---|---|
| the slotted book item, its model, recipe, lang and tab entry | tested: the craft (ingredients consumed), the tab/creative list, the item gives |
| the item's one-slot `minecraft:container` storage | tested: menu slot 300, the `SelectedItem` component, close/reopen persistence, take back out |
| the blockless menu (`SlottedBookMenu`) | tested: opens on use with 1 container slot, the `ViewSlot` refusal |
| the slot rules (no nesting, view-only inventory copies) | tested: two runtime rules + the inventory view-only leg |
| the client screen (`SlottedBookScreen`) and its `.text` caption | not ported (menu_screen layout only; lang key carried) |
| advancements | not carried |

### Verification (0.2.27)

| check | result |
|---|---|
| `tools/gen_content.py` | exit 0; package regenerated (slotted book + gold_chain carried) |
| `cargo fmt --check` (hosted 51707016634) | `EXIT:0` |
| `cargo test` (hosted 51707016634) | **126 passed, 0 failed** (`unit.log` `EXIT:0`) |
| `cargo clippy --all-targets -- -D warnings` (hosted) | `EXIT:0`, 0 warnings |
| package x2 (hosted) | `BUILD_CMP=identical`, **5,026,587 B**, sha256 `824c2494…f35b3` |
| `cargo horizon-mod check` / `fits --build ee172b7` | `CHECK_EXIT=0` / `FITS_EXIT=0` |
| e2e default / inverted SELFTEST | `PASS` + `EXIT:0` / `EXIT:1` (naming the slotted book) |
| shots | 24 PNGs exported, `SHOT_GATE=PASS`; slotted-book.png read-open + verdict (`shots-verdict-51707016634.txt`), PNGs deleted |
| `verify-sdk-package.py bibliocraft` | 1/1 |
| `check-slice.py bibliocraft --strict --shots` | ok (CF gate after publish) |
| `check-e2e-logs.py bibliocraft --strict --shots` | ok |
| `check-skills.py --notes ports/bibliocraft --strict` | PASS |
| `check-skills.py --vision …` / `--ci …` / `--cf …` | PASS |

### Changelog (0.2.27)

> 0.2.27 - slice 27: the slotted book. A held item (one per stack, glinting) carrying a one-slot
> container on its `minecraft:container` component, opened by a use click: its menu shows the
> one slot and the player inventory, refuses another slotted book, and marks slotted books in
> the inventory view-only; the shapeless recipe is a book plus a label. What changed since
> 0.2.26 for api 0.2: `runtime.rs` gained `SLOTTED_BOOK`/`SLOTTED_BOOK_SLOTS`/
> `SLOTTED_BOOK_MENU`, `slotted_book_slot_accepts`, `slotted_book_view_slot` (2 tests);
> `support.rs` gained `SlottedBookItemPart` (`use_item` -> `open_mod_menu` + `back_mod_menu_slots`,
> `can_fit_inside_container_items`) and `SlottedBookMenuPart` (`menu_screen`, `menu_slot_rules`,
> `menu_slot_pickup`), the `item_container` registration, and the label's plain click now denies
> the block's use so `ee172b7` does not auto-open the label menu; the package gained the item
> definition, recipe, lang keys, tab entry and the MIT `gold_chain` texture the packer checks at
> `ee172b7`. Proven hosted (run 51707016634): fmt/tests/clippy/package x2/check/fits, the craft,
> the one-slot menu backed by `minecraft:container`, close/reopen persistence, the view-only copy,
> the take-back, SELFTEST inverted. Still open: the client screen, the seat entity
> (blocked), the bookcase enchanting filled count (blocked), the remaining furniture.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 1 frame(s), sha256 04ae094f7151f753453e129399cc4830a946b12af7d2ccd7c7b0f6bc4b34b0d5, verdict recorded (a valid non-blank 1280x720 render of the Slotted Book menu: the title "Slotted Book", its one container slot holding a diamond, the Inventory grid with the slotted book in the first hotbar slot, and the chat lines the assertions parse; no pixel-level claim; the other 23 frames are hashed in shots-51707016634/shots-manifest.txt), PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04; GHSLICE_ADMISSION_BYPASS=1 queue-backlog bypass on runs 51676230224/51688743486/51692414319/51698567811, run 51707016634 github-ok); single backend: no other backend tried

PR 4026 https://github.com/horizon-rust/horizon-mods/pull/4026
ROUTE_DECISION backend=cloudflare kind=release_validation_result mod=bibliocraft version=0.2.27 build=8e589b60-9123-4ea5-88ba-3ec41d9b3fd2 trigger=push_event outcome=success version_id=b5ba555d-4c68-4031-a24a-b509ac501d50 sha256=824c2494969370c74a3830ff4f36099e5dbd7e9f55958a0687b6d9f55ccf35b3 size=5026587
BUILD_UUID=8e589b60-9123-4ea5-88ba-3ec41d9b3fd2
VERSION_ID=b5ba555d-4c68-4031-a24a-b509ac501d50
LIVE_VALIDATION=PASS mod=bibliocraft version=0.2.27 sha256=824c2494969370c74a3830ff4f36099e5dbd7e9f55958a0687b6d9f55ccf35b3 size_bytes=5026587
EXIT:0

## Slice 28 — texture compliance: own-generated page, chain and crafter glass (0.2.28, 2026-12-26)

The PR reviewer blocked #4026 (0.2.27) because the package shipped Mojang-derived
textures: `assets/bibliocraft/textures/item/typewriter_page.png` was vanilla
`item/paper.png` with text lines drawn over it, and
`assets/bibliocraft/textures/block/gold_chain.png` was a gold recolour of vanilla
`block/iron_chain.png` (identical link pixels). A full scan of all 26 package
textures against the prepared 26.4.1 assets also found a third stale copy:
`assets/bibliocraft/textures/block/fancy_crafter_glass.png` was still the
upstream file (an edit of vanilla `block/glass.png`) because `gen_content.py`
had been changed to paint `OUR_GLASS` without regenerating the committed asset.

**Fix (own generated art, no vanilla references needed):** `tools/gen_content.py`
now paints all three textures with its own deterministic pixel palettes and
patterns (`OUR_PAGE`, `OUR_CHAIN`, `OUR_GLASS`) instead of copying upstream's
files; the unused `lantern_model` helper was removed. The page is a bordered
parchment sheet with dark ink lines (own silhouette, 16x16), the gold chain is a
hand-drawn interlocking link column in gold tones (top-left 6x3 holds the first
link the lantern templates sample), and the crafter glass is our own 12x6 pane
tint. `gen_content.py --check` regenerates into a scratch tree and compares
`assets/` and `data/` byte-for-byte: it was RED before the fix (3 differences)
and is GREEN after (exit 0).

| texture | old sha256 (0.2.27) | new sha256 (0.2.28) |
|---|---|---|
| `block/typewriter_page.png` → `item/typewriter_page.png` | `382f144dbcd068ce69d9aac11800baf82610cfcb85da5e335b416b8c45f1a3d1` | `fcc54ad719404c677fc8ef4173c01ba7db6390235bf6ae976813746a48f159ff` |
| `block/gold_chain.png` | `3694ae06d2ca83c2ed37c7c18af6f883be86305c1e2d15712bb090b188f1c5a5` | `d46a08aac98606edd60d30afe3a137206ff523f78a27601dc39c13609f7cf134` |
| `block/fancy_crafter_glass.png` | `c5068d89db8de36ccf66cb2accbeaf778f8f64180f662ba90e79d70956f7bbd9` | `d7f20ded76ceef4c1f4b6b55c780047c8a810e3382335bce35185c65930f0587` |

**Scan result:** all 26 textures in the delivered 0.2.28 `.hmod` were compared
against the prepared Minecraft 26.4.1 assets (byte sha256 + exact RGBA pixels +
alpha-mask/luminance structure): zero are byte- or pixel-identical to any
vanilla texture; the only structural matches were the known three now
repainted. The new page has 0.391 best pixel match against vanilla, the chain
0.781 and the glass 0.863 (normal unrelated 16x16 art). Package listing confirms
the three generator hashes above and no other Mojang-derived bytes; the 23
remaining textures are upstream's own MIT art (fancy lantern/display case glass,
disc rack, sword pedestal, clock hand, typewriter platen paper, fancy sign,
cookie jar, crafter back/left/right, printing tables, iron armor stand,
clipboard). `README.md`/`CONTENT.md` and the generator docstring now say the
three textures are the port's own generated art.

**Harness flake fixed (not product behaviour):** the first hosted run at
0.2.28 (51893750625) passed the ladder and package but failed in the pre-existing
fancy-lamp phase: `FAIL: cannot place bibliocraft:red_fancy_gold_lamp at
24,81,22` (`no visible face ... it needs a solid neighbour in reach`). Root
cause: `place_lamp_at` teleported the player to y=$2 (81 for hanging/wall lamps)
above the y=79 platform, so during the 4-tick wait the player was still falling;
from above the ceiling stone's bottom face is hidden by its front face, and
`aim_block` could not see the required face. The helper now stands the player
on the platform (y=80) with a 6-tick wait; the hanging/wall/standing lamp
placements pass in run 51895394887. This is a harness timing fix only; the
package bytes are unchanged between the two runs.

### Red → green, hosted (GitHub Actions, `test/github-actions-bibliocraft`)

| run | result |
|---|---|
| 51893750625 | ladder GREEN (`fmt EXIT:0`; 126 passed; clippy `EXIT:0` 0 warnings; package x2 identical **5,026,423 B** sha256 `440333ef…3996`, `CHECK_EXIT=0`, `FITS_EXIT=0`); e2e failed on the lamp placement race (`FAIL: cannot place bibliocraft:red_fancy_gold_lamp at 24,81,22`), `SHOT_GATE=SKIP reason=e2e-failure` |
| **51895394887** | **GREEN** (headSha `343f8626a48a0c70f79b6c0bc2f4b5814887d7e1`): `fmt EXIT:0`; **126 passed, 0 failed**; clippy `EXIT:0`, 0 warnings; package x2 `BUILD_CMP=identical`, **5,026,423 B**, sha256 **`440333ef16dd956750907243e954431b7884a9f28a3234353d6305a3957a3996`**, `CHECK_EXIT=0`, `FITS_EXIT=0`; e2e default `PASS` + `EXIT:0`; inverted `SELFTEST=1` `EXIT:1`; `SHOT_GATE=PASS` frames=24 |

Logs mirrored under `ports/_shared/evidence/github-actions-probes/bibliocraft/run-51895394887/`
(`fmt.log`, `unit.log`, `clippy.log`, `package-build.log`, `package-2.log`,
`package-manifest.txt`, `package-check.log`, `package-fits.log`, `e2e-human.log`,
`e2e-selftest.log`, `shot-gate.txt`, `verdict.txt`); shots manifest under
`ports/_shared/evidence/bibliocraft/shots-51895394887/shots-manifest.txt`, verdict
in `shots-verdict-51895394887.txt`; 103 older residual PNGs swept and recorded in
`ports/_shared/evidence/SCREENSHOT-HASHES.txt`.

### Coverage (this slice)

| family | state |
|---|---|
| `typewriter_page.png` item texture | fixed: own generated bordered parchment with ink lines; rendered in the printing-table screenshot hotbar; zero vanilla bytes |
| `gold_chain.png` hanging lantern chain | fixed: own generated gold interlocking links; rendered gold on the hanging lantern in `lanterns.png`; zero vanilla bytes |
| `fancy_crafter_glass.png` crafter panes | fixed: regenerated with the generator's own `OUR_GLASS`; rendered in `fancy-crafter.png`; zero vanilla bytes |
| all other 23 carried textures | scanned: upstream MIT originals, zero vanilla byte/pixel copies |
| product behaviour (126 tests, all e2e families) | unchanged; full hosted e2e PASS + SELFTEST inverted |
| seat entity / bookcase enchanting filled count | unchanged `blocked(start_riding_target Target::General)` / `blocked(count_bookshelves)` |

### Verification (0.2.28)

| check | result |
|---|---|
| `tools/gen_content.py --upstream … --check` | exit 0 (`assets/ and data/ match the generator`) |
| `cargo fmt --check` (hosted 51895394887) | `EXIT:0` |
| `cargo test` (hosted 51895394887) | **126 passed, 0 failed** (`unit.log` `EXIT:0`) |
| `cargo clippy --all-targets -- -D warnings` (hosted) | `EXIT:0`, 0 warnings |
| package x2 (hosted) | `BUILD_CMP=identical`, **5,026,423 B**, sha256 `440333ef…3996` |
| `cargo horizon-mod check` / `fits --build ee172b7` | `CHECK_EXIT=0` / `FITS_EXIT=0` |
| e2e default / inverted SELFTEST | `PASS` + `EXIT:0` / `EXIT:1` (naming the slotted book) |
| shots | 24 PNGs exported, `SHOT_GATE=PASS`; all 24 read-open with verdict (`shots-verdict-51895394887.txt`), PNGs deleted |
| package texture audit | 26 entries, zero vanilla byte/pixel copies, 3 own-generated shas match generator |
| `verify-sdk-package.py bibliocraft` | 1/1 |
| `check-slice.py bibliocraft --strict --shots` | ok (CF gate after publish) |
| `check-e2e-logs.py bibliocraft --strict --shots` | ok |
| `check-skills.py --notes ports/bibliocraft --strict` | PASS |
| `check-skills.py --vision …` / `--ci …` / `--cf …` | PASS |

### Changelog (0.2.28)

> 0.2.28 - texture compliance fix for the 0.2.27 PR blocker. Repainted the three
> Mojang-derived textures with own deterministic art in `tools/gen_content.py`
> (`typewriter_page.png`, `gold_chain.png`, `fancy_crafter_glass.png`; old shas
> `382f144d…`, `3694ae06…`, `c5068d89…`; new `fcc54ad7…`, `d46a08aa…`,
> `d7f20ded…`), added `--check` reproducibility verification, and scanned all 26
> package textures against vanilla 26.4.1 (zero byte/pixel copies). Also fixed a
> pre-existing e2e lamp-placement fall race in `place_lamp_at`. Proven hosted
> (run 51895394887): fmt/tests 126/clippy/package x2 identical 5,026,423 B sha256
> 440333ef16dd956750907243e954431b7884a9f28a3234353d6305a3957a3996/check/fits,
> e2e PASS + SELFTEST inverted, SHOT_GATE=PASS 24 frames.

Skills: superpowers/using-superpowers, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

Visual: screenshots read-open 24 frame(s), sha256 824e9c734971b310cc6c17797d0907dec5953ed6f787b75c9b520676055a4bdf (typewriters), 3eb5c4f5a9e209a7b3b02aa14b712ddadacb76b82590422cbcc51298e41049ad (lanterns, gold chain visible), 6f1d36f9482f74d534f6dc23686880fa106101c983d45538c850034925c1cb6a (fancy-crafter), 4b6a7d549e67926829f587f21bc36689a8c2e12535e43b8f567ccfc8378cf58b (printing-tables, new page item in hotbar), verdict recorded (all 24 frames non-blank 1280x720 renders agreeing with the parsed assertions; the new page, gold chain and crafter glass render as own art; all 24 hashes in shots-51895394887/shots-manifest.txt), PNGs deleted

CI: backend=github (ROUTE_DECISION backend=github kind=full runner_label=ubuntu-24.04; run 51893750625 ladder success e2e failed on the lamp placement race, fixed in place_lamp_at; run 51895394887 green github-ok); single backend: no other backend tried
