#!/usr/bin/env python3
"""Craft the Bibliocraft port's recipes in a real crafting table.

Called by tools/e2e.sh with the open game's control socket. Uses the harness's
crafting grid (`ctl screen`: slots 100-108 row-major, result 200), gives the
ingredients, and asserts:

1. six oak planks + three oak slabs -> one `bibliocraft:oak_bookcase`
   (`PSP/PSP/PSP`);
2. six oak slabs + one oak plank -> one `bibliocraft:oak_shelf`
   (`SSS/P/SSS`);
3. one black wool + one oak slab + two sticks -> one
   `bibliocraft:black_oak_seat` (` W / S /RSR`);
3b. one red wool + one spruce slab + two sticks -> one
   `bibliocraft:red_spruce_seat` (the same shape in another colour and wood);
4. one stone button + three iron ingots + one redstone -> one
   `bibliocraft:desk_bell` (` B / I /IRI`);
5. a book and a redstone torch (shapeless) -> one
   `bibliocraft:redstone_book` (slice 2);
6. three oak slabs + two oak planks (`SSS/P/P` without the middle column's
   sides) -> one `bibliocraft:oak_table` (slice 6), and taking the result
   puts it in the inventory with the grid consumed;
7. the fancy lamps: the red gold lamp's `neoforge:intersection` glass and the
   clear iron lamp's colorless glass both craft, the glass colour picks the lamp
   (lime glass -> the lime lamp) and a stick in the glass cells matches none;
8. the fancy lanterns: the red gold lantern and the clear iron lantern craft
   from glass panes, the metal ingot and the candle, the candle colour picks the
   lantern (lime candle -> the lime lantern) and a stick in the glass cells
   matches none;
9. six sticks in the bookcase's plank slots leave the result empty
   (a deliberately unmatched item: oak planks would make the bookcase), and
   two books in the shapeless grid leave it empty as well;
10. three smooth stone slabs around one wool (` S / SWS`) -> one
   `bibliocraft:sword_pedestal` (slice 16; the colour is a component, the
   recipe shape is the same for every wool);
11. the fancy clock (`SCS/SRS/SIS`, six oak slabs, a vanilla clock, a stick
   and a copper ingot) -> one `bibliocraft:oak_fancy_clock`, and two fancy
   clocks (shapeless) -> one `bibliocraft:oak_grandfather_clock` (slice 17);
12. the typewriter (`IPI/BDB/CCC`) -> one `bibliocraft:typewriter`, and the
    red one with red terracotta -> one `bibliocraft:red_typewriter` (slice 18);
13. the printing tables (`CCC/PPP/BRB` and `CCC/III/BRB`) -> one each, with a
    stick in the copper cells matching none (slice 19);
14. the label (`SSS/SSS`) -> one `bibliocraft:oak_label` (slice 20);
15. the tool rack (`SSS/S#S/SSS`, eight oak slabs around one iron ingot) ->
    one `bibliocraft:oak_tool_rack` (slice 22);
16. the seat backs, one of each type from the red spruce set: `W/S`, ` W / S / R R`,
    `RWR/RSR/R R`, `S/#` and `S#S` (# a flat seat back) -> the five
    `bibliocraft:red_spruce_*_seat_back` items (slice 25);
17. the clipboard (`I F / PPP / L `, one black dye, one feather, three paper and
    one wooden pressure plate) -> one `bibliocraft:clipboard` (slice 26);
18. the slotted book (shapeless, one book plus one `bibliocraft:oak_label`) ->
    one `bibliocraft:slotted_book`, with both ingredients consumed on take
    (slice 27).

The table is replaced before every case, so a failed/untaken result cannot
leak into the next grid. Exits 1 with the observed result on the first
mismatch.
"""
import json
import subprocess
import sys

# Bookcase `PSP/PSP/PSP`: the six P cells and the three S cells.
BOOKCASE_PLANKS = [100, 102, 103, 105, 106, 108]
BOOKCASE_SLABS = [101, 104, 107]
# Shelf `SSS/P/SSS`: the six S cells and the one P cell.
SHELF_SLABS = [100, 101, 102, 106, 107, 108]
SHELF_PLANK = [104]
# Table `SSS/ P / P `: the three top slabs and the two centre planks.
TABLE_SLABS = [100, 101, 102]
TABLE_PLANKS = [104, 107]


def main():
    sock, ctl, x, y, z = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4], sys.argv[5]

    def run(*args):
        out = subprocess.run([ctl, "--socket", sock, *args], text=True, capture_output=True)
        try:
            return json.loads(out.stdout)
        except json.JSONDecodeError:
            raise SystemExit(f"ctl {' '.join(args)}: {out.stdout}{out.stderr}")

    def wait(ticks=4):
        run("wait", str(ticks))

    def slots():
        screen = run("screen")
        if "slots" not in screen:
            raise SystemExit(f"no menu is open: {screen}")
        return screen["slots"]

    def find(item):
        for slot in slots():
            if slot.get("item") == item:
                return slot["slot"]
        raise SystemExit(f"missing ingredient {item} in the inventory")

    def open_table():
        wait()
        run("interact", x, y, z)
        wait(5)

    def result():
        stack = [s for s in slots() if s["slot"] == 200]
        if not stack or not stack[0].get("item"):
            return None
        return stack[0]

    def place(item, mode, targets):
        slot = find(item)
        run("click-slot", str(slot))
        wait(1)
        for target in targets:
            if mode == "right":
                run("click-slot", str(target), "right")
            else:
                run("click-slot", str(target))
            wait(1)
        run("click-slot", str(slot))
        wait(2)

    def setup(items):
        try:
            run("close")
        except SystemExit:
            pass
        wait(5)
        run("setblock", x, y, z, "minecraft:air")
        run("setblock", x, y, z, "minecraft:crafting_table")
        wait(2)
        run("command", f"tp @s {float(x) - 0.5} {y} {float(z) + 0.5}")
        wait(3)
        run("command", "clear @s")
        for item, count in items:
            run("give", item, str(count))
        wait(3)
        open_table()

    failures = []

    def check(label, items, placements, want_item, want_count):
        setup(items)
        for item, mode, targets in placements:
            place(item, mode, targets)
        got = result()
        print(f"{label} ->", json.dumps(got))
        if want_item is None:
            if got is not None:
                failures.append(f"{label}: expected an empty result, got {got}")
        elif not got or got.get("item") != want_item or got.get("count") != want_count:
            failures.append(f"{label}: expected {want_count} {want_item}, got {got}")

    check(
        "bookcase",
        [("minecraft:oak_planks", 6), ("minecraft:oak_slab", 3)],
        [
            ("minecraft:oak_planks", "right", BOOKCASE_PLANKS),
            ("minecraft:oak_slab", "right", BOOKCASE_SLABS),
        ],
        "bibliocraft:oak_bookcase",
        1,
    )
    check(
        "shelf",
        [("minecraft:oak_slab", 6), ("minecraft:oak_planks", 1)],
        [
            ("minecraft:oak_slab", "right", SHELF_SLABS),
            ("minecraft:oak_planks", "left", SHELF_PLANK),
        ],
        "bibliocraft:oak_shelf",
        1,
    )
    check(
        "seat",
        [("minecraft:black_wool", 1), ("minecraft:oak_slab", 2), ("minecraft:stick", 2)],
        [
            ("minecraft:black_wool", "left", [101]),
            ("minecraft:oak_slab", "right", [104, 107]),
            ("minecraft:stick", "right", [106, 108]),
        ],
        "bibliocraft:black_oak_seat",
        1,
    )
    # The colours half: the same seat shape in another colour and wood type,
    # with that colour's wool and that wood's slab (the per-colour recipe).
    check(
        "red spruce seat",
        [("minecraft:red_wool", 1), ("minecraft:spruce_slab", 2), ("minecraft:stick", 2)],
        [
            ("minecraft:red_wool", "left", [101]),
            ("minecraft:spruce_slab", "right", [104, 107]),
            ("minecraft:stick", "right", [106, 108]),
        ],
        "bibliocraft:red_spruce_seat",
        1,
    )
    check(
        "desk_bell",
        [
            ("minecraft:stone_button", 1),
            ("minecraft:iron_ingot", 3),
            ("minecraft:redstone", 1),
        ],
        [
            ("minecraft:stone_button", "left", [101]),
            ("minecraft:iron_ingot", "right", [104, 106, 108]),
            ("minecraft:redstone", "left", [107]),
        ],
        "bibliocraft:desk_bell",
        1,
    )
    # Slice 2: the redstone book is shapeless (`recipe/redstone_book.json`), so
    # its two ingredients sit in any two cells.
    check(
        "redstone book",
        [("minecraft:book", 1), ("minecraft:redstone_torch", 1)],
        [
            ("minecraft:book", "left", [100]),
            ("minecraft:redstone_torch", "left", [104]),
        ],
        "bibliocraft:redstone_book",
        1,
    )
    check(
        "table",
        [("minecraft:oak_slab", 3), ("minecraft:oak_planks", 2)],
        [
            ("minecraft:oak_slab", "right", TABLE_SLABS),
            ("minecraft:oak_planks", "right", TABLE_PLANKS),
        ],
        "bibliocraft:oak_table",
        1,
    )
    check(
        "spruce bookcase",
        [("minecraft:spruce_planks", 6), ("minecraft:spruce_slab", 3)],
        [
            ("minecraft:spruce_planks", "right", BOOKCASE_PLANKS),
            ("minecraft:spruce_slab", "right", BOOKCASE_SLABS),
        ],
        "bibliocraft:spruce_bookcase",
        1,
    )
    # The potion shelf (`SSS/P#P/SSS`): six slabs, two planks, one glass bottle.
    POTION_SHELF_SLABS = [100, 101, 102, 106, 107, 108]
    POTION_SHELF_PLANKS = [103, 105]
    POTION_SHELF_BOTTLE = [104]
    check(
        "potion shelf",
        [("minecraft:oak_slab", 6), ("minecraft:oak_planks", 2), ("minecraft:glass_bottle", 1)],
        [
            ("minecraft:oak_slab", "right", POTION_SHELF_SLABS),
            ("minecraft:oak_planks", "right", POTION_SHELF_PLANKS),
            ("minecraft:glass_bottle", "left", POTION_SHELF_BOTTLE),
        ],
        "bibliocraft:oak_potion_shelf",
        1,
    )
    # The cookie jar (` I / GCG / GRG`): one iron ingot, four glass panes, one
    # cookie and one redstone.
    check(
        "cookie jar",
        [
            ("minecraft:iron_ingot", 1),
            ("minecraft:glass_pane", 4),
            ("minecraft:cookie", 1),
            ("minecraft:redstone", 1),
        ],
        [
            ("minecraft:iron_ingot", "left", [101]),
            ("minecraft:glass_pane", "right", [103, 105, 106, 108]),
            ("minecraft:cookie", "left", [104]),
            ("minecraft:redstone", "left", [107]),
        ],
        "bibliocraft:cookie_jar",
        1,
    )
    # The disc rack (`RRR/SSS`): three sticks on top, three wooden slabs below.
    check(
        "disc rack",
        [("minecraft:stick", 3), ("minecraft:oak_slab", 3)],
        [
            ("minecraft:stick", "right", [100, 101, 102]),
            ("minecraft:oak_slab", "right", [103, 104, 105]),
        ],
        "bibliocraft:disc_rack",
        1,
    )
    # The tool rack (`SSS/S#S/SSS`): eight slabs around one iron ingot.
    check(
        "tool rack",
        [("minecraft:oak_slab", 8), ("minecraft:iron_ingot", 1)],
        [
            ("minecraft:oak_slab", "right", [100, 101, 102, 103, 105, 106, 107, 108]),
            ("minecraft:iron_ingot", "left", [104]),
        ],
        "bibliocraft:oak_tool_rack",
        1,
    )
    # The dinner plate (`SSS`): three smooth quartz slabs on the top row.
    check(
        "dinner plate",
        [("minecraft:smooth_quartz_slab", 3)],
        [("minecraft:smooth_quartz_slab", "right", [100, 101, 102])],
        "bibliocraft:dinner_plate",
        1,
    )
    # The fancy sign (`P#P/P#P/ R `): four planks, two paper and one stick.
    check(
        "fancy sign",
        [("minecraft:oak_planks", 4), ("minecraft:paper", 2), ("minecraft:stick", 1)],
        [
            ("minecraft:oak_planks", "right", [100, 102, 103, 105]),
            ("minecraft:paper", "right", [101, 104]),
            ("minecraft:stick", "right", [107]),
        ],
        "bibliocraft:oak_fancy_sign",
        1,
    )
    # The sword pedestal (` S / SWS`): three smooth stone slabs around one wool
    # (the red recipe - every colour is the same shape with its own wool).
    check(
        "sword pedestal",
        [("minecraft:smooth_stone_slab", 3), ("minecraft:red_wool", 1)],
        [
            ("minecraft:smooth_stone_slab", "right", [101, 103, 105]),
            ("minecraft:red_wool", "left", [104]),
        ],
        "bibliocraft:sword_pedestal",
        1,
    )
    # The fancy clock (`SCS/SRS/SIS`): six oak slabs, one vanilla clock, one
    # stick and one copper ingot.
    check(
        "fancy clock",
        [
            ("minecraft:oak_slab", 6),
            ("minecraft:clock", 1),
            ("minecraft:copper_ingot", 1),
            ("minecraft:stick", 1),
        ],
        [
            ("minecraft:clock", "left", [101]),
            ("minecraft:oak_slab", "right", [100, 102, 103, 105, 106, 108]),
            ("minecraft:stick", "left", [104]),
            ("minecraft:copper_ingot", "left", [107]),
        ],
        "bibliocraft:oak_fancy_clock",
        1,
    )
    # The grandfather clock is shapeless: two fancy clocks.
    check(
        "grandfather clock",
        [("bibliocraft:oak_fancy_clock", 2)],
        [("bibliocraft:oak_fancy_clock", "right", [100, 101])],
        "bibliocraft:oak_grandfather_clock",
        1,
    )
    # The typewriter (`IPI/BDB/CCC`): two iron ingots, one paper, two iron
    # blocks, one black dye and three terracotta.
    TYPEWRITER_INGOTS = [100, 102]
    TYPEWRITER_PAPER = [101]
    TYPEWRITER_BLOCKS = [103, 105]
    TYPEWRITER_DYE = [104]
    TYPEWRITER_TERRACOTTA = [106, 107, 108]
    check(
        "typewriter",
        [
            ("minecraft:iron_ingot", 2),
            ("minecraft:paper", 1),
            ("minecraft:iron_block", 2),
            ("minecraft:black_dye", 1),
            ("minecraft:terracotta", 3),
        ],
        [
            ("minecraft:iron_ingot", "right", TYPEWRITER_INGOTS),
            ("minecraft:paper", "left", TYPEWRITER_PAPER),
            ("minecraft:iron_block", "right", TYPEWRITER_BLOCKS),
            ("minecraft:black_dye", "left", TYPEWRITER_DYE),
            ("minecraft:terracotta", "right", TYPEWRITER_TERRACOTTA),
        ],
        "bibliocraft:typewriter",
        1,
    )
    # The colour picks the block and its terracotta.
    check(
        "red typewriter",
        [
            ("minecraft:iron_ingot", 2),
            ("minecraft:paper", 1),
            ("minecraft:iron_block", 2),
            ("minecraft:black_dye", 1),
            ("minecraft:red_terracotta", 3),
        ],
        [
            ("minecraft:iron_ingot", "right", TYPEWRITER_INGOTS),
            ("minecraft:paper", "left", TYPEWRITER_PAPER),
            ("minecraft:iron_block", "right", TYPEWRITER_BLOCKS),
            ("minecraft:black_dye", "left", TYPEWRITER_DYE),
            ("minecraft:red_terracotta", "right", TYPEWRITER_TERRACOTTA),
        ],
        "bibliocraft:red_typewriter",
        1,
    )
    # The fancy lamps (`CGC/ I /NIN`): the coloured one's glass is the
    # `neoforge:intersection` of `#c:glass_blocks` and `#c:dyed/<colour>` (that
    # colour's stained glass), the clear one's is `#c:glass_blocks/colorless`.
    LAMP_GLASS = [100, 102]
    LAMP_GLOWSTONE = [101]
    LAMP_INGOT = [104, 107]
    LAMP_NUGGETS = [106, 108]
    check(
        "red fancy gold lamp",
        [
            ("minecraft:red_stained_glass", 2),
            ("minecraft:glowstone", 1),
            ("minecraft:gold_ingot", 2),
            ("minecraft:gold_nugget", 2),
        ],
        [
            ("minecraft:red_stained_glass", "right", LAMP_GLASS),
            ("minecraft:glowstone", "left", LAMP_GLOWSTONE),
            ("minecraft:gold_ingot", "right", LAMP_INGOT),
            ("minecraft:gold_nugget", "right", LAMP_NUGGETS),
        ],
        "bibliocraft:red_fancy_gold_lamp",
        1,
    )
    check(
        "fancy iron lamp",
        [
            ("minecraft:glass", 2),
            ("minecraft:glowstone", 1),
            ("minecraft:iron_ingot", 2),
            ("minecraft:iron_nugget", 2),
        ],
        [
            ("minecraft:glass", "right", LAMP_GLASS),
            ("minecraft:glowstone", "left", LAMP_GLOWSTONE),
            ("minecraft:iron_ingot", "right", LAMP_INGOT),
            ("minecraft:iron_nugget", "right", LAMP_NUGGETS),
        ],
        "bibliocraft:fancy_iron_lamp",
        1,
    )
    # The lamp differentials: the glass colour picks the lamp (lime glass in the
    # red lamp's grid crafts the lime lamp), and a stick in the glass cells
    # matches no lamp recipe at all (the glass ingredient is required).
    check(
        "lamp colour follows its glass",
        [
            ("minecraft:lime_stained_glass", 2),
            ("minecraft:glowstone", 1),
            ("minecraft:gold_ingot", 2),
            ("minecraft:gold_nugget", 2),
        ],
        [
            ("minecraft:lime_stained_glass", "right", LAMP_GLASS),
            ("minecraft:glowstone", "left", LAMP_GLOWSTONE),
            ("minecraft:gold_ingot", "right", LAMP_INGOT),
            ("minecraft:gold_nugget", "right", LAMP_NUGGETS),
        ],
        "bibliocraft:lime_fancy_gold_lamp",
        1,
    )
    check(
        "wrong lamp glass",
        [
            ("minecraft:stick", 2),
            ("minecraft:glowstone", 1),
            ("minecraft:gold_ingot", 2),
            ("minecraft:gold_nugget", 2),
        ],
        [
            ("minecraft:stick", "right", LAMP_GLASS),
            ("minecraft:glowstone", "left", LAMP_GLOWSTONE),
            ("minecraft:gold_ingot", "right", LAMP_INGOT),
            ("minecraft:gold_nugget", "right", LAMP_NUGGETS),
        ],
        None,
        0,
    )
    # The fancy lanterns (`GIG/ICI/GIG`): glass panes in the four corners, the
    # metal ingot on the edge middles, the candle in the centre. The coloured
    # one takes that colour's candle, the clear one the plain candle.
    LANTERN_GLASS = [100, 102, 106, 108]
    LANTERN_INGOT = [101, 103, 105, 107]
    LANTERN_CANDLE = [104]
    check(
        "red fancy gold lantern",
        [
            ("minecraft:glass_pane", 4),
            ("minecraft:red_candle", 1),
            ("minecraft:gold_ingot", 4),
        ],
        [
            ("minecraft:glass_pane", "right", LANTERN_GLASS),
            ("minecraft:gold_ingot", "right", LANTERN_INGOT),
            ("minecraft:red_candle", "left", LANTERN_CANDLE),
        ],
        "bibliocraft:red_fancy_gold_lantern",
        1,
    )
    check(
        "fancy iron lantern",
        [
            ("minecraft:glass_pane", 4),
            ("minecraft:candle", 1),
            ("minecraft:iron_ingot", 4),
        ],
        [
            ("minecraft:glass_pane", "right", LANTERN_GLASS),
            ("minecraft:iron_ingot", "right", LANTERN_INGOT),
            ("minecraft:candle", "left", LANTERN_CANDLE),
        ],
        "bibliocraft:fancy_iron_lantern",
        1,
    )
    # The lantern differentials: the candle picks the lantern (a lime candle in
    # the red lantern's grid crafts the lime lantern), and a stick in the glass
    # pane cells matches no lantern recipe.
    check(
        "lantern colour follows its candle",
        [
            ("minecraft:glass_pane", 4),
            ("minecraft:lime_candle", 1),
            ("minecraft:gold_ingot", 4),
        ],
        [
            ("minecraft:glass_pane", "right", LANTERN_GLASS),
            ("minecraft:gold_ingot", "right", LANTERN_INGOT),
            ("minecraft:lime_candle", "left", LANTERN_CANDLE),
        ],
        "bibliocraft:lime_fancy_gold_lantern",
        1,
    )
    check(
        "wrong lantern glass",
        [
            ("minecraft:stick", 4),
            ("minecraft:red_candle", 1),
            ("minecraft:gold_ingot", 4),
        ],
        [
            ("minecraft:stick", "right", LANTERN_GLASS),
            ("minecraft:gold_ingot", "right", LANTERN_INGOT),
            ("minecraft:red_candle", "left", LANTERN_CANDLE),
        ],
        None,
        0,
    )
    # The display cases (`SGS/SWS/SSS`): seven slabs of the wood, the colour's
    # wool and a glass block. The wall display case has no recipe of its own -
    # the item is the floor one - so this is the family's whole recipe shape.
    DISPLAY_GLASS = [101]
    DISPLAY_WOOL = [104]
    DISPLAY_SLABS = [100, 102, 103, 105, 106, 107, 108]
    check(
        "red oak display case",
        [
            ("minecraft:oak_slab", 7),
            ("minecraft:red_wool", 1),
            ("minecraft:glass", 1),
        ],
        [
            ("minecraft:oak_slab", "right", DISPLAY_SLABS),
            ("minecraft:red_wool", "left", DISPLAY_WOOL),
            ("minecraft:glass", "left", DISPLAY_GLASS),
        ],
        "bibliocraft:red_oak_display_case",
        1,
    )
    # The wool is the colour and the slab the wood: another pair picks another case.
    check(
        "lime spruce display case",
        [
            ("minecraft:spruce_slab", 7),
            ("minecraft:lime_wool", 1),
            ("minecraft:glass", 1),
        ],
        [
            ("minecraft:spruce_slab", "right", DISPLAY_SLABS),
            ("minecraft:lime_wool", "left", DISPLAY_WOOL),
            ("minecraft:glass", "left", DISPLAY_GLASS),
        ],
        "bibliocraft:lime_spruce_display_case",
        1,
    )
    check(
        "wrong display case wool",
        [
            ("minecraft:oak_slab", 7),
            ("minecraft:stick", 1),
            ("minecraft:glass", 1),
        ],
        [
            ("minecraft:oak_slab", "right", DISPLAY_SLABS),
            ("minecraft:stick", "left", DISPLAY_WOOL),
            ("minecraft:glass", "left", DISPLAY_GLASS),
        ],
        None,
        0,
    )
    # Slice 6: taking the table's result consumes the grid and puts the
    # table in the inventory (the output assertion above only reads slot 200).
    setup([("minecraft:oak_slab", 3), ("minecraft:oak_planks", 2)])
    place("minecraft:oak_slab", "right", TABLE_SLABS)
    place("minecraft:oak_planks", "right", TABLE_PLANKS)
    got = result()
    print("table take ->", json.dumps(got))
    if not got or got.get("item") != "bibliocraft:oak_table":
        failures.append(f"table take: expected the oak_table result, got {got}")
    else:
        run("click-slot", "200")
        wait(2)
        # The take leaves the result on the cursor; deposit it in the first
        # free inventory slot, then read the inventory back.
        free = next(
            (s["slot"] for s in slots() if s["slot"] < 100 and not s.get("item")),
            None,
        )
        if free is not None:
            run("click-slot", str(free))
            wait(2)
        taken = [s for s in slots() if s.get("item") == "bibliocraft:oak_table"]
        grid_left = [s for s in slots() if 100 <= s["slot"] <= 108 and s.get("item")]
        print("table in inventory ->", json.dumps(taken), "grid left:", json.dumps(grid_left))
        if not taken:
            failures.append("table take: no oak_table in the inventory after taking the result")
        if grid_left:
            failures.append(f"table take: grid not consumed, still holds {grid_left}")
    # Slice 19: the printing tables (`CCC/PPP/BRB` and `CCC/III/BRB`).
    check(
        "printing table",
        [
            ("minecraft:copper_ingot", 3),
            ("minecraft:oak_planks", 3),
            ("minecraft:iron_block", 2),
            ("minecraft:redstone", 1),
        ],
        [
            ("minecraft:copper_ingot", "right", [100, 101, 102]),
            ("minecraft:oak_planks", "right", [103, 104, 105]),
            ("minecraft:iron_block", "right", [106, 108]),
            ("minecraft:redstone", "left", [107]),
        ],
        "bibliocraft:printing_table",
        1,
    )
    check(
        "iron printing table",
        [
            ("minecraft:copper_ingot", 3),
            ("minecraft:iron_ingot", 3),
            ("minecraft:iron_block", 2),
            ("minecraft:redstone", 1),
        ],
        [
            ("minecraft:copper_ingot", "right", [100, 101, 102]),
            ("minecraft:iron_ingot", "right", [103, 104, 105]),
            ("minecraft:iron_block", "right", [106, 108]),
            ("minecraft:redstone", "left", [107]),
        ],
        "bibliocraft:iron_printing_table",
        1,
    )
    check(
        "wrong printing table copper",
        [
            ("minecraft:stick", 3),
            ("minecraft:oak_planks", 3),
            ("minecraft:iron_block", 2),
            ("minecraft:redstone", 1),
        ],
        [
            ("minecraft:stick", "right", [100, 101, 102]),
            ("minecraft:oak_planks", "right", [103, 104, 105]),
            ("minecraft:iron_block", "right", [106, 108]),
            ("minecraft:redstone", "left", [107]),
        ],
        None,
        0,
    )
    # Slice 20: the label (`SSS/SSS`): six slabs of the wood.
    check(
        "label",
        [("minecraft:oak_slab", 6)],
        [("minecraft:oak_slab", "right", [100, 101, 102, 103, 104, 105])],
        "bibliocraft:oak_label",
        1,
    )
    # Slice 25: the seat backs, the five type items of one colour and wood
    # (every other pair has the same shapes).
    check(
        "small red spruce seat back",
        [("minecraft:red_wool", 1), ("minecraft:spruce_slab", 1)],
        [
            ("minecraft:red_wool", "left", [100]),
            ("minecraft:spruce_slab", "right", [103]),
        ],
        "bibliocraft:red_spruce_small_seat_back",
        1,
    )
    check(
        "raised red spruce seat back",
        [
            ("minecraft:red_wool", 1),
            ("minecraft:spruce_slab", 1),
            ("minecraft:stick", 2),
        ],
        [
            ("minecraft:red_wool", "left", [101]),
            ("minecraft:spruce_slab", "right", [104]),
            ("minecraft:stick", "right", [106, 108]),
        ],
        "bibliocraft:red_spruce_raised_seat_back",
        1,
    )
    check(
        "flat red spruce seat back",
        [
            ("minecraft:red_wool", 1),
            ("minecraft:spruce_slab", 1),
            ("minecraft:stick", 6),
        ],
        [
            ("minecraft:red_wool", "left", [101]),
            ("minecraft:spruce_slab", "right", [104]),
            ("minecraft:stick", "right", [100, 102, 103, 105, 106, 108]),
        ],
        "bibliocraft:red_spruce_flat_seat_back",
        1,
    )
    check(
        "tall red spruce seat back",
        [
            ("minecraft:spruce_slab", 1),
            ("bibliocraft:red_spruce_flat_seat_back", 1),
        ],
        [
            ("minecraft:spruce_slab", "right", [100]),
            ("bibliocraft:red_spruce_flat_seat_back", "left", [103]),
        ],
        "bibliocraft:red_spruce_tall_seat_back",
        1,
    )
    check(
        "fancy red spruce seat back",
        [
            ("minecraft:spruce_slab", 2),
            ("bibliocraft:red_spruce_flat_seat_back", 1),
        ],
        [
            ("minecraft:spruce_slab", "right", [100, 102]),
            ("bibliocraft:red_spruce_flat_seat_back", "left", [101]),
        ],
        "bibliocraft:red_spruce_fancy_seat_back",
        1,
    )
    check(
        "clipboard",
        [
            ("minecraft:black_dye", 1),
            ("minecraft:feather", 1),
            ("minecraft:paper", 3),
            ("minecraft:oak_pressure_plate", 1),
        ],
        [
            ("minecraft:black_dye", "left", [100]),
            ("minecraft:feather", "left", [102]),
            ("minecraft:paper", "right", [103, 104, 105]),
            ("minecraft:oak_pressure_plate", "left", [107]),
        ],
        "bibliocraft:clipboard",
        1,
    )
    check(
        "slotted book",
        [("minecraft:book", 1), ("bibliocraft:oak_label", 1)],
        [
            ("minecraft:book", "left", [100]),
            ("bibliocraft:oak_label", "left", [102]),
        ],
        "bibliocraft:slotted_book",
        1,
    )
    # Taking the slotted-book result consumes both ingredients.
    setup([("minecraft:book", 1), ("bibliocraft:oak_label", 1)])
    place("minecraft:book", "left", [100])
    place("bibliocraft:oak_label", "left", [102])
    run("click-slot", "200")
    wait(2)
    # The take leaves the result on the cursor; deposit it in the first free
    # inventory slot, then read the inventory and the crafting grid back.
    free = next(
        (s["slot"] for s in slots() if s["slot"] < 100 and not s.get("item")),
        None,
    )
    if free is not None:
        run("click-slot", str(free))
        wait(2)
    got = [s.get("item") for s in slots() if s["slot"] < 100]
    grid_left = [s for s in slots() if 100 <= s["slot"] <= 108 and s.get("item")]
    print("slotted book taken ->", json.dumps(got), "grid left:", json.dumps(grid_left))
    if "bibliocraft:slotted_book" not in got:
        failures.append("slotted book: taking the result gave no slotted book")
    if "minecraft:book" in got or "bibliocraft:oak_label" in got:
        failures.append(f"slotted book: ingredients were not consumed: {got}")
    if grid_left:
        failures.append(f"slotted book: crafting grid was not consumed: {grid_left}")
    check(
        "wrong redstone book ingredients",
        [("minecraft:book", 2)],
        [("minecraft:book", "right", [100, 104])],
        None,
        0,
    )
    check(
        "wrong bookcase ingredients",
        [("minecraft:stick", 6), ("minecraft:oak_slab", 3)],
        [
            ("minecraft:stick", "right", BOOKCASE_PLANKS),
            ("minecraft:oak_slab", "right", BOOKCASE_SLABS),
        ],
        None,
        0,
    )

    if failures:
        for failure in failures:
            print("FAIL:", failure, file=sys.stderr)
        raise SystemExit(1)
    print(
        "PASS: the shaped recipes (bookcase, shelf, seat, desk bell, table, lamps, lanterns, "
        "display cases, sword pedestal, label, the five seat backs, the clipboard) and the "
        "redstone book's and slotted book's shapeless ones craft (the table's result taken, "
        "ingredients consumed), and "
        "the wrong-ingredient controls are empty"
    )


if __name__ == "__main__":
    main()
