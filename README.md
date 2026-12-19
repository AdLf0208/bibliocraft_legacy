# Bibliocraft Legacy — Horizon port

A clean-room Rust/content port of **Bibliocraft Legacy 26.1.2-1.7.1**
(`MinecraftschurliMods/Bibliocraft-Legacy`, MIT) for Minecraft 26.3 on
Horizon's pinned SDK build `7ec3f5b`.

What the port implements so far, family by family:

- **Furniture blocks** with their upstream states and shapes: the bookcase and
  shelf (`facing` × `waterlogged`), the potion shelf (the same states, with a
  3 × 4 cell grid), the seat (`occupied` × `waterlogged`), the
  desk bell, the connecting table (`type` × `facing`), the fancy lamps and
  lanterns (`type` × `facing` × `lit` × `waterlogged`) in gold and iron, clear
  or in all 16 colours, the display cases (`facing` × `open` ×
  `waterlogged`) in a floor and a wall form, the cookie jar (`open` ×
  `waterlogged`), the disc rack with its wall form (`facing` ×
  `waterlogged`), the dinner plate (`progress` × `waterlogged`), and the
  sword pedestal (`facing` × `waterlogged`), the clock family
  (`facing` × `waterlogged` × `powered`, the grandfather adding `half`), the
  typewriter (`paper` × `facing` × `waterlogged`), and the printing tables
  (`facing` × `waterlogged`).
- **Every wood type and colour**: 12 wood bookcases/shelves/potion shelves/
  tables, 192 seats
  (16 colours × 12 woods), 34 lamps, 34 lanterns, 192 display cases (plus
  192 wall display cases that share their item), one cookie jar, one
  dinner plate, one sword pedestal, the fancy, wall and grandfather clocks
  in every wood type (the wall clock shares the fancy clock's item), 17
  typewriters (the clear one and 16 colours), and the two printing tables
  (the clear and the iron one).
- **Storage**: the bookcase is a 16-slot, books-only block entity whose
  `redstone_book` in slot *n* makes a comparator answer *n*; the shelf is a
  plain 4-slot one; the potion shelf is a 12-slot, potion-only one whose cells
  each swap with the hand when clicked; the cookie jar is an 8-slot,
  cookie-only one whose `open` state a comparator answers 15 while its menu is
  open. The disc rack is a 9-slot, disc-only one whose hit slots each swap
  with the hand when clicked, in a floor and a wall form that share one item.
  All five open a content menu, reach hoppers on every face and spill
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

Still deferred, each recorded in [`notes.md`](notes.md): the seat entity (the
pin refuses to mount a declared general entity), the bookcase's enchanting
filled count (the engine counts 0 in a real launch), the table's click-swap
display and cloth tint, the clock screen and the clocks' in-world hand
renderer (client-only; `/bibliocraft clock` is the readout and trigger
interface), the typewriter screen and page-editing GUI (client-only;
`/bibliocraft typewriter` is the editor), the printing table's experience
tank, mode cycle and cloning/merging recipe families, and the remaining
furniture families.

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
regenerates them from an upstream checkout (tag `26.1.2-1.7.1`).
`tools/craft_check.py` drives the recipes in a real crafting table inside the
e2e.

## Build and check

```sh
# the compile gate (host target, the SDK is a path dependency)
CARGO_INCREMENTAL=0 cargo test
CARGO_INCREMENTAL=0 cargo clippy --all-targets -- -D warnings
cargo fmt --check                      # not --all: that formats the fetched SDK

# the package (a lock changes the artifact, so remove it first)
rm -f Cargo.lock && cargo horizon-mod build
cp target/horizon-mod/bibliocraft.hmod ./bibliocraft.hmod
cargo horizon-mod check bibliocraft.hmod
cargo horizon-mod fits bibliocraft.hmod --build 7ec3f5b
```

The launcher is the only thing that compiles the native half for play; the
in-game scenario is `tools/e2e.sh` with the `GAME`/`CTL`/`RES` it needs.

## Licence

Upstream and this port are MIT. The port is **local-only until publishing is
approved** (ARCHITECTURE.md §8); the carried models, texture, sounds and lang
are upstream assets.
