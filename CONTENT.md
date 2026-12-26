# Carried content

> **SDK layout:** these files live at the port root as `assets/bibliocraft/` and
> `data/` and are **inside the one `.hmod`** with the code. The generator that
> writes them is `tools/gen_content.py`; the retired `.hnmod` tree is evidence
> under `../_shared/evidence/bibliocraft/`.

Everything here comes from **Bibliocraft Legacy 26.1.2-1.7.1**
(`MinecraftschurliMods/Bibliocraft-Legacy`, tag `26.1.2-1.7.1`, commit
`3572b71fed1429556068173c51308be5dff9d33b`), **MIT**. The models are the
upstream MIT assets adapted to 26.3; they reference vanilla plank/wool/candle
textures, and the fancy lantern, display case, cookie jar, disc rack, sword
pedestal, clock and typewriter models reference upstream's own
`fancy_lantern_glass`/`display_case_glass`/`cookie_jar_side`/`cookie_jar_bottom`/
`disc_rack`/`sword_pedestal_{base,side,overlay}`/`clock_hand`/`typewriter_paper`
textures and the typewriter page's item texture, plus the fancy crafter's
four `fancy_crafter_{back,glass,left,right}` textures, which are all carried.

Regenerate and prove the tree:

```sh
git clone --depth 1 --branch 26.1.2-1.7.1 https://github.com/MinecraftschurliMods/Bibliocraft-Legacy \
    ../_shared/upstream/bibliocraft
python3 tools/gen_content.py --upstream ../_shared/upstream/bibliocraft
```

The generator is idempotent (a second run changes nothing) and owns `assets/`
and `data/` only: the root `horizon-mod.toml` is the package's identity and is
never rewritten by it.

## What is carried

The four wooden families exist for **every wood type** upstream registers
(`BCEventHandler.registerBibliocraftWoodTypes`, 12 vanilla wood types), the
label for every wood type too (`BCBlocks.LABEL`), the
seat for every colour × wood (`BCBlocks.SEAT`, 192), the lamps/lanterns for
every colour × metal (`BCBlocks.FANCY_*`, gold and iron; the copper and soul
families are not carried), the display cases for every colour × wood in
both forms (`BCBlocks.DISPLAY_CASE`/`WALL_DISPLAY_CASE`, 192 + 192), the
clocks for every wood in their three forms
(`BCBlocks.FANCY_CLOCK`/`WALL_FANCY_CLOCK`/`GRANDFATHER_CLOCK`), the
typewriters for every colour plus the clear one (`BCBlocks.CLEAR_TYPEWRITER` +
`BCBlocks.TYPEWRITER`), the two printing tables (`BCBlocks.PRINTING_TABLE` +
`BCBlocks.IRON_PRINTING_TABLE`), the fancy armour stand for every wood type plus
the iron one (`BCBlocks.FANCY_ARMOR_STAND`/`IRON_FANCY_ARMOR_STAND`), the tool rack for
every wood type (`BCBlocks.TOOL_RACK`), the seat back for every colour × wood
with its five type items (`BCBlocks.SEAT_BACK` × 192, `BCItems.*_SEAT_BACK` ×
960), and the dinner plate and the sword pedestal are the un-prefixed single
blocks (`BCBlocks.DINNER_PLATE`, `BCBlocks.SWORD_PEDESTAL`). The clipboard is
the other un-prefixed single block (`BCBlocks.CLIPBOARD`), its item one per
stack (`ClipboardItem`).

| family | ids | states |
|---|---|---|
| bookcase | `bibliocraft:<wood>_bookcase` × 12 | `facing` × `waterlogged` = 8 |
| shelf | `bibliocraft:<wood>_shelf` × 12 | `facing` × `waterlogged` = 8 |
| potion shelf | `bibliocraft:<wood>_potion_shelf` × 12 | `facing` × `waterlogged` = 8 |
| label | `bibliocraft:<wood>_label` × 12 | `facing` × `waterlogged` = 8 |
| table | `bibliocraft:<wood>_table` × 12 | `facing` × `waterlogged` × `type` = 48 |
| seat | `bibliocraft:<colour>_<wood>_seat` × 192 | `axis` × `occupied` × `waterlogged` = 12 |
| fancy lamp | `bibliocraft:[<colour>_]fancy_<metal>_lamp` × 34 | `facing` × `type` × `lit` × `waterlogged` = 48 |
| fancy lantern | `bibliocraft:[<colour>_]fancy_<metal>_lantern` × 34 | `facing` × `type` × `lit` × `waterlogged` = 48 |
| display case | `bibliocraft:<colour>_<wood>_display_case` × 192 | `facing` × `open` × `waterlogged` = 16 |
| wall display case | `bibliocraft:<colour>_<wood>_wall_display_case` × 192 | `facing` × `open` × `waterlogged` = 16 |
| cookie jar | `bibliocraft:cookie_jar` | `open` × `waterlogged` = 4 |
| disc rack | `bibliocraft:disc_rack` | `facing` × `waterlogged` = 8 |
| wall disc rack | `bibliocraft:wall_disc_rack` | `facing` × `waterlogged` = 8 |
| dinner plate | `bibliocraft:dinner_plate` | `progress` × `waterlogged` = 8 |
| sword pedestal | `bibliocraft:sword_pedestal` | `facing` × `waterlogged` = 8 |
| fancy clock | `bibliocraft:<wood>_fancy_clock` × 12 | `facing` × `waterlogged` × `powered` = 16 |
| wall fancy clock | `bibliocraft:<wood>_wall_fancy_clock` × 12 | `facing` × `waterlogged` × `powered` = 16 |
| grandfather clock | `bibliocraft:<wood>_grandfather_clock` × 12 | the same × `half` = 32 |
| typewriter | `bibliocraft:[<colour>_]typewriter` × 17 | `facing` × `paper` × `waterlogged` = 64 |
| desk bell | `bibliocraft:desk_bell` | `waterlogged` = 2 |
| printing table | `bibliocraft:[iron_]printing_table` × 2 | `facing` × `waterlogged` = 8 |
| fancy armour stand | `bibliocraft:<wood>_fancy_armor_stand` × 12 + `iron_fancy_armor_stand` | `facing` × `half` × `waterlogged` = 16 |
| tool rack | `bibliocraft:<wood>_tool_rack` × 12 | `facing` × `waterlogged` = 8 |
| seat back | `bibliocraft:<colour>_<wood>_seat_back` × 192 (five type items each: `bibliocraft:<colour>_<wood>_<type>_seat_back` × 960) | `facing` × `type` × `waterlogged` = 40 |
| clipboard | `bibliocraft:clipboard` | `facing` × `waterlogged` = 8 |

| kind | files |
|---|---|
| blockstates | 1019 (one per block) |
| item definitions | 1572 (one per block item, the 960 seat back type items, `redstone_book`, `typewriter_page` and the clipboard) |
| block models | 2573 (upstream's wood/colour/table/display/potion shelf/tool rack/label/cookie jar/disc rack/dinner plate/sword pedestal/clock/typewriter/printing table/armour stand/seat back children, the seat, lamp and lantern children, the shared templates) |
| block declarations (`data/bibliocraft/horizon/block/`) | 1019 (templates, state properties, shapes/collision, hardness, sounds, light) |
| item declarations (`data/bibliocraft/horizon/item/`) | 963 (the 960 seat back type items, `redstone_book`, `typewriter_page` and the clipboard) |
| loot tables | 1019 (self-drop tables with `minecraft:survives_explosion`; the wall forms drop their floor item, a grandfather clock drops only from its lower half, a fancy armour stand drops only from its lower half, and a seat back drops the type item its state names) |
| recipes | 1588 (one per block item and seat back type item + `redstone_book` + the page-binding one; the sword pedestal has one per wool colour; the typewriter has one per colour and the page-cloning kind) |
| tags | `bibliocraft:{bookcases,shelves,potion_shelves,tool_racks,labels,seats,tables,fancy_lamps,fancy_lanterns,display_cases,printing_tables,fancy_armor_stands}` (block and item, the fancy ones nested per metal, `display_cases` 384 blocks / 192 items), `bibliocraft:seat_backs` (block: 192; item: nested `seat_backs/{small,raised,flat,tall,fancy}` of 192 each), `minecraft:mineable/axe`, `minecraft:mineable/pickaxe`, `bibliocraft:bookcase_books`, `bibliocraft:potion_shelf_potions`, `bibliocraft:cookie_jar_cookies`, `bibliocraft:disc_rack_discs`, `bibliocraft:tool_rack_tools`, `bibliocraft:sword_pedestal_swords`, `bibliocraft:typewriters` (block and item), `bibliocraft:typewriter_paper`, `minecraft:bookshelf_books`, and the `c:` convention tags the recipes and filters need (`c:music_discs` and `c:tools` included) |
| storage/menu/item data | `horizon/menu/{bookcase,shelf,potion_shelf,tool_rack,label,cookie_jar,disc_rack,printing_table,fancy_armor_stand,fancy_crafter}.json`, `horizon/item/{redstone_book,typewriter_page,clipboard}.json` (plus the 960 seat back type items), `horizon/creative_tab/bibliocraft.json` |
| sounds | the desk bell's four MIT `.ogg` files, the display case's open/close, the clock's chime plus five tick/tock pairs, and the typewriter's type/typing (five)/chime/add_paper/take_page files, with their `sounds.json` entries |
| textures | twenty-six: upstream's MIT `fancy_lantern_glass.png`, `display_case_glass.png`, `cookie_jar_side.png`, `cookie_jar_bottom.png`, `disc_rack.png`, `sword_pedestal_base.png`, `sword_pedestal_side.png`, `sword_pedestal_overlay.png`, `clock_hand.png`, `typewriter_paper.png`, `fancy_sign.png`, the fancy crafter's `fancy_crafter_{back,left,right}.png`, the printing tables' `printing_table_{front,bottom,side}.png`, `iron_printing_table_{front,side}.png`, `iron_fancy_armor_stand.png`, the clipboard's `clipboard_front.png`, `clipboard_back.png` and `item/clipboard.png`; plus the port's own generated `fancy_crafter_glass.png`, `gold_chain.png` and `typewriter_page.png` (no Mojang-derived pixels; `gen_content.py --check` reproduces them) |

## Why the models are per wood

Upstream datagen writes one model per wood (and per colour for the seat, the
lamp and the lantern); the only difference between them is the plank/wool/
candle texture reference. The port copies them all, so the carried set is
upstream's own, not a hand-made subset. The table's `*_cloth` model variants
(the carpet tint) are **not** carried: the pin has no per-block-entity model
tint for content (see `notes.md`, slice 6).
