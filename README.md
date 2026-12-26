# Bibliocraft Legacy — Horizon port

A clean-room Rust/content port of **Bibliocraft Legacy 26.1.2-1.7.1**
(`MinecraftschurliMods/Bibliocraft-Legacy`, MIT) for Minecraft 26.4.1 on
Horizon's pinned SDK build `ee172b7`.

What the port implements so far, family by family:

- **Furniture blocks** with their upstream states and shapes: the bookcase and
  shelf (`facing` × `waterlogged`), the potion shelf (the same states, with a
  3 × 4 cell grid), the label (a 3-slot wall container), the seat (`occupied` ×
  `waterlogged`), the
  desk bell, the connecting table (`type` × `facing`), the fancy lamps and
  lanterns (`type` × `facing` × `lit` × `waterlogged`) in gold and iron, clear
  or in all 16 colours, the display cases (`facing` × `open` ×
  `waterlogged`) in a floor and a wall form, the cookie jar (`open` ×
  `waterlogged`), the disc rack with its wall form (`facing` ×
  `waterlogged`), the dinner plate (`progress` × `waterlogged`), the tool
  rack (`facing` × `waterlogged`), the fancy crafters
  (`facing` × `powered` × `waterlogged`), and the
  sword pedestal (`facing` × `waterlogged`), the clock family
  (`facing` × `waterlogged` × `powered`, the grandfather adding `half`), the
  typewriter (`paper` × `facing` × `waterlogged`), the printing tables
  (`facing` × `waterlogged`), the two-block fancy armour stands (`half` ×
  `facing` × `waterlogged`), the seat backs (`type` × `facing` ×
  `waterlogged`, five type items per block, surviving only on a seat), and the
  clipboard (`facing` × `waterlogged`, one block whose block entity holds the
  pages).
- **Every wood type and colour**: 12 wood bookcases/shelves/potion shelves/
  tool racks/labels/tables, 192 seats
  (16 colours × 12 woods), 34 lamps, 34 lanterns, 192 display cases (plus
  192 wall display cases that share their item), one cookie jar, one
  dinner plate, one sword pedestal, the fancy, wall and grandfather clocks
  in every wood type (the wall clock shares the fancy clock's item), 17
  typewriters (the clear one and 16 colours), the two printing tables
  (the clear and the iron one), the fancy armour stands of every wood
  type plus the iron one, 192 seat backs with their 960 type items
  (five per block), and the clipboard.
- **Storage**: the bookcase is a 16-slot, books-only block entity whose
  `redstone_book` in slot *n* makes a comparator answer *n*; the shelf is a
  plain 4-slot one; the potion shelf is a 12-slot, potion-only one whose cells
  each swap with the hand when clicked; the cookie jar is an 8-slot,
  cookie-only one whose `open` state a comparator answers 15 while its menu is
  open. The disc rack is a 9-slot, disc-only one whose hit slots each swap
  with the hand when clicked, in a floor and a wall form that share one item.
  The tool rack is a 4-slot, tool-only one (one item per slot) whose cells
  each swap with the hand when clicked from its facing side, opening its
  menu otherwise. The label is a 3-slot one whose plain click is forwarded to
  the block behind it and whose sneak click opens its menu. The fancy armour stands are
  four-slot ones whose slots take only the armour piece for their equipment
  slot (head, chest, legs, feet), with the block entity on the lower half of a
  two-block stand.
  All of them open a content menu, reach hoppers on every face and spill
  their contents when broken. The table's two slots (display, wool cloth)
  spill too, the display case is a one-slot case a click opens, swaps with
  the hand and closes, and the sword pedestal is a one-slot, swords-only one
  a click from any face but the bottom swaps with the hand.
- **Behaviour**: the desk bell rings on an empty-hand click and on a powered
  support's neighbour change; a lamp is lit while unpowered and flips with
  redstone; a lantern is lit by default and toggled by the use click (empty
  hand extinguishes, a firestarter relights) — redstone does not touch it;
  a display case opens on a click, exchanges its one item with the clicked
  hand from its access side (the floor form's top, the wall form's facing),
  and closes when empty; the cookie jar's `open` state follows its menu and
  drives its shape and comparator; the dinner plate takes food from a click,
  bites it on further clicks and feeds the player when the third bite empties
  it, its `progress` state readable from the block; the sword pedestal stores
  a sword on a click and gives it back to an empty hand, and its comparator
  answers 15 while it holds one. The clocks follow the day time: their block
  entity reads the level clock every tick, their triggers (managed by
  `/bibliocraft clock`) chime and pulse their comparator to 15, and the
  ticking sound plays while time advances. The typewriter takes paper by click,
  types a fourteen-line page (edited by `/bibliocraft typewriter`, which
  replaces its client screen) and emits the page item, taking one paper; one
  written page plus paper clones in a crafting grid, carrying the page's text.
  The printing table is a machine: its 11-slot menu takes written typewriter
  pages in its 3 × 3 grid and an ingredient (leather) on the right input, and
  after 200 ticks puts a written book in the result slot, consuming both.
  The label forwards a plain click to the block behind it (opening that
  block's menu when it has one) and opens its own 3-slot menu on a sneak
  click, its cell lit by the light of the blocks stored in it, and it is
  removed when the block it hangs on goes. A fancy armour stand places both
  halves (the item writes the upper one), opens its 4-slot equipment menu on a
  plain empty-hand click, and swaps the hand with the equipment slot a click
  lands on; it drops itself once, from the lower half. A tool rack stores a
  tool in the 2 × 2 cell a click from its facing side lands on (a stone is
  refused), and opens its menu from any face. A fancy crafter opens an
  18-slot crafting menu (a 3 × 3 grid whose result is taken as a crafting
  table's, eight storage slots beside it), answers a comparator with its
  filled grid cells, binds its `powered` state from its neighbours, and while
  powered pushes its crafted result into the container it faces and consumes
  its grid. A seat back is placed by any of its five type items (the item's
  type is written into the block), survives only on a seat, and drops the item
  its type names. The clipboard keeps a title, an active page and up to fifty
  pages of nine text lines and nine checkbox states: `/bibliocraft clipboard
  held` edits the held item's content (the client screen it replaces), placing
  copies it into the block entity, and the break gives it back on the dropped
  item.

Still deferred, each recorded in [`notes.md`](notes.md): the seat entity (the
pin refuses to mount a declared general entity), the bookcase's enchanting
filled count (the engine counts 0 in a real launch), the table's click-swap
display and cloth tint, the clock screen and the clocks' in-world hand
renderer (client-only; `/bibliocraft clock` is the readout and trigger
interface), the typewriter screen and page-editing GUI (client-only;
`/bibliocraft typewriter` is the editor), the printing table's experience
tank, mode cycle and cloning/merging recipe families, the label's full
wall-torch sturdiness (the pin's `can_survive`/`update_shape` have no
face-sturdiness query, so only a removed support is detected), the armour
stand's invisible display entity and its worn-armour set swap, the tool
rack's stored-tool renderer, the fancy crafter's per-slot disable toggles
(its nine menu data slots) and its saved craft counter, the clipboard's in-world
page renderer and its editor screen (client-only; `/bibliocraft clipboard` is
the editor), and the remaining furniture families.

## One flat SDK package (mod API 0.2)

```text
bibliocraft.hmod            # the deliverable: code + content in one file
  horizon-mod.toml          # the only manifest: id, version, api, capabilities, [native] pins
  Cargo.toml                # horizon-mod-api from .horizon/sdk/ (fetched, never packed)
  src/lib.rs                # the one `impl mod_api::Hooks`
  src/runtime.rs            # the pure rules — shapes, slots, signal, lamp/lantern lit — and their tests
  src/support.rs            # the glue: block entities, Parts, menus, comparator cache, the click paths
  src/printing.rs           # the printing table: its block entity, menu, binding match and book
  assets/bibliocraft/       # blockstates, item definitions, models, the carried textures, sounds, lang
  data/bibliocraft/         # block declarations, menus, items, loot, recipes, tags, creative tab
  LICENSE, LICENSE-NOTICE.md
```

`assets/` and `data/` are the carried content; `tools/gen_content.py`
regenerates them from an upstream checkout (tag `26.1.2-1.7.1`), and
`--check` verifies the tree matches the generator byte-for-byte. Three
textures are the port's own generated art rather than upstream or
Mojang-derived pixels: `fancy_crafter_glass.png`, `gold_chain.png` and
`typewriter_page.png`.
`tools/craft_check.py` drives the recipes in a real crafting table inside the
e2e.

## Build and check

The hosted pipeline is the only build path (see `ports/_shared/github-actions-pipeline.md`):

```sh
ports/tools/gh-slice.sh prepare bibliocraft     # test branch from the author repo
ports/tools/gh-slice.sh dispatch bibliocraft    # prints the run id
ports/tools/gh-slice.sh watch-bg bibliocraft <run-id>
ports/tools/gh-slice.sh await bibliocraft <run-id>
ports/tools/gh-slice.sh mirror bibliocraft <run-id>   # logs, shots, the delivered package
```

The workflow runs `cargo fmt --check`, `cargo test`, `cargo clippy --all-targets
-- -D warnings`, the package twice (byte-identical), `cargo horizon-mod check`
and `fits --build ee172b7`, then `tools/e2e.sh` with the inverted `SELFTEST`
leg. The launcher is the only thing that compiles the native half for play.

## Licence

Upstream and this port are MIT. The port is **local-only until publishing is
approved** (ARCHITECTURE.md §8); the carried models, sounds and lang are
upstream assets, and the three repainted textures are the port's own generated
art (no Mojang-derived texture bytes).
