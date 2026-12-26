#!/usr/bin/env python3
"""Generate the Bibliocraft Legacy content tree from upstream.

The port carries four wooden families in every wood type:

- the **bookcase** (`<wood>_bookcase`, facing + waterlogged, 8 states) and the
  **shelf** (`<wood>_shelf`, the same states) on the `minecraft:white_glazed_terracotta`
  template, whose placement (`getHorizontalDirection().getOpposite()`) is upstream
  `BCFacingBlock`'s;
- the **table** (`<wood>_table`, facing + waterlogged + the declared `type`
  connection enum, 48 states), whose outline and collision are one
  `type` × `facing` table (`TableBlock.getShape` is both in vanilla);
- the **seat** (`<colour>_<wood>_seat`, occupied + waterlogged on the
  `minecraft:oak_log` template, 12 states), one per seat colour and wood type
  (16 colours x 12 woods; `BCBlocks.SEAT` is a `Nested` holder over both).

Upstream registers each family once per wood type
(`BCEventHandler.registerBibliocraftWoodTypes`, the 12 vanilla wood types in its
own order) and the seat once per colour and wood type (`BCBlocks.SEAT`). The
bookcase is a 16-slot, book-only block entity whose redstone books answer a
comparator, the shelf a plain 4-slot one; both open a content menu
(`horizon/menu/*.json`). The table's two slots (display + wool cloth) spill when
broken. The `redstone_book` item is upstream's `RedstoneBookItem`, the
comparator's trigger, with its shapeless recipe. The desk bell's ring (use +
redstone) rides with its MIT sounds.

Still deferred: the seat entity (mounting a declared general entity is refused
at the pin), the table's click-to-swap display and cloth model tint, the
bookcase's enchanting-table filled count (its hook's counting yields 0 in a real
launch at the pin), and the rest of the furniture.
Models are the upstream MIT assets, adapted to 26.3: they reference vanilla
plank/wool/candle textures, and the fancy lantern templates reference the mod's
own MIT `fancy_lantern_glass` texture. Three textures are painted here with our
own pixels instead of copied: `fancy_crafter_glass.png`, `gold_chain.png` and
`typewriter_page.png` (the upstream files were edits of vanilla glass, iron
chain and paper), so the package carries no Mojang-derived texture bytes.

Usage:
    python3 tools/gen_content.py --upstream ../_shared/upstream/bibliocraft
    python3 tools/gen_content.py --upstream ../_shared/upstream/bibliocraft --check

Since 0.2.0 (the SDK package) the tool writes the package root's `assets/` and
`data/`; the upstream checkout is deleted after the findings are recorded, so
re-running it needs a fresh `git clone --depth 1` of the repository first.
"""

from __future__ import annotations

import argparse
import json
import shutil
import struct
import tempfile
import zlib
from pathlib import Path

BOOKCASE_NORTH = [
    [0.0625, 0.0, 0.5, 0.9375, 0.0625, 0.9375],
    [0.0, 0.0, 0.9375, 1.0, 1.0, 1.0],
    [0.0625, 0.9375, 0.5, 0.9375, 1.0, 0.9375],
    [0.0625, 0.4375, 0.5, 0.9375, 0.5625, 0.9375],
    [0.9375, 0.0, 0.5, 1.0, 1.0, 0.9375],
    [0.0, 0.0, 0.5, 0.0625, 1.0, 0.9375],
]
SHELF_NORTH = [[0.0, 0.0, 0.5, 1.0, 1.0, 1.0]]
# The potion shelf's north-facing boxes (`PotionShelfBlock.NORTH_SHAPE`): the
# back panel and the two feet.
POTION_SHELF_NORTH = [
    [0.0, 0.0625, 0.75, 1.0, 1.0, 1.0],
    [0.0, 0.0, 0.75, 0.0625, 0.0625, 1.0],
    [0.9375, 0.0, 0.75, 1.0, 0.0625, 1.0],
]
# The tool rack's north-facing boxes (`ToolRackBlock.NORTH_SHAPE`): the frame,
# the back panel and the eight pegs.
TOOL_RACK_NORTH = [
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
]
# The fancy crafter's north-facing boxes (`FancyCrafterBlock.NORTH_SHAPE`): the
# base, the shelf and its two front posts, the middle board, the frame and the
# cap.
FANCY_CRAFTER_NORTH = [
    [0.0, 0.0, 0.0, 1.0, 0.25, 1.0],
    [0.0, 0.25, 0.0625, 1.0, 0.625, 1.0],
    [0.0, 0.25, 0.0, 0.125, 0.625, 0.0625],
    [0.875, 0.25, 0.0, 1.0, 0.625, 0.0625],
    [0.0, 0.625, 0.0, 1.0, 0.875, 1.0],
    [0.0625, 0.875, 0.0625, 0.9375, 0.9375, 0.9375],
    [0.0, 0.9375, 0.0, 1.0, 1.0, 1.0],
]
# The seat back's five types, in `SeatBackType.values()` order, and their
# north-facing box sets (`SeatBackBlock.SHAPE_*_NORTH`).
SEAT_BACK_TYPES = ["small", "raised", "flat", "tall", "fancy"]
SEAT_BACK_NORTH = {
    "small": [[0.125, 0.0, 0.8125, 0.875, 0.296875, 0.9375]],
    "raised": [
        [0.1875, 0.0, 0.75, 0.3125, 0.5, 0.96875],
        [0.6875, 0.0, 0.75, 0.8125, 0.5, 0.96875],
        [0.125, 0.25, 0.71875, 0.875, 0.625, 0.84375],
    ],
    "flat": [[0.125, 0.0, 0.8125, 0.875, 0.625, 0.9375]],
    "tall": [
        [0.125, 0.0, 0.8125, 0.875, 0.6875, 0.9375],
        [0.625, 0.6875, 0.8125, 0.6875, 0.8125, 0.9375],
        [0.3125, 0.6875, 0.8125, 0.375, 0.8125, 0.9375],
        [0.3125, 0.8125, 0.8125, 0.6875, 0.875, 0.9375],
    ],
    "fancy": [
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
    ],
}
# The label's north-facing boxes (`LabelBlock.NORTH_SHAPE`): the back plate,
# its two side posts and the two lips.
LABEL_NORTH = [
    [0.1875, 0.0625, 0.96875, 0.8125, 0.4375, 1.0],
    [0.78125, 0.0625, 0.9375, 0.8125, 0.4375, 0.96875],
    [0.1875, 0.0625, 0.9375, 0.21875, 0.4375, 0.96875],
    [0.21875, 0.0625, 0.9375, 0.78125, 0.09375, 0.96875],
    [0.21875, 0.40625, 0.9375, 0.78125, 0.4375, 0.96875],
]
# The fancy sign's north-facing boxes (`FancySignBlock.Z_SHAPE`): the two posts,
# the frame, the board and the two feet; the hanging form moves the feet to the
# top (`Z_SHAPE_HANGING`).
FANCY_SIGN_Z = [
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
FANCY_SIGN_Z_HANGING = [
    [0.9375, 0.1875, 0.4375, 1.0, 0.8125, 0.5625],
    [0.0, 0.1875, 0.4375, 0.0625, 0.8125, 0.5625],
    [0.0625, 0.75, 0.4375, 0.9375, 0.8125, 0.5625],
    [0.0625, 0.1875, 0.4375, 0.9375, 0.25, 0.5625],
    [0.0625, 0.25, 0.46875, 0.9375, 0.75, 0.53125],
    [0.625, 0.9375, 0.4375, 0.75, 1.0, 0.5625],
    [0.65625, 0.8125, 0.46875, 0.71875, 0.9375, 0.53125],
    [0.25, 0.9375, 0.4375, 0.375, 1.0, 0.5625],
    [0.28125, 0.8125, 0.46875, 0.34375, 0.9375, 0.53125],
]
# The wall fancy sign's north-facing boxes (`WallFancySignBlock.NORTH_SHAPE`):
# the two posts, the frame and the board.
WALL_FANCY_SIGN_NORTH = [
    [0.9375, 0.1875, 0.875, 1.0, 0.8125, 1.0],
    [0.0, 0.1875, 0.875, 0.0625, 0.8125, 1.0],
    [0.0625, 0.75, 0.875, 0.9375, 0.8125, 1.0],
    [0.0625, 0.1875, 0.875, 0.9375, 0.25, 1.0],
    [0.0625, 0.25, 0.90625, 0.9375, 0.75, 1.0],
]
# The cookie jar (`CookieJarBlock`): the body and neck always, the lid only
# while closed.
COOKIE_JAR_OPEN_BOXES = [
    [0.125, 0.0, 0.125, 0.875, 0.625, 0.875],
    [0.25, 0.625, 0.25, 0.75, 0.75, 0.75],
]
COOKIE_JAR_CLOSED_BOXES = COOKIE_JAR_OPEN_BOXES + [
    [0.1875, 0.75, 0.1875, 0.8125, 0.875, 0.8125]
]
SEAT_BOXES = [
    [0.0625, 0.625, 0.0625, 0.9375, 0.8125, 0.9375],
    [0.125, 0.8125, 0.125, 0.875, 0.875, 0.875],
    [0.1875, 0.0, 0.1875, 0.3125, 0.625, 0.3125],
    [0.6875, 0.0, 0.1875, 0.8125, 0.625, 0.3125],
    [0.6875, 0.0, 0.6875, 0.8125, 0.625, 0.8125],
    [0.1875, 0.0, 0.6875, 0.3125, 0.625, 0.8125],
    [0.21875, 0.28125, 0.3125, 0.28125, 0.34375, 0.6875],
    [0.71875, 0.28125, 0.3125, 0.78125, 0.34375, 0.6875],
    [0.3125, 0.28125, 0.21875, 0.6875, 0.34375, 0.28125],
    [0.3125, 0.28125, 0.71875, 0.6875, 0.34375, 0.78125],
]
DESK_BELL_BOXES = [
    [0.375, 0.0, 0.375, 0.625, 0.125, 0.625],
    [0.40625, 0.125, 0.40625, 0.59375, 0.15625, 0.59375],
    [0.40625, 0.0, 0.34375, 0.59375, 0.09375, 0.375],
    [0.40625, 0.0, 0.625, 0.59375, 0.09375, 0.65625],
    [0.34375, 0.0, 0.40625, 0.375, 0.09375, 0.59375],
    [0.625, 0.0, 0.40625, 0.65625, 0.09375, 0.59375],
    [0.484375, 0.15625, 0.484375, 0.515625, 0.171875, 0.515625],
    [0.46875, 0.171875, 0.46875, 0.53125, 0.203125, 0.53125],
]
# The dinner plate's fixed fifteen boxes (`DinnerPlateBlock.SHAPE`): the plate
# and its rim.
DINNER_PLATE_BOXES = [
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
]
# The sword pedestal's north/south boxes (`SwordPedestalBlock.Z_SHAPE`): the
# four stepped plinth slabs; east/west is the same set turned a quarter.
SWORD_PEDESTAL_Z = [
    [0.0, 0.0, 0.25, 1.0, 0.0625, 0.75],
    [0.0625, 0.0625, 0.25, 0.9375, 0.125, 0.75],
    [0.125, 0.125, 0.25, 0.875, 0.1875, 0.75],
    [0.1875, 0.1875, 0.25, 0.8125, 0.25, 0.75],
]

# The clock family: `FancyClockBlock.X_SHAPE` (east/west; north/south is it
# turned), `WallFancyClockBlock.NORTH_SHAPE`, and `GrandfatherClockBlock`'s
# upper and lower X boxes. The port's runtime carries the same sets.
CLOCK_FANCY_X = [
    [0.25, 0.0, 0.25, 0.75, 0.0625, 0.75],
    [0.3125, 0.0625, 0.25, 0.6875, 0.875, 0.75],
    [0.3125, 0.875, 0.25, 0.375, 0.9375, 0.3125],
    [0.3125, 0.875, 0.4375, 0.375, 0.9375, 0.5625],
    [0.3125, 0.875, 0.6875, 0.375, 0.9375, 0.75],
    [0.625, 0.875, 0.25, 0.6875, 0.9375, 0.3125],
    [0.625, 0.875, 0.4375, 0.6875, 0.9375, 0.5625],
    [0.625, 0.875, 0.6875, 0.6875, 0.9375, 0.75],
]
CLOCK_WALL_NORTH = [
    [0.25, 0.0625, 0.625, 0.75, 0.875, 1.0],
    [0.25, 0.875, 0.625, 0.3125, 0.9375, 0.6875],
    [0.4375, 0.875, 0.625, 0.5625, 0.9375, 0.6875],
    [0.6875, 0.875, 0.625, 0.75, 0.9375, 0.6875],
    [0.25, 0.875, 0.9375, 0.3125, 0.9375, 1.0],
    [0.4375, 0.875, 0.9375, 0.5625, 0.9375, 1.0],
    [0.6875, 0.875, 0.9375, 0.75, 0.9375, 1.0],
]
CLOCK_GRANDFATHER_TOP_X = [
    [0.3125, 0.0, 0.25, 0.6875, 0.875, 0.75],
    [0.3125, 0.875, 0.25, 0.375, 0.9375, 0.3125],
    [0.3125, 0.875, 0.4375, 0.375, 0.9375, 0.5625],
    [0.3125, 0.875, 0.6875, 0.375, 0.9375, 0.75],
    [0.625, 0.875, 0.25, 0.6875, 0.9375, 0.3125],
    [0.625, 0.875, 0.4375, 0.6875, 0.9375, 0.5625],
    [0.625, 0.875, 0.6875, 0.6875, 0.9375, 0.75],
]
CLOCK_GRANDFATHER_BOTTOM_X = [
    [0.3125, 0.0625, 0.25, 0.6875, 1.0, 0.75],
    [0.3125, 0.0, 0.25, 0.4375, 0.0625, 0.375],
    [0.3125, 0.0, 0.625, 0.4375, 0.0625, 0.75],
    [0.5625, 0.0, 0.25, 0.6875, 0.0625, 0.375],
    [0.5625, 0.0, 0.625, 0.6875, 0.0625, 0.75],
]

# The fancy armour stand (`FancyArmorStandBlock`): the bottom and top halves'
# north/south boxes; east/west is the same set turned a quarter
# (`getShape` reads the facing's axis).
FANCY_ARMOR_STAND_Z_BOTTOM = [
    [0.0, 0.0, 0.0, 1.0, 0.125, 1.0],
    [0.375, 0.125, 0.375, 0.625, 1.0, 0.625],
]
FANCY_ARMOR_STAND_Z_TOP = [
    [0.375, 0.0, 0.375, 0.625, 0.875, 0.625],
    [0.0625, 0.125, 0.375, 0.9375, 0.5, 0.625],
]

TABLE_NONE_BOXES = [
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
]
TABLE_ONE_NORTH = [
    [0.0, 0.875, 0.0, 1.0, 1.0, 0.9375],
    [0.0625, 0.875, 0.9375, 0.9375, 1.0, 1.0],
    [0.1875, 0.1875, 0.6875, 0.3125, 0.875, 0.8125],
    [0.21875, 0.125, 0.71875, 0.28125, 0.1875, 0.78125],
    [0.1875, 0.0, 0.6875, 0.3125, 0.125, 0.8125],
    [0.6875, 0.1875, 0.6875, 0.8125, 0.875, 0.8125],
    [0.71875, 0.125, 0.71875, 0.78125, 0.1875, 0.78125],
    [0.6875, 0.0, 0.6875, 0.8125, 0.125, 0.8125],
]
TABLE_CURVE_NORTH = [
    [0.0, 0.875, 0.0, 1.0, 1.0, 0.9375],
    [0.0, 0.875, 0.9375, 0.9375, 1.0, 1.0],
    [0.6875, 0.1875, 0.6875, 0.8125, 0.875, 0.8125],
    [0.71875, 0.125, 0.71875, 0.78125, 0.1875, 0.78125],
    [0.6875, 0.0, 0.6875, 0.8125, 0.125, 0.8125],
]
TABLE_TYPES = ["none", "one", "straight", "curve", "three", "all"]
TABLE_SLAB = [[0.0, 0.875, 0.0, 1.0, 1.0, 1.0]]

# The fancy lamps (`FancyLampBlock.java`): three mounting types, each with its own
# north-facing box set - 8 standing, 12 hanging, 7 wall.
LAMP_TYPES = ["standing", "hanging", "wall"]
LAMP_STANDING_NORTH = [
    [0.3125, 0.0, 0.34375, 0.6875, 0.0625, 0.71875],
    [0.375, 0.0625, 0.40625, 0.625, 0.125, 0.65625],
    [0.4375, 0.125, 0.46875, 0.5625, 0.25, 0.59375],
    [0.46875, 0.25, 0.5, 0.53125, 0.89375, 0.75],
    [0.125, 0.71875, 0.0625, 0.875, 0.9375, 0.5],
    [0.125, 0.71875, 0.0, 0.875, 0.875, 0.0625],
    [0.125, 0.65625, 0.0, 0.875, 0.71875, 0.4375],
    [0.125, 0.59375, 0.0, 0.875, 0.65625, 0.21875],
]
LAMP_HANGING_NORTH = [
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
]
LAMP_WALL_NORTH = [
    [0.4375, 0.09375, 0.9375, 0.5625, 0.34375, 1.0],
    [0.46875, 0.14375, 0.875, 0.53125, 0.26875, 0.9375],
    [0.46875, 0.2375, 0.5, 0.53125, 0.3625, 0.9375],
    [0.125, 0.1875, 0.0625, 0.875, 0.40625, 0.5],
    [0.125, 0.1875, 0.0, 0.875, 0.34375, 0.0625],
    [0.125, 0.125, 0.0, 0.875, 0.1875, 0.4375],
    [0.125, 0.0625, 0.0, 0.875, 0.125, 0.21875],
]

# The fancy lanterns (`FancyLanternBlock.java`): its own box sets - 9 standing,
# 10 hanging (standing + the ceiling rod), 12 wall (standing + 3 wall boxes).
LANTERN_STANDING_NORTH = [
    [0.25, 0.0, 0.25, 0.75, 0.0625, 0.75],
    [0.3125, 0.0625, 0.3125, 0.375, 0.625, 0.375],
    [0.625, 0.0625, 0.3125, 0.6875, 0.625, 0.375],
    [0.3125, 0.0625, 0.625, 0.375, 0.625, 0.6875],
    [0.625, 0.0625, 0.625, 0.6875, 0.625, 0.6875],
    [0.34375, 0.0625, 0.34375, 0.65625, 0.625, 0.65625],
    [0.25, 0.625, 0.25, 0.75, 0.6875, 0.75],
    [0.3125, 0.6875, 0.3125, 0.6875, 0.75, 0.6875],
    [0.375, 0.75, 0.375, 0.625, 0.8125, 0.625],
]
LANTERN_HANGING_NORTH = LANTERN_STANDING_NORTH + [
    [0.40625, 0.8125, 0.40625, 0.59375, 1.0, 0.59375],
]
LANTERN_WALL_NORTH = LANTERN_STANDING_NORTH + [
    [0.4375, 0.65625, 0.9375, 0.5625, 0.90625, 1.0],
    [0.46875, 0.70625, 0.875, 0.53125, 0.83125, 0.9375],
    [0.46875, 0.8125, 0.46875, 0.53125, 0.925, 0.9375],
]

# The display cases (`DisplayCaseBlock`/`WallDisplayCaseBlock`): the floor form
# is a half-height case whose shape depends on the facing's axis, the wall form
# one full-height box rotated per facing. The four generated model kinds per
# colour and wood are shared by the floor and wall blockstates.
DISPLAY_CASE_Z = [0.0625, 0.0, 0.0, 0.9375, 0.5, 1.0]
WALL_DISPLAY_CASE_NORTH = [0.0625, 0.0, 0.5, 0.9375, 1.0, 1.0]
DISPLAY_CASE_MODEL_KINDS = [
    "display_case_closed",
    "display_case_open",
    "wall_display_case_closed",
    "wall_display_case_open",
]
# The disc rack (`DiscRackBlock`/`WallDiscRackBlock`): the floor form's shape
# depends on the facing's axis, the wall form is one box pair rotated per facing.
DISC_RACK_Z = [
    [0.3125, 0.0, 0.1875, 0.6875, 0.0625, 0.8125],
    [0.375, 0.0625, 0.203125, 0.625, 0.25, 0.796875],
]
WALL_DISC_RACK_NORTH = [
    [0.3125, 0.1875, 0.9375, 0.6875, 0.8125, 1.0],
    [0.375, 0.203125, 0.75, 0.625, 0.796875, 0.9375],
]
# Every vanilla music disc at 26.3 (the items/ definitions), the contents of
# the convention tag `c:music_discs` the pack does not ship.
MUSIC_DISCS = [
    "11",
    "13",
    "5",
    "blocks",
    "bounce",
    "cat",
    "chirp",
    "creator",
    "creator_music_box",
    "far",
    "lava_chicken",
    "mall",
    "mellohi",
    "otherside",
    "pigstep",
    "precipice",
    "relic",
    "stal",
    "strad",
    "tears",
    "wait",
    "ward",
]

# Upstream's wood registration order (`BCEventHandler.registerBibliocraftWoodTypes`):
# the 12 vanilla wood types, in that order.
WOODS = [
    "oak",
    "spruce",
    "birch",
    "jungle",
    "acacia",
    "dark_oak",
    "crimson",
    "warped",
    "mangrove",
    "bamboo",
    "cherry",
    "pale_oak",
]
# Every seat colour, in vanilla `DyeColor` order (`BCBlocks.SEAT` is a `Nested`
# holder over the wood types and `List.of(DyeColor.values())`).
SEAT_COLOURS = [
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
]
# The two metals a fancy lamp is made in (`BCBlocks.FANCY_GOLD_LAMP`/`FANCY_IRON_LAMP`).
LAMP_METALS = ["gold", "iron"]
# The two metals a fancy lantern is made in
# (`BCBlocks.FANCY_GOLD_LANTERN`/`FANCY_IRON_LANTERN`).
LANTERN_METALS = ["gold", "iron"]

# The typewriter's outline and collision shapes, north facing
# (`TypewriterBlock.getShape`/`getCollisionShape`).
TYPEWRITER_SHAPE_NORTH = [
    [0.125, 0.0, 0.125, 0.875, 0.125, 0.875],
    [0.125, 0.125, 0.21875, 0.875, 0.15625, 0.875],
    [0.125, 0.15625, 0.3125, 0.875, 0.1875, 0.875],
    [0.125, 0.1875, 0.40625, 0.875, 0.21875, 0.875],
    [0.125, 0.21875, 0.5, 0.25, 0.375, 0.6875],
    [0.75, 0.21875, 0.5, 0.875, 0.375, 0.6875],
    [0.125, 0.21875, 0.6875, 0.875, 0.375, 0.875],
    [0.125, 0.375, 0.6875, 0.25, 0.5625, 0.875],
    [0.75, 0.375, 0.6875, 0.875, 0.5625, 0.875],
    [0.25, 0.375, 0.84375, 0.75, 0.5625, 0.875],
    [0.0625, 0.40625, 0.71875, 0.9375, 0.53125, 0.84375],
]
TYPEWRITER_COLLISION_NORTH = [
    [0.125, 0.0, 0.125, 0.875, 0.15625, 0.875],
    [0.125, 0.15625, 0.3125, 0.875, 0.21875, 0.875],
    [0.125, 0.21875, 0.5, 0.875, 0.375, 0.875],
    [0.0625, 0.375, 0.6875, 0.9375, 0.5625, 0.875],
]
# The clipboard (`ClipboardBlock.NORTH_SHAPE`): the board and its clip, north
# facing; every other facing is this set turned.
CLIPBOARD_NORTH = [
    [0.1875, 0.125, 0.9375, 0.8125, 0.8125, 1.0],
    [0.4375, 0.8125, 0.9375, 0.5625, 0.875, 1.0],
]

FACINGS = ["north", "east", "south", "west"]
ROTATION = {"north": 0, "east": 90, "south": 180, "west": 270}


def rotate_y(box: list[float], quarter_turns: int) -> list[float]:
    """Rotate a block-space box clockwise around Y, as `ShapeUtil.rotate`."""
    x1, y1, z1, x2, y2, z2 = box
    for _ in range(quarter_turns % 4):
        x1, z1, x2, z2 = 1.0 - z2, x1, 1.0 - z1, x2
    return [x1, y1, z1, x2, y2, z2]


def facing_boxes(north: list[list[float]]) -> dict[str, list[list[float]]]:
    return {
        facing: [rotate_y(box, ROTATION[facing] // 90) for box in north]
        for facing in FACINGS
    }


def seat_back_shapes() -> dict:
    """The seat back's `facing` x `type` shape table (`SeatBackBlock.getShape`).

    Each type's north box set is turned by the facing as `ShapeUtil.rotate`
    turns it.
    """
    values = {}
    for facing in FACINGS:
        for kind, north in SEAT_BACK_NORTH.items():
            values[f"{facing},{kind}"] = [
                rotate_y(box, ROTATION[facing] // 90) for box in north
            ]
    return {"properties": ["facing", "type"], "values": values}


def fancy_sign_shapes() -> dict:
    """The floor sign's `facing` x `hanging` shape table (`FancySignBlock.getShape`).

    Upstream picks the box set by the facing's axis: north/south read the Z set,
    east/west its clockwise quarter (`X_SHAPE = rotate(Z_SHAPE, CLOCKWISE_90)`).
    """
    shapes = {}
    for facing in FACINGS:
        quarters = 0 if facing in ("north", "south") else 1
        shapes[f"{facing},false"] = [rotate_y(box, quarters) for box in FANCY_SIGN_Z]
        shapes[f"{facing},true"] = [
            rotate_y(box, quarters) for box in FANCY_SIGN_Z_HANGING
        ]
    return {"properties": ["facing", "hanging"], "values": shapes}


def disc_rack_shapes() -> dict:
    """The floor disc rack's `facing` table (`DiscRackBlock.getShape`).

    It reads the facing's axis: the Z boxes on north/south, the same boxes
    turned one quarter on east/west.
    """
    return {
        "property": "facing",
        "values": {
            facing: [rotate_y(box, (ROTATION[facing] // 90) % 2) for box in DISC_RACK_Z]
            for facing in FACINGS
        },
    }


def wall_disc_rack_shapes() -> dict:
    """The wall disc rack's `facing` table (`WallDiscRackBlock.getShape`): the
    north box pair rotated per facing."""
    return {"property": "facing", "values": facing_boxes(WALL_DISC_RACK_NORTH)}


def axis_turned(x_boxes: list[list[float]], facing: str) -> list[list[float]]:
    """The X-axis box set for `facing`: as it is on east/west, a quarter turn
    on north/south (the axis rule `FancyClockBlock`/`GrandfatherClockBlock` use)."""
    return [rotate_y(box, (ROTATION[facing] // 90 + 1) % 2) for box in x_boxes]


def fancy_clock_shapes() -> dict:
    """The fancy clock's `facing` table (`FancyClockBlock.getShape`)."""
    return {
        "property": "facing",
        "values": {facing: axis_turned(CLOCK_FANCY_X, facing) for facing in FACINGS},
    }


def wall_clock_shapes() -> dict:
    """The wall clock's `facing` table (`WallFancyClockBlock.getShape`)."""
    return {"property": "facing", "values": facing_boxes(CLOCK_WALL_NORTH)}


def grandfather_clock_shapes() -> dict:
    """The grandfather clock's `half` x `facing` table
    (`GrandfatherClockBlock.getShape`): the top's boxes on the upper half,
    the case's on the lower, each turned by the facing's axis."""
    values = {}
    for half, x_boxes in (
        ("lower", CLOCK_GRANDFATHER_BOTTOM_X),
        ("upper", CLOCK_GRANDFATHER_TOP_X),
    ):
        for facing in FACINGS:
            values[f"{half},{facing}"] = axis_turned(x_boxes, facing)
    return {"properties": ["half", "facing"], "values": values}


def fancy_armor_stand_shapes() -> dict:
    """The stand's `half` x `facing` table (`FancyArmorStandBlock.getShape`):
    the bottom and top box sets, turned one quarter on the X axis."""
    values = {}
    for half, z_boxes in (
        ("lower", FANCY_ARMOR_STAND_Z_BOTTOM),
        ("upper", FANCY_ARMOR_STAND_Z_TOP),
    ):
        for facing in FACINGS:
            quarters = 0 if facing in ("north", "south") else 1
            values[f"{half},{facing}"] = [
                rotate_y(box, quarters) for box in z_boxes
            ]
    return {"properties": ["half", "facing"], "values": values}


def table_shapes() -> dict:
    """The table's `type` × `facing` shape table (`TableBlock.getShape`).

    Straight/three/all are the bare slab at every facing; none is the
    four-legged table; one/curve rotate their north boxes by facing.
    The same table serves as outline and as collision (upstream's
    `getShape` is both).
    """
    shapes = {}
    for facing in FACINGS:
        quarters = ROTATION[facing] // 90
        by_type = {
            "none": TABLE_NONE_BOXES,
            "one": [rotate_y(box, quarters) for box in TABLE_ONE_NORTH],
            "straight": TABLE_SLAB,
            "curve": [rotate_y(box, quarters) for box in TABLE_CURVE_NORTH],
            "three": TABLE_SLAB,
            "all": TABLE_SLAB,
        }
        for kind, boxes in by_type.items():
            shapes[f"{kind},{facing}"] = boxes
    return {"properties": ["type", "facing"], "values": shapes}


# The printing table's north/south boxes (`PrintingTableBlock.Z_SHAPE`): the
# table top and the four rim strips; east/west is the same set turned a quarter.
PRINTING_TABLE_Z = [
    [0.0, 0.0, 0.0, 1.0, 0.9375, 1.0],
    [0.0, 0.9375, 0.0, 0.0625, 1.0, 1.0],
    [0.1875, 0.9375, 0.0, 0.25, 1.0, 1.0],
    [0.75, 0.9375, 0.0, 0.8125, 1.0, 1.0],
    [0.9375, 0.9375, 0.0, 1.0, 1.0, 1.0],
]


def printing_table_shapes() -> dict:
    return {
        "north": PRINTING_TABLE_Z,
        "south": PRINTING_TABLE_Z,
        "east": [rotate_y(box, 1) for box in PRINTING_TABLE_Z],
        "west": [rotate_y(box, 1) for box in PRINTING_TABLE_Z],
    }


def write(path: Path, value) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    if isinstance(value, str):
        path.write_text(value)
    else:
        path.write_text(json.dumps(value, indent=2) + "\n")


def copy_file(source: Path, target: Path) -> None:
    if not source.is_file():
        raise SystemExit(f"missing upstream file: {source}")
    target.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(source, target)


# Our own glass tint for the mod's panes (light, mid, dark shade, deep shade):
# the originals upstream shipped were edits of Minecraft's `block/glass.png`
# (same four colours, same glints), which a package may not carry.
OUR_GLASS = {
    "L": (222, 236, 244, 255),
    "M": (188, 214, 228, 255),
    "D": (146, 182, 203, 255),
    "K": (108, 143, 167, 255),
}

# Our own typewriter page (the upstream texture was vanilla `item/paper.png`
# with text lines drawn over it): a bordered parchment sheet with dark ink
# lines, drawn in our own palette and silhouette so no Mojang-derived pixels
# ship. Used as the item's `layer0`.
OUR_PAGE = {
    "o": (96, 86, 70, 255),
    "L": (247, 241, 222, 255),
    "p": (232, 223, 198, 255),
    "s": (184, 171, 140, 255),
    "d": (72, 58, 42, 255),
}
OUR_PAGE_ROWS = [
    "................",
    "..oooooooooooo..",
    "..oLLLLLLLLLLo..",
    "..oLppppppppLo..",
    "..oLddddddddLo..",
    "..oLppppppppLo..",
    "..oLddddddddLo..",
    "..oLppppppppLo..",
    "..oLddddddddLo..",
    "..oLppppppppLo..",
    "..oLddddddddLo..",
    "..oLppppppppLo..",
    "..osssssssssso..",
    "..oooooooooooo..",
    "................",
    "................",
]

# Our own gold chain (the upstream texture was a gold recolour of vanilla
# `block/iron_chain.png`, same link pixels): a hand-drawn interlocking link
# column in our own palette and pattern. The lantern templates sample the
# top-left 6x3 pixels, which hold the first link.
OUR_CHAIN = {
    "d": (132, 88, 20, 255),
    "g": (196, 146, 40, 255),
    "l": (242, 206, 92, 255),
    "h": (255, 236, 164, 255),
}
OUR_CHAIN_ROWS = [
    ".gllg.",
    "gl..lg",
    "gl..lg",
    ".gllg.",
    "..gg..",
    "..dd..",
    ".gllg.",
    "gl..lg",
    "gl..lg",
    ".gllg.",
    "..gg..",
    "..dd..",
    ".gllg.",
    "gl..lg",
    "gl..lg",
    ".gllg.",
]


def write_png(path: Path, pixels: list[list[tuple[int, int, int, int]]]) -> None:
    """Write an RGBA PNG deterministically with the standard library only."""
    height = len(pixels)
    width = len(pixels[0])
    raw = b"".join(
        b"\x00" + b"".join(bytes(pixel) for pixel in row) for row in pixels
    )

    def chunk(kind: bytes, data: bytes) -> bytes:
        crc = zlib.crc32(kind + data) & 0xFFFFFFFF
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", crc)

    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(raw, 9))
        + chunk(b"IEND", b"")
    )


def paint_texture(path: Path, rows: list[str], palette: dict) -> None:
    """Write a 16x16 texture from rows of palette keys (`.` transparent).

    `rows` covers the texture's top-left `len(rows)` by `len(rows[0])` region;
    the rest of the 16x16 canvas is transparent.
    """
    pixels = [[(0, 0, 0, 0) for _ in range(16)] for _ in range(16)]
    for y, line in enumerate(rows):
        for x, key in enumerate(line):
            if key != ".":
                pixels[y][x] = palette[key]
    write_png(path, pixels)


def wood_family_ids(family: str) -> list[str]:
    """Every `<wood>_<family>` block id, in upstream's wood order."""
    return [f"{wood}_{family}" for wood in WOODS]


def seat_ids(colour: str) -> list[str]:
    """Every `<colour>_<wood>_seat` block id, in upstream's wood order."""
    return [f"{colour}_{wood}_seat" for wood in WOODS]


def seat_matrix() -> list[str]:
    """Every seat block id, wood-major as upstream's tab lists them.

    `BCBlocks.SEAT` is a `Nested` holder over the wood types x `DyeColor.values()`,
    so the outer loop is the wood type.
    """
    return [f"{colour}_{wood}_seat" for wood in WOODS for colour in SEAT_COLOURS]


def seat_back_matrix() -> list[str]:
    """Every `<colour>_<wood>_seat_back` block id, wood-major as the seat's."""
    return [f"{colour}_{wood}_seat_back" for wood in WOODS for colour in SEAT_COLOURS]


def seat_back_type_items() -> list[str]:
    """Every seat back type item id, five per block (`BCItems.*_SEAT_BACK`)."""
    return [
        f"{colour}_{wood}_{kind}_seat_back"
        for wood in WOODS
        for colour in SEAT_COLOURS
        for kind in SEAT_BACK_TYPES
    ]


def typewriter_ids() -> list[str]:
    """Every typewriter block id: the clear one, then every colour
    (`BCBlocks.CLEAR_TYPEWRITER` alone and `BCBlocks.TYPEWRITER` over `DyeColor`)."""
    return ["typewriter"] + [f"{colour}_typewriter" for colour in SEAT_COLOURS]


def lamp_names_for(metal: str) -> list[str]:
    """One metal's lamp ids: the clear lamp, then every colour in `DyeColor` order."""
    return [f"fancy_{metal}_lamp"] + [
        f"{colour}_fancy_{metal}_lamp" for colour in SEAT_COLOURS
    ]


def lamp_matrix() -> list[str]:
    """Every lamp id, metal-major (`BCBlocks.FANCY_GOLD_LAMP`/`FANCY_IRON_LAMP`)."""
    return [name for metal in LAMP_METALS for name in lamp_names_for(metal)]


def lantern_names_for(metal: str) -> list[str]:
    """One metal's lantern ids: the clear lantern, then every colour."""
    return [f"fancy_{metal}_lantern"] + [
        f"{colour}_fancy_{metal}_lantern" for colour in SEAT_COLOURS
    ]


def lantern_matrix() -> list[str]:
    """Every lantern id, metal-major
    (`BCBlocks.FANCY_GOLD_LANTERN`/`FANCY_IRON_LANTERN`)."""
    return [name for metal in LANTERN_METALS for name in lantern_names_for(metal)]


def display_case_matrix() -> list[str]:
    """Every floor display case id, wood-major.

    `BCBlocks.DISPLAY_CASE` is a `GroupedHolder.Nested` over the wood types and
    `DyeColor.values()`, so the outer loop is the wood type.
    """
    return [f"{colour}_{wood}_display_case" for wood in WOODS for colour in SEAT_COLOURS]


def wall_display_case_matrix() -> list[str]:
    """Every wall display case id, wood-major (`BCBlocks.WALL_DISPLAY_CASE`)."""
    return [
        f"{colour}_{wood}_wall_display_case" for wood in WOODS for colour in SEAT_COLOURS
    ]


def display_case_shapes() -> dict:
    """The floor case's `facing` shape table (`DisplayCaseBlock.getShape`).

    The Z box on a north/south facing, its quarter turn on east/west (the
    facing's axis decides, not the facing direction).
    """
    values = {}
    for facing in FACINGS:
        quarters = 0 if facing in ("north", "south") else 1
        values[facing] = [rotate_y(DISPLAY_CASE_Z, quarters)]
    return {"property": "facing", "values": values}


def wall_display_case_shapes() -> dict:
    """The wall case's `facing` shape table (`WallDisplayCaseBlock.getShape`)."""
    return {
        "property": "facing",
        "values": {
            facing: [rotate_y(WALL_DISPLAY_CASE_NORTH, ROTATION[facing] // 90)]
            for facing in FACINGS
        },
    }


def lantern_shapes() -> dict:
    """The lantern's `type` x `facing` shape table (`FancyLanternBlock.getShape`).

    Unlike the lamp, only the wall form rotates by facing; the standing and
    hanging forms are the same at every facing. Outline and collision are the
    same table.
    """
    values = {}
    for kind, north in (
        ("standing", LANTERN_STANDING_NORTH),
        ("hanging", LANTERN_HANGING_NORTH),
        ("wall", LANTERN_WALL_NORTH),
    ):
        for facing in FACINGS:
            quarters = ROTATION[facing] // 90 if kind == "wall" else 0
            values[f"{kind},{facing}"] = [rotate_y(box, quarters) for box in north]
    return {"properties": ["type", "facing"], "values": values}


def lamp_shapes() -> dict:
    """The lamp's `type` x `facing` shape table (`FancyLampBlock.getShape`).

    The outline and the collision are this one table in vanilla.
    """
    values = {}
    for kind, north in (
        ("standing", LAMP_STANDING_NORTH),
        ("hanging", LAMP_HANGING_NORTH),
        ("wall", LAMP_WALL_NORTH),
    ):
        for facing in FACINGS:
            values[f"{kind},{facing}"] = [
                rotate_y(box, ROTATION[facing] // 90) for box in north
            ]
    return {"properties": ["type", "facing"], "values": values}


def check_tree(upstream: Path, out: Path) -> int:
    """Regenerate into a scratch directory and compare with `out/assets` and
    `out/data` byte-for-byte; return 0 when they match, 1 on any difference."""
    with tempfile.TemporaryDirectory(prefix="bibliocraft-gen-check-") as tmp:
        fresh = Path(tmp)
        generate(upstream, fresh)
        differences: list[str] = []
        for top in ("assets", "data"):
            old_root = out / top
            new_root = fresh / top
            old_files = {
                p.relative_to(old_root): p
                for p in old_root.rglob("*")
                if p.is_file()
            }
            new_files = {
                p.relative_to(new_root): p
                for p in new_root.rglob("*")
                if p.is_file()
            }
            for rel in sorted(old_files.keys() | new_files.keys()):
                if rel not in old_files:
                    differences.append(f"missing: {top}/{rel}")
                elif rel not in new_files:
                    differences.append(f"stale: {top}/{rel}")
                elif old_files[rel].read_bytes() != new_files[rel].read_bytes():
                    differences.append(f"differs: {top}/{rel}")
        for line in differences:
            print(line)
        if differences:
            print(f"gen_content.py --check: {len(differences)} difference(s)")
            return 1
        print("gen_content.py --check: assets/ and data/ match the generator")
        return 0


def generate(upstream: Path, out: Path) -> None:
    assets = out / "assets/bibliocraft"
    data = out / "data"
    generated = upstream / "src/main/generated"
    resources = upstream / "src/main/resources"

    for directory in (assets, data):
        if directory.exists():
            shutil.rmtree(directory)

    # ------------------------------------------------------------- models
    copy_file(
        resources / "assets/bibliocraft/models/block/template/bookcase/bookcase.json",
        assets / "models/block/template/bookcase/bookcase.json",
    )
    copy_file(
        resources / "assets/bibliocraft/models/block/template/shelf.json",
        assets / "models/block/template/shelf.json",
    )
    copy_file(
        resources / "assets/bibliocraft/models/block/template/potion_shelf.json",
        assets / "models/block/template/potion_shelf.json",
    )
    copy_file(
        resources / "assets/bibliocraft/models/block/template/tool_rack.json",
        assets / "models/block/template/tool_rack.json",
    )
    copy_file(
        resources / "assets/bibliocraft/models/block/template/label.json",
        assets / "models/block/template/label.json",
    )
    # The fancy crafter: its one template and the four MIT textures it paints,
    # plus every wood's child model.
    copy_file(
        resources / "assets/bibliocraft/models/block/template/fancy_crafter.json",
        assets / "models/block/template/fancy_crafter.json",
    )
    for name in ("back", "left", "right"):
        copy_file(
            resources / f"assets/bibliocraft/textures/block/fancy_crafter_{name}.png",
            assets / f"textures/block/fancy_crafter_{name}.png",
        )
    # Our own pane (the upstream `fancy_crafter_glass.png` was an edit of
    # vanilla `block/glass.png`); painted in `OUR_GLASS`, used by the 12x6 UV.
    paint_texture(
        assets / "textures/block/fancy_crafter_glass.png",
        [
            "LLLLLLLLLLLM",
            "L.LL.......D",
            "L..M.......D",
            "L..........K",
            "M..........K",
            "MMDDDDDDDDMM",
        ],
        OUR_GLASS,
    )
    for wood in WOODS:
        copy_file(
            generated / f"assets/bibliocraft/models/block/wood/{wood}/fancy_crafter.json",
            assets / f"models/block/wood/{wood}/fancy_crafter.json",
        )
    # The fancy signs: the three shared templates (standing, hanging and wall)
    # and the one MIT board texture their models use.
    for name in ("standing", "hanging", "wall"):
        copy_file(
            resources / f"assets/bibliocraft/models/block/template/fancy_sign/{name}.json",
            assets / f"models/block/template/fancy_sign/{name}.json",
        )
    copy_file(
        resources / "assets/bibliocraft/textures/block/fancy_sign.png",
        assets / "textures/block/fancy_sign.png",
    )
    # The cookie jar: its two models (closed/open) and the two MIT textures they
    # use - upstream's own, unlike the wood families' vanilla plank references.
    for name in ("cookie_jar", "cookie_jar_open"):
        copy_file(
            resources / f"assets/bibliocraft/models/block/{name}.json",
            assets / f"models/block/{name}.json",
        )
    for name in ("cookie_jar_bottom", "cookie_jar_side"):
        copy_file(
            resources / f"assets/bibliocraft/textures/block/{name}.png",
            assets / f"textures/block/{name}.png",
        )
    copy_file(
        resources / "assets/bibliocraft/models/block/template/seat/seat.json",
        assets / "models/block/template/seat/seat.json",
    )
    # The seat backs: the five shared templates and every colour/wood child
    # model the blockstates name.
    for kind in SEAT_BACK_TYPES:
        relative = f"assets/bibliocraft/models/block/template/seat/{kind}_seat_back.json"
        copy_file(resources / relative, assets / relative.removeprefix("assets/bibliocraft/"))
    for wood in WOODS:
        for colour in SEAT_COLOURS:
            for kind in SEAT_BACK_TYPES:
                relative = (
                    f"assets/bibliocraft/models/block/color/{colour}/wood/{wood}"
                    f"/seat_back_{kind}.json"
                )
                copy_file(generated / relative, assets / relative.removeprefix("assets/bibliocraft/"))
    copy_file(
        resources / "assets/bibliocraft/models/block/desk_bell.json",
        assets / "models/block/desk_bell.json",
    )
    copy_file(
        resources / "assets/bibliocraft/models/block/dinner_plate.json",
        assets / "models/block/dinner_plate.json",
    )
    # The sword pedestal: its model and the three MIT textures it uses (the
    # base, the side and the colour overlay the tint source tints).
    copy_file(
        resources / "assets/bibliocraft/models/block/sword_pedestal.json",
        assets / "models/block/sword_pedestal.json",
    )
    for name in ("sword_pedestal_base", "sword_pedestal_side", "sword_pedestal_overlay"):
        copy_file(
            resources / f"assets/bibliocraft/textures/block/{name}.png",
            assets / f"textures/block/{name}.png",
        )
    # The clock family: the six shared templates (the three forms and their two
    # inventory models), every wood's four block children and two inventory
    # models, and the one MIT hand texture the models use.
    for name in (
        "fancy",
        "fancy_inventory",
        "grandfather_bottom",
        "grandfather_inventory",
        "grandfather_top",
        "wall_fancy",
    ):
        copy_file(
            resources / f"assets/bibliocraft/models/block/template/clock/{name}.json",
            assets / f"models/block/template/clock/{name}.json",
        )
    copy_file(
        resources / "assets/bibliocraft/textures/block/clock_hand.png",
        assets / "textures/block/clock_hand.png",
    )
    for wood in WOODS:
        for name in (
            "fancy_clock",
            "wall_fancy_clock",
            "grandfather_clock_top",
            "grandfather_clock_bottom",
        ):
            copy_file(
                generated / f"assets/bibliocraft/models/block/wood/{wood}/{name}.json",
                assets / f"models/block/wood/{wood}/{name}.json",
            )
        for name in ("fancy_clock_inventory", "grandfather_clock_inventory"):
            copy_file(
                generated / f"assets/bibliocraft/models/item/wood/{wood}/{name}.json",
                assets / f"models/item/wood/{wood}/{name}.json",
            )
    # The table's connection models: the six template shapes, shared by the
    # wood children. The *_cloth variants (the carpet tint) are not carried:
    # the pin has no per-block-entity model tint for content.
    for kind in TABLE_TYPES:
        copy_file(
            resources / f"assets/bibliocraft/models/block/template/table/{kind}.json",
            assets / f"models/block/template/table/{kind}.json",
        )
    for wood in WOODS:
        copy_file(
            generated / f"assets/bibliocraft/models/block/wood/{wood}/bookcase.json",
            assets / f"models/block/wood/{wood}/bookcase.json",
        )
        copy_file(
            generated / f"assets/bibliocraft/models/block/wood/{wood}/shelf.json",
            assets / f"models/block/wood/{wood}/shelf.json",
        )
        copy_file(
            generated / f"assets/bibliocraft/models/block/wood/{wood}/potion_shelf.json",
            assets / f"models/block/wood/{wood}/potion_shelf.json",
        )
        copy_file(
            generated / f"assets/bibliocraft/models/block/wood/{wood}/tool_rack.json",
            assets / f"models/block/wood/{wood}/tool_rack.json",
        )
        copy_file(
            generated / f"assets/bibliocraft/models/block/wood/{wood}/label.json",
            assets / f"models/block/wood/{wood}/label.json",
        )
        for name in ("fancy_sign", "fancy_sign_hanging", "wall_fancy_sign"):
            copy_file(
                generated / f"assets/bibliocraft/models/block/wood/{wood}/{name}.json",
                assets / f"models/block/wood/{wood}/{name}.json",
            )
        for kind in TABLE_TYPES:
            copy_file(
                generated / f"assets/bibliocraft/models/block/wood/{wood}/table/{kind}.json",
                assets / f"models/block/wood/{wood}/table/{kind}.json",
            )
        for colour in SEAT_COLOURS:
            copy_file(
                generated / f"assets/bibliocraft/models/block/color/{colour}/wood/{wood}/seat.json",
                assets / f"models/block/color/{colour}/wood/{wood}/seat.json",
            )
    # The fancy lamps: the three mounting templates shared by every lamp, and
    # each lamp's three children (the colour's stained glass - plain glass for
    # the clear lamps - over the metal block).
    for kind in LAMP_TYPES:
        copy_file(
            resources / f"assets/bibliocraft/models/block/template/fancy_lamp/{kind}.json",
            assets / f"models/block/template/fancy_lamp/{kind}.json",
        )
    for metal in LAMP_METALS:
        for kind in LAMP_TYPES:
            copy_file(
                generated / f"assets/bibliocraft/models/block/fancy_{metal}_lamp_{kind}.json",
                assets / f"models/block/fancy_{metal}_lamp_{kind}.json",
            )
        for colour in SEAT_COLOURS:
            for kind in LAMP_TYPES:
                copy_file(
                    generated
                    / f"assets/bibliocraft/models/block/color/{colour}/fancy_{metal}_lamp_{kind}.json",
                    assets / f"models/block/color/{colour}/fancy_{metal}_lamp_{kind}.json",
                )
    # The fancy lanterns: the three mounting templates, each lantern's three
    # children (the colour candle's lit texture over the metal block), and the
    # one glass texture the templates reference - the port's first own texture,
    # upstream MIT like the models.
    copy_file(
        resources / "assets/bibliocraft/textures/block/fancy_lantern_glass.png",
        assets / "textures/block/fancy_lantern_glass.png",
    )
    # The hanging gold lantern models reference `bibliocraft:block/gold_chain`:
    # the ee172b7 packer rejects a model texture id in the mod's namespace whose
    # file is absent from the package. Upstream's file is a gold recolour of
    # vanilla `block/iron_chain.png`, so we paint our own chain instead.
    paint_texture(
        assets / "textures/block/gold_chain.png",
        OUR_CHAIN_ROWS,
        OUR_CHAIN,
    )
    for kind in LAMP_TYPES:
        copy_file(
            resources / f"assets/bibliocraft/models/block/template/fancy_lantern/{kind}.json",
            assets / f"models/block/template/fancy_lantern/{kind}.json",
        )
    for metal in LANTERN_METALS:
        for kind in LAMP_TYPES:
            copy_file(
                generated / f"assets/bibliocraft/models/block/fancy_{metal}_lantern_{kind}.json",
                assets / f"models/block/fancy_{metal}_lantern_{kind}.json",
            )
        for colour in SEAT_COLOURS:
            for kind in LAMP_TYPES:
                copy_file(
                    generated
                    / f"assets/bibliocraft/models/block/color/{colour}/fancy_{metal}_lantern_{kind}.json",
                    assets / f"models/block/color/{colour}/fancy_{metal}_lantern_{kind}.json",
                )

    # The display cases: the four templates (floor/wall x closed/open), each
    # colour's wood children, and the one glass texture the templates use.
    copy_file(
        resources / "assets/bibliocraft/textures/block/display_case_glass.png",
        assets / "textures/block/display_case_glass.png",
    )
    for kind in ("closed", "open", "wall_closed", "wall_open"):
        copy_file(
            resources
            / f"assets/bibliocraft/models/block/template/display_case/{kind}.json",
            assets / f"models/block/template/display_case/{kind}.json",
        )
    for wood in WOODS:
        for colour in SEAT_COLOURS:
            for kind in DISPLAY_CASE_MODEL_KINDS:
                copy_file(
                    generated
                    / f"assets/bibliocraft/models/block/color/{colour}/wood/{wood}/{kind}.json",
                    assets / f"models/block/color/{colour}/wood/{wood}/{kind}.json",
                )
    # The disc rack: both forms' models and the one MIT texture they use.
    for name in ("disc_rack", "wall_disc_rack"):
        copy_file(
            resources / f"assets/bibliocraft/models/block/{name}.json",
            assets / f"models/block/{name}.json",
        )
    copy_file(
        resources / "assets/bibliocraft/textures/block/disc_rack.png",
        assets / "textures/block/disc_rack.png",
    )
    # The typewriter: the eight shared templates (the paper on the platen
    # grows line by line), the clear block's eight children, each colour's
    # eight, the MIT platen paper, our own page item texture and its model.
    for index in range(8):
        copy_file(
            resources / f"assets/bibliocraft/models/block/template/typewriter/{index}.json",
            assets / f"models/block/template/typewriter/{index}.json",
        )
        copy_file(
            generated / f"assets/bibliocraft/models/block/typewriter_{index}.json",
            assets / f"models/block/typewriter_{index}.json",
        )
        for colour in SEAT_COLOURS:
            copy_file(
                generated
                / f"assets/bibliocraft/models/block/color/{colour}/typewriter_{index}.json",
                assets / f"models/block/color/{colour}/typewriter_{index}.json",
            )
    copy_file(
        resources / "assets/bibliocraft/textures/block/typewriter_paper.png",
        assets / "textures/block/typewriter_paper.png",
    )
    paint_texture(
        assets / "textures/item/typewriter_page.png",
        OUR_PAGE_ROWS,
        OUR_PAGE,
    )
    copy_file(
        generated / "assets/bibliocraft/models/item/typewriter_page.json",
        assets / "models/item/typewriter_page.json",
    )
    # The slotted book: upstream's item definition (the written book model).
    copy_file(
        generated / "assets/bibliocraft/items/slotted_book.json",
        assets / "items/slotted_book.json",
    )
    # The clipboard: its block model, its item model and the two MIT block
    # textures plus the item texture they draw.
    copy_file(
        resources / "assets/bibliocraft/models/block/clipboard.json",
        assets / "models/block/clipboard.json",
    )
    copy_file(
        generated / "assets/bibliocraft/models/item/clipboard.json",
        assets / "models/item/clipboard.json",
    )
    for name in ("clipboard_back", "clipboard_front"):
        copy_file(
            resources / f"assets/bibliocraft/textures/block/{name}.png",
            assets / f"textures/block/{name}.png",
        )
    copy_file(
        resources / "assets/bibliocraft/textures/item/clipboard.png",
        assets / "textures/item/clipboard.png",
    )
    # The printing tables: one block model each and the MIT textures they use
    # (the front, bottom and side of the wooden one; the front and side of the
    # iron one, whose bottom is vanilla iron block).
    for name in ("printing_table", "iron_printing_table"):
        copy_file(
            resources / f"assets/bibliocraft/models/block/{name}.json",
            assets / f"models/block/{name}.json",
        )
    for name in (
        "printing_table_bottom",
        "printing_table_front",
        "printing_table_side",
        "iron_printing_table_front",
        "iron_printing_table_side",
    ):
        copy_file(
            resources / f"assets/bibliocraft/textures/block/{name}.png",
            assets / f"textures/block/{name}.png",
        )

    # The fancy armour stands: the wood templates (bottom, top, inventory)
    # and the iron ones, the per-wood block and item children, and the one MIT
    # iron texture (the wooden ones reference vanilla planks).
    for name in (
        "bottom",
        "top",
        "inventory",
        "iron_bottom",
        "iron_top",
        "iron_inventory",
    ):
        copy_file(
            resources
            / f"assets/bibliocraft/models/block/template/fancy_armor_stand/{name}.json",
            assets / f"models/block/template/fancy_armor_stand/{name}.json",
        )
    copy_file(
        resources / "assets/bibliocraft/textures/block/iron_fancy_armor_stand.png",
        assets / "textures/block/iron_fancy_armor_stand.png",
    )
    for wood in WOODS:
        for name in ("fancy_armor_stand_bottom", "fancy_armor_stand_top"):
            copy_file(
                generated / f"assets/bibliocraft/models/block/wood/{wood}/{name}.json",
                assets / f"models/block/wood/{wood}/{name}.json",
            )
        copy_file(
            generated
            / f"assets/bibliocraft/models/item/wood/{wood}/fancy_armor_stand_inventory.json",
            assets / f"models/item/wood/{wood}/fancy_armor_stand_inventory.json",
        )

    # --------------------------------------------------------- blockstates
    for wood in WOODS:
        for name, model in (
            (f"{wood}_bookcase", f"bibliocraft:block/wood/{wood}/bookcase"),
            (f"{wood}_shelf", f"bibliocraft:block/wood/{wood}/shelf"),
            (f"{wood}_potion_shelf", f"bibliocraft:block/wood/{wood}/potion_shelf"),
            (f"{wood}_tool_rack", f"bibliocraft:block/wood/{wood}/tool_rack"),
            (f"{wood}_label", f"bibliocraft:block/wood/{wood}/label"),
        ):
            variants = {}
            for facing in FACINGS:
                entry = {"model": model, "uvlock": True}
                if ROTATION[facing]:
                    entry["y"] = ROTATION[facing]
                variants[f"facing={facing}"] = entry
            write(assets / f"blockstates/{name}.json", {"variants": variants})
        # The fancy signs: the floor form's model follows hanging, the wall
        # form the facing alone (upside_down, waxed and waterlogged fall
        # through the same variant, as upstream's generated blockstates do).
        sign_variants = {}
        for facing in FACINGS:
            for hanging in ("false", "true"):
                model = f"bibliocraft:block/wood/{wood}/fancy_sign"
                if hanging == "true":
                    model += "_hanging"
                entry = {"model": model, "uvlock": True}
                if ROTATION[facing]:
                    entry["y"] = ROTATION[facing]
                sign_variants[f"facing={facing},hanging={hanging}"] = entry
        write(assets / f"blockstates/{wood}_fancy_sign.json", {"variants": sign_variants})
        wall_sign_variants = {}
        for facing in FACINGS:
            entry = {
                "model": f"bibliocraft:block/wood/{wood}/wall_fancy_sign",
                "uvlock": True,
            }
            if ROTATION[facing]:
                entry["y"] = ROTATION[facing]
            wall_sign_variants[f"facing={facing}"] = entry
        write(
            assets / f"blockstates/{wood}_wall_fancy_sign.json",
            {"variants": wall_sign_variants},
        )
        # The table's blockstate: every facing × type (waterlogged falls through
        # the same variant, as upstream's generated blockstate does). Upstream's
        # NeoForge `"type": "bibliocraft:table"` variant key (the cloth model
        # switch) is dropped, as in slice 1.
        table_variants = {}
        for facing in FACINGS:
            for kind in TABLE_TYPES:
                entry = {
                    "model": f"bibliocraft:block/wood/{wood}/table/{kind}",
                    "uvlock": True,
                }
                if ROTATION[facing]:
                    entry["y"] = ROTATION[facing]
                table_variants[f"facing={facing},type={kind}"] = entry
        write(assets / f"blockstates/{wood}_table.json", {"variants": table_variants})
        for colour in SEAT_COLOURS:
            write(
                assets / f"blockstates/{colour}_{wood}_seat.json",
                {"variants": {"": {"model": f"bibliocraft:block/color/{colour}/wood/{wood}/seat"}}},
            )
    write(
        assets / "blockstates/desk_bell.json",
        {"variants": {"": {"model": "bibliocraft:block/desk_bell"}}},
    )
    write(
        assets / "blockstates/dinner_plate.json",
        {"variants": {"": {"model": "bibliocraft:block/dinner_plate"}}},
    )
    # The printing tables: facing variants only (waterlogged falls through the
    # same variant, as upstream's generated blockstate does), no uvlock.
    for name in ("printing_table", "iron_printing_table"):
        variants = {}
        for facing in FACINGS:
            entry = {"model": f"bibliocraft:block/{name}"}
            if ROTATION[facing]:
                entry["y"] = ROTATION[facing]
            variants[f"facing={facing}"] = entry
        write(assets / f"blockstates/{name}.json", {"variants": variants})
    # The sword pedestal: facing variants only (waterlogged falls through the
    # same variant, as upstream's generated blockstate does).
    sword_pedestal_variants = {}
    for facing in FACINGS:
        entry = {"model": "bibliocraft:block/sword_pedestal"}
        if ROTATION[facing]:
            entry["y"] = ROTATION[facing]
        sword_pedestal_variants[f"facing={facing}"] = entry
    write(
        assets / "blockstates/sword_pedestal.json",
        {"variants": sword_pedestal_variants},
    )
    # The clock family: facing variants on the fancy and wall forms (powered
    # and waterlogged fall through, as upstream's generated blockstates do),
    # facing x half on the grandfather.
    for wood in WOODS:
        for form in ("fancy_clock", "wall_fancy_clock"):
            variants = {}
            for facing in FACINGS:
                entry = {"model": f"bibliocraft:block/wood/{wood}/{form}", "uvlock": True}
                if ROTATION[facing]:
                    entry["y"] = ROTATION[facing]
                variants[f"facing={facing}"] = entry
            write(assets / f"blockstates/{wood}_{form}.json", {"variants": variants})
        grandfather_variants = {}
        for facing in FACINGS:
            for half in ("lower", "upper"):
                model = "grandfather_clock_bottom" if half == "lower" else "grandfather_clock_top"
                entry = {
                    "model": f"bibliocraft:block/wood/{wood}/{model}",
                    "uvlock": True,
                }
                if ROTATION[facing]:
                    entry["y"] = ROTATION[facing]
                grandfather_variants[f"facing={facing},half={half}"] = entry
        write(
            assets / f"blockstates/{wood}_grandfather_clock.json",
            {"variants": grandfather_variants},
        )
    # The fancy armour stands: facing x half, the wood forms on their own
    # bottom/top models and the iron one on the iron templates.
    for wood in WOODS:
        variants = {}
        for facing in FACINGS:
            for half in ("lower", "upper"):
                part = "bottom" if half == "lower" else "top"
                entry = {
                    "model": f"bibliocraft:block/wood/{wood}/fancy_armor_stand_{part}",
                    "uvlock": True,
                }
                if ROTATION[facing]:
                    entry["y"] = ROTATION[facing]
                variants[f"facing={facing},half={half}"] = entry
        write(
            assets / f"blockstates/{wood}_fancy_armor_stand.json",
            {"variants": variants},
        )
    iron_variants = {}
    for facing in FACINGS:
        for half in ("lower", "upper"):
            part = "bottom" if half == "lower" else "top"
            entry = {
                "model": f"bibliocraft:block/template/fancy_armor_stand/iron_{part}",
                "uvlock": True,
            }
            if ROTATION[facing]:
                entry["y"] = ROTATION[facing]
            iron_variants[f"facing={facing},half={half}"] = entry
    write(
        assets / "blockstates/iron_fancy_armor_stand.json",
        {"variants": iron_variants},
    )

    # The cookie jar: its model follows its `open` state (waterlogged falls
    # through the same variant, as upstream's generated blockstate does).
    write(
        assets / "blockstates/cookie_jar.json",
        {
            "variants": {
                "open=false": {"model": "bibliocraft:block/cookie_jar"},
                "open=true": {"model": "bibliocraft:block/cookie_jar_open"},
            }
        },
    )
    # The lamps: 12 variants each (facing x type; lit and waterlogged fall
    # through the same variant, as upstream's generated blockstate does).
    for metal in LAMP_METALS:
        for colour in [None] + SEAT_COLOURS:
            name = (
                f"{colour}_fancy_{metal}_lamp"
                if colour
                else f"fancy_{metal}_lamp"
            )
            root = (
                f"block/color/{colour}/fancy_{metal}_lamp"
                if colour
                else f"block/fancy_{metal}_lamp"
            )
            variants = {}
            for facing in FACINGS:
                for kind in LAMP_TYPES:
                    entry = {"model": f"bibliocraft:{root}_{kind}"}
                    if ROTATION[facing]:
                        entry["y"] = ROTATION[facing]
                    variants[f"facing={facing},type={kind}"] = entry
            write(assets / f"blockstates/{name}.json", {"variants": variants})
    # The lanterns: the same 12 variants each (facing x type).
    for metal in LANTERN_METALS:
        for colour in [None] + SEAT_COLOURS:
            name = (
                f"{colour}_fancy_{metal}_lantern"
                if colour
                else f"fancy_{metal}_lantern"
            )
            root = (
                f"block/color/{colour}/fancy_{metal}_lantern"
                if colour
                else f"block/fancy_{metal}_lantern"
            )
            variants = {}
            for facing in FACINGS:
                for kind in LAMP_TYPES:
                    entry = {"model": f"bibliocraft:{root}_{kind}"}
                    if ROTATION[facing]:
                        entry["y"] = ROTATION[facing]
                    variants[f"facing={facing},type={kind}"] = entry
            write(assets / f"blockstates/{name}.json", {"variants": variants})

    # The display cases: facing x open variants for the floor and the wall form
    # (waterlogged falls through), the wall form uvlocked as upstream's is.
    for wood in WOODS:
        for colour in SEAT_COLOURS:
            for wall in (False, True):
                prefix = "wall_" if wall else ""
                name = f"{colour}_{wood}_{prefix}display_case"
                root = f"block/color/{colour}/wood/{wood}/{prefix}display_case"
                variants = {}
                for facing in FACINGS:
                    for opened in ("false", "true"):
                        model = "open" if opened == "true" else "closed"
                        entry = {"model": f"bibliocraft:{root}_{model}"}
                        if wall:
                            entry["uvlock"] = True
                        if ROTATION[facing]:
                            entry["y"] = ROTATION[facing]
                        variants[f"facing={facing},open={opened}"] = entry
                write(assets / f"blockstates/{name}.json", {"variants": variants})

    # The disc rack: facing variants on both forms (waterlogged falls through),
    # the wall form uvlocked as upstream's is.
    for name, wall in (("disc_rack", False), ("wall_disc_rack", True)):
        variants = {}
        for facing in FACINGS:
            entry = {"model": f"bibliocraft:block/{name}"}
            if wall:
                entry["uvlock"] = True
            if ROTATION[facing]:
                entry["y"] = ROTATION[facing]
            variants[f"facing={facing}"] = entry
        write(assets / f"blockstates/{name}.json", {"variants": variants})

    # The fancy crafters: facing variants on the one model (powered and
    # waterlogged fall through, as upstream's generated blockstates leave them),
    # uvlocked as upstream's are.
    for wood in WOODS:
        variants = {}
        for facing in FACINGS:
            entry = {
                "model": f"bibliocraft:block/wood/{wood}/fancy_crafter",
                "uvlock": True,
            }
            if ROTATION[facing]:
                entry["y"] = ROTATION[facing]
            variants[f"facing={facing}"] = entry
        write(
            assets / f"blockstates/{wood}_fancy_crafter.json", {"variants": variants}
        )

    # The typewriters: upstream's own blockstate (facing x the eight paper
    # stages; waterlogged falls through), copied as generated.
    for name in typewriter_ids():
        copy_file(
            generated / f"assets/bibliocraft/blockstates/{name}.json",
            assets / f"blockstates/{name}.json",
        )
    # The seat backs: upstream's own blockstate per block (facing x type;
    # waterlogged falls through), copied as generated.
    for name in seat_back_matrix():
        copy_file(
            generated / f"assets/bibliocraft/blockstates/{name}.json",
            assets / f"blockstates/{name}.json",
        )
    # The clipboard: facing variants only (waterlogged falls through, as the
    # generated blockstate does), the board model turned per facing.
    clipboard_variants = {}
    for facing in FACINGS:
        entry = {"model": "bibliocraft:block/clipboard", "uvlock": True}
        if ROTATION[facing]:
            entry["y"] = ROTATION[facing]
        clipboard_variants[f"facing={facing}"] = entry
    write(assets / "blockstates/clipboard.json", {"variants": clipboard_variants})

    # ------------------------------------------------------- item definitions
    # A block item per block, plus `redstone_book` (upstream points it at
    # vanilla's written-book model through the 26.3 `items/` definition).
    items = (
        wood_family_ids("bookcase")
        + wood_family_ids("potion_shelf")
        + wood_family_ids("shelf")
        + wood_family_ids("label")
        + wood_family_ids("table")
        + wood_family_ids("tool_rack")
        + seat_matrix()
        + lamp_matrix()
        + lantern_matrix()
        + display_case_matrix()
        + wood_family_ids("fancy_clock")
        + wood_family_ids("grandfather_clock")
        + wood_family_ids("fancy_armor_stand")
        + wood_family_ids("fancy_sign")
        + wood_family_ids("fancy_crafter")
        + typewriter_ids()
        + seat_back_type_items()
        + [
            "clipboard",
            "cookie_jar",
            "desk_bell",
            "dinner_plate",
            "disc_rack",
            "iron_fancy_armor_stand",
            "iron_printing_table",
            "printing_table",
            "redstone_book",
            "slotted_book",
            "sword_pedestal",
            "typewriter_page",
        ]
    )
    for name in items:
        copy_file(
            generated / f"assets/bibliocraft/items/{name}.json",
            assets / f"items/{name}.json",
        )

    # ---------------------------------------------------------------- lang
    upstream_lang = json.loads(
        (generated / "assets/bibliocraft/lang/en_us.json").read_text()
    )
    keys = [f"block.bibliocraft.{name}" for name in items if name != "redstone_book"]
    # The wall display case and the wall disc rack have no item of their own,
    # but upstream names them too.
    keys += [f"block.bibliocraft.{name}" for name in wall_display_case_matrix()]
    keys += ["block.bibliocraft.wall_disc_rack"]
    # The wall fancy clock has no item of its own either, but upstream names it.
    keys += [f"block.bibliocraft.{wood}_wall_fancy_clock" for wood in WOODS]
    # The wall fancy sign has no item of its own either, but upstream names it.
    keys += [f"block.bibliocraft.{wood}_wall_fancy_sign" for wood in WOODS]
    # The seat back blocks have no item of their own; their five type items do.
    keys += [f"block.bibliocraft.{name}" for name in seat_back_matrix()]
    keys += [f"item.bibliocraft.{name}" for name in seat_back_type_items()]
    keys += [
        "item.bibliocraft.redstone_book",
        "item.bibliocraft.slotted_book",
        "item.bibliocraft.slotted_book.text",
        # The content menus' titles (`BCMenuBlockEntity.defaultName`).
        "container.bibliocraft.bookcase",
        "container.bibliocraft.shelf",
        "container.bibliocraft.potion_shelf",
        "container.bibliocraft.cookie_jar",
        "container.bibliocraft.disc_rack",
        "container.bibliocraft.printing_table",
        "container.bibliocraft.label",
        "container.bibliocraft.fancy_armor_stand",
        "container.bibliocraft.fancy_crafter",
        "container.bibliocraft.tool_rack",
        "itemGroup.bibliocraft",
        # The desk bell and display case sound subtitles (`BCSoundDefinitionsProvider`).
        "subtitles.bibliocraft.desk_bell",
        "subtitles.bibliocraft.display_case.open",
        "subtitles.bibliocraft.display_case.close",
        # The clock's tick, tock and chime.
        "subtitles.bibliocraft.clock.tick",
        "subtitles.bibliocraft.clock.tock",
        "subtitles.bibliocraft.clock.chime",
        # The typewriter's page item, its no-paper message and its sounds.
        "item.bibliocraft.typewriter_page",
        "block.bibliocraft.typewriter.no_paper",
        "subtitles.bibliocraft.typewriter.add_paper",
        "subtitles.bibliocraft.typewriter.chime",
        "subtitles.bibliocraft.typewriter.take_page",
        "subtitles.bibliocraft.typewriter.type",
        "subtitles.bibliocraft.typewriter.typing",
    ]
    write(
        assets / "lang/en_us.json",
        {key: upstream_lang[key] for key in keys if key in upstream_lang},
    )

    # ------------------------------------------------------------- sounds
    # The desk bell's four rings (`BCSoundEvents.DESK_BELL`, the datagen
    # provider's `desk_bell/` × 4 entry) and the display case's open/close
    # (`BCSoundEvents.DISPLAY_CASE_OPEN`/`_CLOSE`); only the entries these
    # families use are carried.
    for index in range(4):
        copy_file(
            resources / f"assets/bibliocraft/sounds/desk_bell/{index}.ogg",
            assets / f"sounds/desk_bell/{index}.ogg",
        )
    for name in ("open", "close"):
        copy_file(
            resources / f"assets/bibliocraft/sounds/display_case/{name}.ogg",
            assets / f"sounds/display_case/{name}.ogg",
        )
    # The clock's chime and its five tick/tock pairs.
    copy_file(
        resources / "assets/bibliocraft/sounds/clock/chime.ogg",
        assets / "sounds/clock/chime.ogg",
    )
    for index in range(5):
        for kind in ("tick", "tock"):
            copy_file(
                resources / f"assets/bibliocraft/sounds/clock/{kind}_{index}.ogg",
                assets / f"sounds/clock/{kind}_{index}.ogg",
            )
    # The typewriter's five sound events and their nine files
    # (`BCSoundEvents.TYPEWRITER_*`).
    for name in (
        "add_paper",
        "chime",
        "take_page",
        "type",
        "typing_0",
        "typing_1",
        "typing_2",
        "typing_3",
        "typing_4",
    ):
        copy_file(
            resources / f"assets/bibliocraft/sounds/typewriter/{name}.ogg",
            assets / f"sounds/typewriter/{name}.ogg",
        )
    upstream_sounds = json.loads(
        (generated / "assets/bibliocraft/sounds.json").read_text()
    )
    write(
        assets / "sounds.json",
        {
            "desk_bell": upstream_sounds["desk_bell"],
            "display_case_open": upstream_sounds["display_case_open"],
            "display_case_close": upstream_sounds["display_case_close"],
            "clock_chime": upstream_sounds["clock_chime"],
            "clock_tick": upstream_sounds["clock_tick"],
            "clock_tock": upstream_sounds["clock_tock"],
            "typewriter_add_paper": upstream_sounds["typewriter_add_paper"],
            "typewriter_chime": upstream_sounds["typewriter_chime"],
            "typewriter_take_page": upstream_sounds["typewriter_take_page"],
            "typewriter_type": upstream_sounds["typewriter_type"],
            "typewriter_typing": upstream_sounds["typewriter_typing"],
        },
    )

    # -------------------------------------------------------- block declarations
    wood_properties = {
        "hardness": 2.0,
        "explosion_resistance": 3.0,
        "requires_tool": False,
        "sounds": "minecraft:oak_planks",
        "map_color": 13,
    }
    bookcase = {
        "template": "minecraft:white_glazed_terracotta",
        "properties": wood_properties,
        "state_properties": {"waterlogged": {"type": "boolean"}},
        "default_state": {"facing": "north", "waterlogged": "false"},
        "shapes": {"property": "facing", "values": facing_boxes(BOOKCASE_NORTH)},
        "item": True,
    }
    shelf = {
        "template": "minecraft:white_glazed_terracotta",
        "properties": wood_properties,
        "state_properties": {"waterlogged": {"type": "boolean"}},
        "default_state": {"facing": "north", "waterlogged": "false"},
        "shapes": {"property": "facing", "values": facing_boxes(SHELF_NORTH)},
        "item": True,
    }
    # The potion shelf: the same facing + waterlogged state set, its own three-box
    # shape, and upstream's `noOcclusion` (the panel is thin).
    potion_shelf = {
        "template": "minecraft:white_glazed_terracotta",
        "properties": {**wood_properties, "occludes": False},
        "state_properties": {"waterlogged": {"type": "boolean"}},
        "default_state": {"facing": "north", "waterlogged": "false"},
        "shapes": {"property": "facing", "values": facing_boxes(POTION_SHELF_NORTH)},
        "item": True,
    }
    # The tool rack: the same facing + waterlogged state set, its thirteen-box
    # shape, and upstream's `noOcclusion` (the rack is a frame and a panel).
    tool_rack = {
        "template": "minecraft:white_glazed_terracotta",
        "properties": {**wood_properties, "occludes": False},
        "state_properties": {"waterlogged": {"type": "boolean"}},
        "default_state": {"facing": "north", "waterlogged": "false"},
        "shapes": {"property": "facing", "values": facing_boxes(TOOL_RACK_NORTH)},
        "item": True,
    }
    # The label: the same facing + waterlogged state set and five-box shape,
    # upstream's `noOcclusion` and the dynamic light of its stored blocks
    # (`LabelBlock.getLightEmission`, answered by its Part).
    label = {
        "template": "minecraft:white_glazed_terracotta",
        "properties": {**wood_properties, "occludes": False, "dynamic_light": True},
        "state_properties": {"waterlogged": {"type": "boolean"}},
        "default_state": {"facing": "north", "waterlogged": "false"},
        "shapes": {"property": "facing", "values": facing_boxes(LABEL_NORTH)},
        "item": True,
    }
    seat = {
        # `oak_log` has exactly `axis`; its name sorts before `occupied`, so
        # the declared properties fan out after the template state and the
        # registry's state order stays valid. The seat is not directional, so
        # the extra axis state is a documented template artefact.
        "template": "minecraft:oak_log",
        "properties": wood_properties,
        "state_properties": {
            "occupied": {"type": "boolean"},
            "waterlogged": {"type": "boolean"},
        },
        "default_state": {"axis": "y", "occupied": "false", "waterlogged": "false"},
        "shapes": {
            "property": "axis",
            "values": {"x": SEAT_BOXES, "y": SEAT_BOXES, "z": SEAT_BOXES},
        },
        "item": True,
    }
    desk_bell = {
        "template": "minecraft:mangrove_roots",
        "properties": {
            "hardness": 5.0,
            "explosion_resistance": 6.0,
            "requires_tool": True,
            "sounds": "minecraft:iron_block",
            "map_color": 33,
        },
        "default_state": {"waterlogged": "false"},
        "shapes": {
            "property": "waterlogged",
            "values": {"false": DESK_BELL_BOXES, "true": DESK_BELL_BOXES},
        },
        "item": True,
    }
    # The fancy crafter: white glazed terracotta again (facing + waterlogged,
    # `BCFacingBlock`'s placement) plus the declared `powered` its neighbour
    # change binds (`FancyCrafterBlock`), upstream's `noOcclusion`, and the
    # seven-box facing shape.
    fancy_crafter = {
        "template": "minecraft:white_glazed_terracotta",
        "properties": {**wood_properties, "occludes": False},
        "state_properties": {
            "waterlogged": {"type": "boolean"},
            "powered": {"type": "boolean"},
        },
        "default_state": {
            "facing": "north",
            "waterlogged": "false",
            "powered": "false",
        },
        "shapes": {"property": "facing", "values": facing_boxes(FANCY_CRAFTER_NORTH)},
        "item": True,
    }
    # The table: white glazed terracotta again (facing + waterlogged, upstream
    # BCFacingBlock's placement), plus the declared `type` connection enum. Its
    # outline and collision are the same type × facing table
    # (`TableBlock.getShape` is both in vanilla).
    table = {
        "template": "minecraft:white_glazed_terracotta",
        "properties": wood_properties,
        "state_properties": {
            "type": {"type": "enum", "values": TABLE_TYPES},
            "waterlogged": {"type": "boolean"},
        },
        "default_state": {"facing": "north", "type": "none", "waterlogged": "false"},
        "shapes": table_shapes(),
        "collision_shapes": table_shapes(),
        "item": True,
    }
    for family, declaration in (
        ("bookcase", bookcase),
        ("shelf", shelf),
        ("potion_shelf", potion_shelf),
        ("tool_rack", tool_rack),
        ("label", label),
        ("table", table),
        ("fancy_crafter", fancy_crafter),
    ):
        for name in wood_family_ids(family):
            write(data / f"bibliocraft/horizon/block/{name}.json", declaration)
    # The fancy signs: the floor form names the wall form (its item places
    # either - a ceiling click the floor, a side click the wall), and the wall
    # form has no item of its own (`FancySignItem` is the floor one). The floor
    # adds `hanging` to the shared face states (`AbstractFancySignBlock`
    # declares `upside_down` and `waxed`; `FancySignBlock` adds `hanging`).
    fancy_sign = {
        "template": "minecraft:white_glazed_terracotta",
        "properties": wood_properties,
        "state_properties": {
            "hanging": {"type": "boolean"},
            "upside_down": {"type": "boolean"},
            "waxed": {"type": "boolean"},
            "waterlogged": {"type": "boolean"},
        },
        "default_state": {
            "facing": "north",
            "hanging": "false",
            "upside_down": "false",
            "waxed": "false",
            "waterlogged": "false",
        },
        "shapes": fancy_sign_shapes(),
        "item": True,
    }
    wall_fancy_sign = {
        "template": "minecraft:white_glazed_terracotta",
        "properties": wood_properties,
        "state_properties": {
            "upside_down": {"type": "boolean"},
            "waxed": {"type": "boolean"},
            "waterlogged": {"type": "boolean"},
        },
        "default_state": {
            "facing": "north",
            "upside_down": "false",
            "waxed": "false",
            "waterlogged": "false",
        },
        "shapes": {"property": "facing", "values": facing_boxes(WALL_FANCY_SIGN_NORTH)},
        "item": False,
    }
    for wood in WOODS:
        floor = f"{wood}_fancy_sign"
        wall = f"{wood}_wall_fancy_sign"
        write(
            data / f"bibliocraft/horizon/block/{floor}.json",
            {**fancy_sign, "wall_block": f"bibliocraft:{wall}"},
        )
        write(data / f"bibliocraft/horizon/block/{wall}.json", wall_fancy_sign)
    for colour in SEAT_COLOURS:
        for name in seat_ids(colour):
            write(data / f"bibliocraft/horizon/block/{name}.json", seat)
    # The seat backs: facing + waterlogged + the `type` enum the five items
    # place (`SeatBackBlock` extends `BCFacingBlock` and adds TYPE). The block
    # has no item of its own: each type item names it with `"block"`, and the
    # shape is the facing x type table.
    seat_back = {
        "template": "minecraft:white_glazed_terracotta",
        "properties": wood_properties,
        "state_properties": {
            "type": {"type": "enum", "values": SEAT_BACK_TYPES},
            "waterlogged": {"type": "boolean"},
        },
        "default_state": {"facing": "north", "type": "small", "waterlogged": "false"},
        "shapes": seat_back_shapes(),
        "item": False,
    }
    for name in seat_back_matrix():
        write(data / f"bibliocraft/horizon/block/{name}.json", seat_back)
    # The five type items of each seat back: a plain item that places the block
    # (`SeatBackItem` is a BlockItem; its type is written by the item Part).
    for wood in WOODS:
        for colour in SEAT_COLOURS:
            block = f"{colour}_{wood}_seat_back"
            for kind in SEAT_BACK_TYPES:
                write(
                    data / f"bibliocraft/horizon/item/{colour}_{wood}_{kind}_seat_back.json",
                    {"template": "minecraft:wheat_seeds", "block": f"bibliocraft:{block}"},
                )
    write(data / "bibliocraft/horizon/block/desk_bell.json", desk_bell)
    # The printing tables: white glazed terracotta again (facing + waterlogged,
    # `BCFacingBlock`'s placement), the shape turned by facing axis
    # (`PrintingTableBlock.getShape`), and upstream's `noOcclusion`.
    printing_properties = {**wood_properties, "map_color": 13}
    iron_properties = {
        "hardness": 5.0,
        "explosion_resistance": 6.0,
        "requires_tool": True,
        "sounds": "minecraft:iron_block",
        "map_color": 33,
    }
    for name, properties in (
        ("printing_table", printing_properties),
        ("iron_printing_table", iron_properties),
    ):
        write(
            data / f"bibliocraft/horizon/block/{name}.json",
            {
                "template": "minecraft:white_glazed_terracotta",
                "properties": {**properties, "occludes": False},
                "state_properties": {"waterlogged": {"type": "boolean"}},
                "default_state": {"facing": "north", "waterlogged": "false"},
                "shapes": {
                    "property": "facing",
                    "values": printing_table_shapes(),
                },
                "item": True,
            },
        )

    # The cookie jar: upstream copies glass's properties
    # (`Properties.ofFullCopy(Blocks.GLASS)`), so the glass template is literal.
    # It declares its own `open` (written by the menu's opener counter) beside
    # `waterlogged`, and its shape is the open/closed pair (outline and
    # collision are the same in vanilla when only `getShape` is overridden).
    cookie_jar_shapes = {
        "properties": ["open"],
        "values": {"false": COOKIE_JAR_CLOSED_BOXES, "true": COOKIE_JAR_OPEN_BOXES},
    }
    cookie_jar = {
        "template": "minecraft:glass",
        "state_properties": {
            "open": {"type": "boolean"},
            "waterlogged": {"type": "boolean"},
        },
        "default_state": {"open": "false", "waterlogged": "false"},
        "shapes": cookie_jar_shapes,
        "collision_shapes": cookie_jar_shapes,
        "item": True,
    }
    write(data / "bibliocraft/horizon/block/cookie_jar.json", cookie_jar)

    # The dinner plate: upstream copies smooth quartz's properties
    # (`Properties.ofFullCopy(Blocks.SMOOTH_QUARTZ).noOcclusion()`), so the
    # smooth_quartz template is literal. It declares upstream's `progress` 0..3
    # (the bite counter the click writes) beside `waterlogged`, and its fixed
    # fifteen-box shape is the default for every state.
    dinner_plate = {
        "template": "minecraft:smooth_quartz",
        "properties": {
            "hardness": 0.8,
            "explosion_resistance": 0.8,
            "requires_tool": True,
            "sounds": "minecraft:stone",
            "occludes": False,
        },
        "state_properties": {
            "progress": {"type": "enum", "values": ["0", "1", "2", "3"]},
            "waterlogged": {"type": "boolean"},
        },
        "default_state": {"progress": "0", "waterlogged": "false"},
        "shapes": {"default": DINNER_PLATE_BOXES},
        "collision_shapes": {"default": DINNER_PLATE_BOXES},
        "item": True,
    }
    write(data / "bibliocraft/horizon/block/dinner_plate.json", dinner_plate)

    # The sword pedestal: upstream copies smooth stone's properties
    # (`Properties.ofFullCopy(Blocks.SMOOTH_STONE).noOcclusion()`) and adds
    # `facing` + `waterlogged`; its shape reads the facing's axis, and
    # `getShape` is outline and collision alike.
    sword_pedestal_boxes = facing_boxes(SWORD_PEDESTAL_Z)
    sword_pedestal = {
        "template": "minecraft:white_glazed_terracotta",
        "properties": {
            "hardness": 1.5,
            "explosion_resistance": 6.0,
            "requires_tool": True,
            "sounds": "minecraft:stone",
            "occludes": False,
        },
        "state_properties": {"waterlogged": {"type": "boolean"}},
        "default_state": {"facing": "north", "waterlogged": "false"},
        "shapes": {"property": "facing", "values": sword_pedestal_boxes},
        "collision_shapes": {"property": "facing", "values": sword_pedestal_boxes},
        # `BCItems.SWORD_PEDESTAL` registers a default `dyed_color` (green,
        # `SwordPedestalBlock.DEFAULT_COLOR`), but the content admission knows
        # only the component types a vanilla item carries and none carries
        # `minecraft:dyed_color` at this pin (it refuses it as "not a known
        # component type"), so the item's default colour is not declared here.
        # The 16 recipes still name their colour on the result (data, not a
        # declaration), and nothing in the port renders the tint anyway.
        "item": True,
    }
    write(data / "bibliocraft/horizon/block/sword_pedestal.json", sword_pedestal)

    # The clock family: the three forms per wood, each on the facing-carrying
    # template with `powered` declared beside `waterlogged`; the fancy clock's
    # item places its wall form off a side click, and the grandfather's state
    # gains the `half` its two blocks are told apart by.
    clock_properties = {**wood_properties, "occludes": False}
    clock_states = {
        "waterlogged": {"type": "boolean"},
        "powered": {"type": "boolean"},
    }
    clock_default = {"facing": "north", "waterlogged": "false", "powered": "false"}
    for wood in WOODS:
        fancy = f"{wood}_fancy_clock"
        wall = f"{wood}_wall_fancy_clock"
        grandfather = f"{wood}_grandfather_clock"
        write(
            data / f"bibliocraft/horizon/block/{fancy}.json",
            {
                "template": "minecraft:white_glazed_terracotta",
                "properties": clock_properties,
                "state_properties": clock_states,
                "default_state": clock_default,
                "shapes": fancy_clock_shapes(),
                "item": True,
                "wall_block": f"bibliocraft:{wall}",
            },
        )
        write(
            data / f"bibliocraft/horizon/block/{wall}.json",
            {
                "template": "minecraft:white_glazed_terracotta",
                "properties": clock_properties,
                "state_properties": clock_states,
                "default_state": clock_default,
                "shapes": wall_clock_shapes(),
                "item": False,
            },
        )
        write(
            data / f"bibliocraft/horizon/block/{grandfather}.json",
            {
                "template": "minecraft:white_glazed_terracotta",
                "properties": clock_properties,
                "state_properties": {
                    **clock_states,
                    "half": {"type": "enum", "values": ["lower", "upper"]},
                },
                "default_state": {**clock_default, "half": "lower"},
                "shapes": grandfather_clock_shapes(),
                "item": True,
            },
        )

    # The fancy armour stands: white glazed terracotta again (facing +
    # waterlogged, `BCFacingBlock`), the declared `half` the two blocks are
    # told apart by and upstream's `noOcclusion`; the wood ones copy the wood
    # type's properties, the iron one iron block's.
    stand_states = {
        "waterlogged": {"type": "boolean"},
        "half": {"type": "enum", "values": ["lower", "upper"]},
    }
    stand_shapes = fancy_armor_stand_shapes()
    stand_default = {"facing": "north", "waterlogged": "false", "half": "lower"}
    for wood in WOODS:
        write(
            data / f"bibliocraft/horizon/block/{wood}_fancy_armor_stand.json",
            {
                "template": "minecraft:white_glazed_terracotta",
                "properties": {**wood_properties, "occludes": False},
                "state_properties": stand_states,
                "default_state": stand_default,
                "shapes": stand_shapes,
                "item": True,
            },
        )
    write(
        data / "bibliocraft/horizon/block/iron_fancy_armor_stand.json",
        {
            "template": "minecraft:white_glazed_terracotta",
            "properties": {**iron_properties, "occludes": False},
            "state_properties": stand_states,
            "default_state": stand_default,
            "shapes": stand_shapes,
            "item": True,
        },
    )

    # The typewriters: terracotta's own properties (upstream copies
    # `Blocks.TERRACOTTA` and marks it noOcclusion), the facing template's
    # placement, and the declared `paper` (upstream's integer property 0..7 the
    # typed line drives; an enum carries the same eight values) beside
    # `waterlogged`. Outlining and collision differ (`getShape` vs
    # `getCollisionShape`), the paper does not change either.
    typewriter = {
        "template": "minecraft:white_glazed_terracotta",
        "properties": {
            "hardness": 1.25,
            "explosion_resistance": 4.2,
            "requires_tool": True,
            "sounds": "minecraft:stone",
            "occludes": False,
        },
        "state_properties": {
            "paper": {"type": "enum", "values": [str(index) for index in range(8)]},
            "waterlogged": {"type": "boolean"},
        },
        "default_state": {"facing": "north", "paper": "0", "waterlogged": "false"},
        "shapes": {"property": "facing", "values": facing_boxes(TYPEWRITER_SHAPE_NORTH)},
        "collision_shapes": {
            "property": "facing",
            "values": facing_boxes(TYPEWRITER_COLLISION_NORTH),
        },
        "item": True,
    }
    for name in typewriter_ids():
        write(data / f"bibliocraft/horizon/block/{name}.json", typewriter)

    # The fancy lamps: `fancyLightProperties` copies the metal block (hardness,
    # blast resistance), overrides LANTERN sounds and noOcclusion, and emits
    # 15 while `lit`; the mounting type and the lit state ride on the template's
    # facing. Shapes are per type x facing, outline and collision the same.
    lamp_shapes_table = lamp_shapes()
    for metal in LAMP_METALS:
        lamp = {
            "template": "minecraft:white_glazed_terracotta",
            "properties": {
                "hardness": 3.0 if metal == "gold" else 5.0,
                "explosion_resistance": 6.0,
                "requires_tool": True,
                "sounds": "minecraft:lantern",
                "occludes": False,
            },
            "state_properties": {
                "lit": {"type": "boolean"},
                "type": {"type": "enum", "values": LAMP_TYPES},
                "waterlogged": {"type": "boolean"},
            },
            "default_state": {
                "facing": "north",
                "lit": "true",
                "type": "standing",
                "waterlogged": "false",
            },
            "state_light": {"properties": ["lit"], "values": {"true": 15, "false": 0}},
            "shapes": lamp_shapes_table,
            "collision_shapes": lamp_shapes_table,
            "item": True,
        }
        for name in lamp_names_for(metal):
            write(data / f"bibliocraft/horizon/block/{name}.json", lamp)

    # The fancy lanterns: the same template and state set with their own shape
    # table; `fancyLightProperties` again emits 15 while `lit`.
    lantern_shapes_table = lantern_shapes()
    for metal in LANTERN_METALS:
        lantern = {
            "template": "minecraft:white_glazed_terracotta",
            "properties": {
                "hardness": 3.0 if metal == "gold" else 5.0,
                "explosion_resistance": 6.0,
                "requires_tool": True,
                "sounds": "minecraft:lantern",
                "occludes": False,
            },
            "state_properties": {
                "lit": {"type": "boolean"},
                "type": {"type": "enum", "values": LAMP_TYPES},
                "waterlogged": {"type": "boolean"},
            },
            "default_state": {
                "facing": "north",
                "lit": "true",
                "type": "standing",
                "waterlogged": "false",
            },
            "state_light": {"properties": ["lit"], "values": {"true": 15, "false": 0}},
            "shapes": lantern_shapes_table,
            "collision_shapes": lantern_shapes_table,
            "item": True,
        }
        for name in lantern_names_for(metal):
            write(data / f"bibliocraft/horizon/block/{name}.json", lantern)

    # The display cases: the floor form names the wall form (the item places
    # either - up is the floor, a horizontal face the wall, as a sign's item
    # does), and the wall form has no item of its own (`DisplayCaseItem` is the
    # floor one, and the wall form's pick-block). Both answer `open` and
    # `waterlogged` beside the template's `facing`.
    display_case = {
        "template": "minecraft:white_glazed_terracotta",
        "properties": {**wood_properties, "occludes": False},
        "state_properties": {
            "waterlogged": {"type": "boolean"},
            "open": {"type": "boolean"},
        },
        "default_state": {"facing": "north", "waterlogged": "false", "open": "false"},
        "shapes": display_case_shapes(),
        "item": True,
    }
    wall_display_case = {
        "template": "minecraft:white_glazed_terracotta",
        "properties": {**wood_properties, "occludes": False},
        "state_properties": {
            "waterlogged": {"type": "boolean"},
            "open": {"type": "boolean"},
        },
        "default_state": {"facing": "north", "waterlogged": "false", "open": "false"},
        "shapes": wall_display_case_shapes(),
        "item": False,
    }
    for wood in WOODS:
        for colour in SEAT_COLOURS:
            floor = f"{colour}_{wood}_display_case"
            wall = f"{colour}_{wood}_wall_display_case"
            write(
                data / f"bibliocraft/horizon/block/{floor}.json",
                {**display_case, "wall_block": f"bibliocraft:{wall}"},
            )
            write(data / f"bibliocraft/horizon/block/{wall}.json", wall_display_case)

    # The disc rack: the floor form names the wall form (the item places either -
    # an up click is the floor, a side click the wall, as a sign's item does), and
    # the wall form has no item of its own (`DiscRackItem` is the floor one).
    disc_rack = {
        "template": "minecraft:white_glazed_terracotta",
        "properties": {**wood_properties, "occludes": False},
        "state_properties": {"waterlogged": {"type": "boolean"}},
        "default_state": {"facing": "north", "waterlogged": "false"},
        "shapes": disc_rack_shapes(),
        "item": True,
        "wall_block": "bibliocraft:wall_disc_rack",
    }
    wall_disc_rack = {
        "template": "minecraft:white_glazed_terracotta",
        "properties": {**wood_properties, "occludes": False},
        "state_properties": {"waterlogged": {"type": "boolean"}},
        "default_state": {"facing": "north", "waterlogged": "false"},
        "shapes": wall_disc_rack_shapes(),
        "item": False,
    }
    write(data / "bibliocraft/horizon/block/disc_rack.json", disc_rack)
    write(data / "bibliocraft/horizon/block/wall_disc_rack.json", wall_disc_rack)

    # The clipboard: white glazed terracotta again (facing + waterlogged,
    # `BCFacingBlock`'s placement) with upstream's `instabreak().sound(Wood)`
    # and the board-and-clip shape turned per facing (`ClipboardBlock.getShape`).
    # Its content is saved data on the block entity, so it declares no container
    # and no menu, and its item is declared below (one per stack).
    # `requires_tool` must be declared false: upstream's `instabreak()` block has
    # no `requiresCorrectToolForDrops`, while the template (white glazed
    # terracotta) requires a pickaxe. Inherited, a survival break with any other
    # tool does not harvest, so the loot table never runs and the clipboard
    # drops nothing (measured: runs 50921336638, 50926672621, 50931741942).
    write(
        data / "bibliocraft/horizon/block/clipboard.json",
        {
            "template": "minecraft:white_glazed_terracotta",
            "properties": {
                "hardness": 0.0,
                "explosion_resistance": 0.0,
                "requires_tool": False,
                "sounds": "minecraft:oak_planks",
                "push_reaction": "IMMOVEABLE",
            },
            "state_properties": {"waterlogged": {"type": "boolean"}},
            "default_state": {"facing": "north", "waterlogged": "false"},
            "shapes": {"property": "facing", "values": facing_boxes(CLIPBOARD_NORTH)},
            "item": False,
        },
    )

    # ---------------------------------------------------------------- recipes
    recipe_sources = {
        "clipboard": "clipboard.json",
        "cookie_jar": "cookie_jar.json",
        "desk_bell": "desk_bell.json",
        "dinner_plate": "dinner_plate.json",
        "disc_rack": "disc_rack.json",
        "redstone_book": "redstone_book.json",
        "slotted_book": "slotted_book.json",
    }
    for family in (
        "bookcase",
        "shelf",
        "potion_shelf",
        "label",
        "table",
        "tool_rack",
        "fancy_sign",
        "fancy_crafter",
    ):
        for wood in WOODS:
            recipe_sources[f"{wood}_{family}"] = f"wood/{wood}/{family}.json"
    for wood in WOODS:
        for family in ("fancy_clock", "grandfather_clock"):
            recipe_sources[f"{wood}_{family}"] = f"wood/{wood}/{family}.json"
    for wood in WOODS:
        recipe_sources[f"{wood}_fancy_armor_stand"] = (
            f"wood/{wood}/fancy_armor_stand.json"
        )
    recipe_sources["iron_fancy_armor_stand"] = "iron_fancy_armor_stand.json"
    recipe_sources["typewriter"] = "typewriter.json"
    recipe_sources["printing_table"] = "printing_table.json"
    recipe_sources["iron_printing_table"] = "iron_printing_table.json"
    for colour in SEAT_COLOURS:
        recipe_sources[f"{colour}_typewriter"] = f"color/{colour}/typewriter.json"
    for colour in SEAT_COLOURS:
        for wood in WOODS:
            recipe_sources[f"{colour}_{wood}_seat"] = (
                f"color/{colour}/wood/{wood}/seat.json"
            )
            for kind in SEAT_BACK_TYPES:
                recipe_sources[f"{colour}_{wood}_{kind}_seat_back"] = (
                    f"color/{colour}/wood/{wood}/{kind}_seat_back.json"
                )
    for metal in LAMP_METALS:
        recipe_sources[f"fancy_{metal}_lamp"] = f"fancy_{metal}_lamp.json"
        for colour in SEAT_COLOURS:
            recipe_sources[f"{colour}_fancy_{metal}_lamp"] = (
                f"color/{colour}/fancy_{metal}_lamp.json"
            )
    for metal in LANTERN_METALS:
        recipe_sources[f"fancy_{metal}_lantern"] = f"fancy_{metal}_lantern.json"
        for colour in SEAT_COLOURS:
            recipe_sources[f"{colour}_fancy_{metal}_lantern"] = (
                f"color/{colour}/fancy_{metal}_lantern.json"
            )
    for colour in SEAT_COLOURS:
        for wood in WOODS:
            recipe_sources[f"{colour}_{wood}_display_case"] = (
                f"color/{colour}/wood/{wood}/display_case.json"
            )
    # The sword pedestal: one recipe per wool colour, all producing the same
    # block with that colour's `dyed_color` component (the jar's own recipes).
    for colour in SEAT_COLOURS:
        recipe_sources[f"sword_pedestal_{colour}"] = (
            f"color/{colour}/sword_pedestal.json"
        )
    for name, relative in recipe_sources.items():
        recipe = json.loads(
            (generated / f"data/bibliocraft/recipe/{relative}").read_text()
        )
        write(data / f"bibliocraft/recipe/{name}.json", recipe)
    # The page-cloning recipe's type is the mod's own crafting kind
    # (`TypewriterPageCloningRecipe`). Upstream keeps the file in vanilla's
    # namespace; the package refuses a mod adding recipe files there, so it
    # lives in the mod's own `recipe/` (the type is what the loader reads).
    copy_file(
        generated / "data/minecraft/recipe/typewriter_page_cloning.json",
        data / "bibliocraft/recipe/typewriter_page_cloning.json",
    )
    # The printing table's page-binding recipe (`PrintingTableBindingTypewriterPagesRecipe`):
    # a mod-owned type the port reads itself.
    copy_file(
        generated / "data/bibliocraft/recipe/typewriter_pages_binding.json",
        data / "bibliocraft/recipe/typewriter_pages_binding.json",
    )

    # ------------------------------------------------------------------ loot
    looted = (
        wood_family_ids("bookcase")
        + wood_family_ids("potion_shelf")
        + wood_family_ids("shelf")
        + wood_family_ids("label")
        + wood_family_ids("table")
        + wood_family_ids("tool_rack")
        + seat_matrix()
        + lamp_matrix()
        + lantern_matrix()
        + display_case_matrix()
        + wood_family_ids("fancy_clock")
        + wood_family_ids("grandfather_clock")
        + wood_family_ids("fancy_sign")
        + wood_family_ids("fancy_crafter")
        + typewriter_ids()
        + [
            "clipboard",
            "cookie_jar",
            "desk_bell",
            "dinner_plate",
            "disc_rack",
            "iron_printing_table",
            "printing_table",
            "sword_pedestal",
        ]
    )
    for name in looted:
        write(
            data / f"bibliocraft/loot_table/blocks/{name}.json",
            {
                "type": "minecraft:block",
                "pools": [
                    {
                        # 26.3 uses one `condition` object, not 1.21's
                        # `conditions` list plus `bonus_rolls`.
                        "condition": {"type": "minecraft:survives_explosion"},
                        "entries": [
                            {
                                "type": "minecraft:item",
                                "name": f"bibliocraft:{name}",
                            }
                        ],
                        "rolls": 1,
                    }
                ],
                "random_sequence": f"bibliocraft:blocks/{name}",
            },
        )
    # The wall display case has no item of its own: it drops the floor one
    # (`DatagenUtil.createDefaultTable(BCBlocks.DISPLAY_CASE.get(...))`).
    for wood in WOODS:
        for colour in SEAT_COLOURS:
            wall = f"{colour}_{wood}_wall_display_case"
            write(
                data / f"bibliocraft/loot_table/blocks/{wall}.json",
                {
                    "type": "minecraft:block",
                    "pools": [
                        {
                            "condition": {"type": "minecraft:survives_explosion"},
                            "entries": [
                                {
                                    "type": "minecraft:item",
                                    "name": f"bibliocraft:{colour}_{wood}_display_case",
                                }
                            ],
                            "rolls": 1,
                        }
                    ],
                    "random_sequence": f"bibliocraft:blocks/{wall}",
                },
            )
    # The wall disc rack has no item of its own either: it drops the floor one.
    write(
        data / "bibliocraft/loot_table/blocks/wall_disc_rack.json",
        {
            "type": "minecraft:block",
            "pools": [
                {
                    "condition": {"type": "minecraft:survives_explosion"},
                    "entries": [
                        {
                            "type": "minecraft:item",
                            "name": "bibliocraft:disc_rack",
                        }
                    ],
                    "rolls": 1,
                }
            ],
            "random_sequence": "bibliocraft:blocks/wall_disc_rack",
        },
    )
    # The wall clock has no item of its own: it drops the fancy one
    # (`DatagenUtil.createDefaultTable(BCBlocks.WALL_FANCY_CLOCK.get(...))`).
    for wood in WOODS:
        wall = f"{wood}_wall_fancy_clock"
        write(
            data / f"bibliocraft/loot_table/blocks/{wall}.json",
            {
                "type": "minecraft:block",
                "pools": [
                    {
                        "condition": {"type": "minecraft:survives_explosion"},
                        "entries": [
                            {"type": "minecraft:item", "name": f"bibliocraft:{wood}_fancy_clock"}
                        ],
                        "rolls": 1,
                    }
                ],
                "random_sequence": f"bibliocraft:blocks/{wall}",
            },
        )
    # The wall fancy sign has no item of its own either: it drops the floor
    # one (`DatagenUtil.createDefaultTable(BCBlocks.FANCY_SIGN.get(...))`).
    for wood in WOODS:
        wall = f"{wood}_wall_fancy_sign"
        write(
            data / f"bibliocraft/loot_table/blocks/{wall}.json",
            {
                "type": "minecraft:block",
                "pools": [
                    {
                        "condition": {"type": "minecraft:survives_explosion"},
                        "entries": [
                            {"type": "minecraft:item", "name": f"bibliocraft:{wood}_fancy_sign"}
                        ],
                        "rolls": 1,
                    }
                ],
                "random_sequence": f"bibliocraft:blocks/{wall}",
            },
        )

    # The armour stands drop only from the lower half
    # (`DatagenUtil.createFancyArmorStandTable`'s block_state_property
    # condition; its custom_name copy is not carried - notes.md).
    for name in [f"{wood}_fancy_armor_stand" for wood in WOODS] + [
        "iron_fancy_armor_stand"
    ]:
        write(
            data / f"bibliocraft/loot_table/blocks/{name}.json",
            {
                "type": "minecraft:block",
                "pools": [
                    {
                        "condition": {"type": "minecraft:survives_explosion"},
                        "entries": [
                            {
                                "type": "minecraft:item",
                                "name": f"bibliocraft:{name}",
                                "condition": {
                                    "type": "minecraft:block_state_property",
                                    "block": f"bibliocraft:{name}",
                                    "properties": {"half": "lower"},
                                },
                            }
                        ],
                        "rolls": 1,
                    }
                ],
                "random_sequence": f"bibliocraft:blocks/{name}",
            },
        )

    # The seat back drops the type item its state names
    # (`SeatBackBlock`'s loot table: one entry per `type`, each under a
    # block_state_property condition).
    for wood in WOODS:
        for colour in SEAT_COLOURS:
            block = f"{colour}_{wood}_seat_back"
            write(
                data / f"bibliocraft/loot_table/blocks/{block}.json",
                {
                    "type": "minecraft:block",
                    "pools": [
                        {
                            "condition": {"type": "minecraft:survives_explosion"},
                            "entries": [
                                {
                                    "type": "minecraft:item",
                                    "name": f"bibliocraft:{colour}_{wood}_{kind}_seat_back",
                                    "condition": {
                                        "type": "minecraft:block_state_property",
                                        "block": f"bibliocraft:{block}",
                                        "properties": {"type": kind},
                                    },
                                }
                                for kind in SEAT_BACK_TYPES
                            ],
                            "rolls": 1,
                        }
                    ],
                    "random_sequence": f"bibliocraft:blocks/{block}",
                },
            )

    # ------------------------------------------------------------------ tags
    for tag, values in (
        ("bookcases", wood_family_ids("bookcase")),
        ("shelves", wood_family_ids("shelf")),
        ("potion_shelves", wood_family_ids("potion_shelf")),
        ("tool_racks", wood_family_ids("tool_rack")),
        ("fancy_crafters", wood_family_ids("fancy_crafter")),
        ("labels", wood_family_ids("label")),
        ("seats", seat_matrix()),
        ("tables", wood_family_ids("table")),
        ("printing_tables", ["printing_table", "iron_printing_table"]),
    ):
        write(
            data / f"bibliocraft/tags/block/{tag}.json",
            {"values": [f"bibliocraft:{name}" for name in values]},
        )
        write(
            data / f"bibliocraft/tags/item/{tag}.json",
            {"values": [f"bibliocraft:{name}" for name in values]},
        )
    write(
        data / "minecraft/tags/block/mineable/axe.json",
        {
            "values": [
                "#bibliocraft:bookcases",
                "#bibliocraft:display_cases",
                "#bibliocraft:labels",
                "#bibliocraft:potion_shelves",
                "#bibliocraft:tool_racks",
                "#bibliocraft:shelves",
                "#bibliocraft:seats",
                "#bibliocraft:seat_backs",
                "#bibliocraft:tables",
                "#bibliocraft:printing_tables",
                "#bibliocraft:fancy_clocks",
                "#bibliocraft:grandfather_clocks",
                "#bibliocraft:fancy_armor_stands/wood",
                "#bibliocraft:fancy_signs",
                "#bibliocraft:fancy_crafters",
                "bibliocraft:disc_rack",
                "bibliocraft:wall_disc_rack",
            ]
        },
    )
    write(
        data / "minecraft/tags/block/mineable/pickaxe.json",
        {
            "values": [
                "#bibliocraft:fancy_lamps",
                "#bibliocraft:fancy_lanterns",
                "#bibliocraft:typewriters",
                "bibliocraft:cookie_jar",
                "bibliocraft:desk_bell",
                "bibliocraft:dinner_plate",
                "bibliocraft:iron_fancy_armor_stand",
                "bibliocraft:iron_printing_table",
                "bibliocraft:sword_pedestal",
            ]
        },
    )
    # The typewriter's own tags (`BCTags.Blocks/Items.TYPEWRITERS`) and the
    # paper tag its input slot accepts (`BCTags.Items.TYPEWRITER_PAPER`).
    write(
        data / "bibliocraft/tags/block/typewriters.json",
        {"values": [f"bibliocraft:{name}" for name in typewriter_ids()]},
    )
    write(
        data / "bibliocraft/tags/item/typewriters.json",
        {"values": [f"bibliocraft:{name}" for name in typewriter_ids()]},
    )
    write(
        data / "bibliocraft/tags/item/typewriter_paper.json",
        {"values": ["minecraft:paper"]},
    )
    # The seat backs: the block tag over all 192 blocks
    # (`BCTags.Blocks.SEAT_BACKS`) and the item tag nesting the five type tags
    # (`BCTags.Items.SEAT_BACKS` over `SEAT_BACKS_SMALL`/`_RAISED`/`_FLAT`/
    # `_TALL`/`_FANCY`; the block has no item of its own).
    write(
        data / "bibliocraft/tags/block/seat_backs.json",
        {"values": [f"bibliocraft:{name}" for name in seat_back_matrix()]},
    )
    for kind in SEAT_BACK_TYPES:
        write(
            data / f"bibliocraft/tags/item/seat_backs/{kind}.json",
            {
                "values": [
                    f"bibliocraft:{colour}_{wood}_{kind}_seat_back"
                    for wood in WOODS
                    for colour in SEAT_COLOURS
                ]
            },
        )
    write(
        data / "bibliocraft/tags/item/seat_backs.json",
        {"values": [f"#bibliocraft:seat_backs/{kind}" for kind in SEAT_BACK_TYPES]},
    )
    # The fancy lamps' own tag is nested per metal upstream (`fancy_lamps/gold`,
    # `/iron`, `/copper`); copper is not carried, so only the two metals this
    # port has are declared.
    for metal in LAMP_METALS:
        values = [f"bibliocraft:{name}" for name in lamp_names_for(metal)]
        write(
            data / f"bibliocraft/tags/block/fancy_lamps/{metal}.json",
            {"values": values},
        )
        write(
            data / f"bibliocraft/tags/item/fancy_lamps/{metal}.json",
            {"values": values},
        )
    nested = [f"#bibliocraft:fancy_lamps/{metal}" for metal in LAMP_METALS]
    write(data / "bibliocraft/tags/block/fancy_lamps.json", {"values": nested})
    write(data / "bibliocraft/tags/item/fancy_lamps.json", {"values": nested})
    # The fancy lanterns' tag is nested per metal too (`fancy_lanterns/gold`,
    # `/iron`, `/copper`); copper and the soul variants are not carried.
    for metal in LANTERN_METALS:
        values = [f"bibliocraft:{name}" for name in lantern_names_for(metal)]
        write(
            data / f"bibliocraft/tags/block/fancy_lanterns/{metal}.json",
            {"values": values},
        )
        write(
            data / f"bibliocraft/tags/item/fancy_lanterns/{metal}.json",
            {"values": values},
        )
    nested_lanterns = [
        f"#bibliocraft:fancy_lanterns/{metal}" for metal in LANTERN_METALS
    ]
    write(data / "bibliocraft/tags/block/fancy_lanterns.json", {"values": nested_lanterns})
    write(data / "bibliocraft/tags/item/fancy_lanterns.json", {"values": nested_lanterns})
    # The display cases: both forms are blocks, only the floor form is an item
    # (`BCTags.Blocks.DISPLAY_CASES` covers both holders, the item tag one).
    write(
        data / "bibliocraft/tags/block/display_cases.json",
        {
            "values": [
                f"bibliocraft:{name}"
                for name in display_case_matrix() + wall_display_case_matrix()
            ]
        },
    )
    write(
        data / "bibliocraft/tags/item/display_cases.json",
        {"values": [f"bibliocraft:{name}" for name in display_case_matrix()]},
    )
    # The clock family's tags: both block forms in `fancy_clocks` (the wall has
    # no item), and the grandfather in its own block + item tag.
    write(
        data / "bibliocraft/tags/block/fancy_clocks.json",
        {
            "values": [
                f"bibliocraft:{name}"
                for wood in WOODS
                for name in (f"{wood}_fancy_clock", f"{wood}_wall_fancy_clock")
            ]
        },
    )
    write(
        data / "bibliocraft/tags/item/fancy_clocks.json",
        {"values": [f"bibliocraft:{wood}_fancy_clock" for wood in WOODS]},
    )
    write(
        data / "bibliocraft/tags/block/grandfather_clocks.json",
        {"values": [f"bibliocraft:{wood}_grandfather_clock" for wood in WOODS]},
    )
    write(
        data / "bibliocraft/tags/item/grandfather_clocks.json",
        {"values": [f"bibliocraft:{wood}_grandfather_clock" for wood in WOODS]},
    )
    # The fancy signs: both forms are blocks, only the floor form is an item
    # (`BCTags.Blocks.FANCY_SIGNS` covers both holders, the item tag one), in
    # upstream's per-wood order.
    write(
        data / "bibliocraft/tags/block/fancy_signs.json",
        {
            "values": [
                f"bibliocraft:{name}"
                for wood in WOODS
                for name in (f"{wood}_fancy_sign", f"{wood}_wall_fancy_sign")
            ]
        },
    )
    write(
        data / "bibliocraft/tags/item/fancy_signs.json",
        {"values": [f"bibliocraft:{wood}_fancy_sign" for wood in WOODS]},
    )
    # What waxes a fancy sign (`BCTags.Items.FANCY_SIGN_WAX`): the vanilla
    # honeycomb. The jar's tag also lists optional foreign waxes; they are not
    # in the registry, so they are not declared (as the guide books).
    write(
        data / "bibliocraft/tags/item/fancy_sign_wax.json",
        {"values": ["minecraft:honeycomb"]},
    )
    # The fancy armour stands: the wood group and the iron one beneath it
    # (`BCTags.Blocks/Items.FANCY_ARMOR_STANDS_WOOD` and `FANCY_ARMOR_STANDS`).
    for kind in ("block", "item"):
        write(
            data / f"bibliocraft/tags/{kind}/fancy_armor_stands/wood.json",
            {"values": [f"bibliocraft:{wood}_fancy_armor_stand" for wood in WOODS]},
        )
        write(
            data / f"bibliocraft/tags/{kind}/fancy_armor_stands.json",
            {
                "values": [
                    "#bibliocraft:fancy_armor_stands/wood",
                    "bibliocraft:iron_fancy_armor_stand",
                ]
            },
        )
    # What a bookcase keeps (`BCTags.Items.BOOKCASE_BOOKS`: every vanilla
    # bookshelf book, the lectern books, and the mod's own redstone book). The
    # jar's tag also lists optional foreign guide books; they are not in the
    # registry, so they are not declared.
    write(
        data / "bibliocraft/tags/item/bookcase_books.json",
        {
            "values": [
                "#minecraft:bookshelf_books",
                "#minecraft:lectern_books",
                "bibliocraft:redstone_book",
            ]
        },
    )
    write(
        data / "minecraft/tags/item/bookshelf_books.json",
        {"values": ["bibliocraft:redstone_book"]},
    )
    # What a potion shelf keeps (`BCTags.Items.POTION_SHELF_POTIONS`): every
    # vanilla bottle. The jar's tag also lists optional foreign bottles; they
    # are not in the registry, so they are not declared (as the guide books).
    write(
        data / "bibliocraft/tags/item/potion_shelf_potions.json",
        {
            "values": [
                "minecraft:potion",
                "minecraft:splash_potion",
                "minecraft:lingering_potion",
                "minecraft:glass_bottle",
                "minecraft:experience_bottle",
                "minecraft:honey_bottle",
                "minecraft:ominous_bottle",
                "minecraft:dragon_breath",
            ]
        },
    )
    # What a cookie jar keeps (`BCTags.Items.COOKIE_JAR_COOKIES`): the vanilla
    # cookie. The jar's tag also lists optional foreign cookies; they are not in
    # the registry, so they are not declared (as the guide books and bottles).
    write(
        data / "bibliocraft/tags/item/cookie_jar_cookies.json",
        {"values": ["minecraft:cookie"]},
    )
    # What a sword pedestal keeps (`BCTags.Items.SWORD_PEDESTAL_SWORDS`): the
    # jar's tag is vanilla's sword tag, carried as the reference it declares.
    write(
        data / "bibliocraft/tags/item/sword_pedestal_swords.json",
        {"values": ["#minecraft:swords"]},
    )
    # What a disc rack keeps (`BCTags.Items.DISC_RACK_DISCS`): the convention
    # music-disc tag, supplied below because the pack ships no `c` tags, plus an
    # optional foreign disk tag that is not in the registry (not declared).
    write(
        data / "bibliocraft/tags/item/disc_rack_discs.json",
        {"values": ["#c:music_discs"]},
    )
    # The convention tag 26.3 does not ship: every vanilla music disc.
    write(
        data / "c/tags/item/music_discs.json",
        {"values": [f"minecraft:music_disc_{name}" for name in MUSIC_DISCS]},
    )
    # What a tool rack keeps (`BCTags.Items.TOOL_RACK_TOOLS`): the convention
    # tool tag, supplied below because the pack ships no `c` tags.
    write(
        data / "bibliocraft/tags/item/tool_rack_tools.json",
        {"values": ["#c:tools"]},
    )
    # The convention tag 26.3 does not ship: the vanilla tool families (the six
    # tool item tags the prepared game has) plus the one-stack utility tools.
    write(
        data / "c/tags/item/tools.json",
        {
            "values": [
                "#minecraft:axes",
                "#minecraft:hoes",
                "#minecraft:pickaxes",
                "#minecraft:shovels",
                "#minecraft:spears",
                "#minecraft:swords",
                "minecraft:brush",
                "minecraft:flint_and_steel",
                "minecraft:fishing_rod",
                "minecraft:shears",
            ]
        },
    )
    # The fancy crafter recipe's feather and workstation ingredients, in the
    # 26.3 convention-tag form (the pack ships no `c` tags).
    write(data / "c/tags/item/feathers.json", {"values": ["minecraft:feather"]})
    write(
        data / "c/tags/item/player_workstations/crafting_tables.json",
        {"values": ["minecraft:crafting_table"]},
    )
    # The seat recipe's wooden-rod ingredient, and the desk bell's iron and
    # redstone, in the 26.3 convention-tag form (the pack ships no `c` tags).
    write(data / "c/tags/item/rods/wooden.json", {"values": ["minecraft:stick"]})
    write(data / "c/tags/item/ingots/iron.json", {"values": ["minecraft:iron_ingot"]})
    write(data / "c/tags/item/dusts/redstone.json", {"values": ["minecraft:redstone"]})
    # The printing table's binding ingredient (`#c:leathers`).
    write(data / "c/tags/item/leathers.json", {"values": ["minecraft:leather"]})
    # The fancy lamps' metal and glass: the recipes name `#c:ingots/gold`,
    # `#c:nuggets/{gold,iron}`, `#c:glass_blocks` and `#c:glass_blocks/colorless`,
    # and the coloured ones intersect `#c:glass_blocks` with `#c:dyed/<colour>`
    # (the engine parses NeoForge's intersection shape), which is that colour's
    # stained glass.
    write(data / "c/tags/item/ingots/gold.json", {"values": ["minecraft:gold_ingot"]})
    # The clock recipes' copper ingot.
    write(data / "c/tags/item/ingots/copper.json", {"values": ["minecraft:copper_ingot"]})
    # The typewriter recipes' iron block and black dye (`IPI/BDB/CCC`).
    write(
        data / "c/tags/item/storage_blocks/iron.json",
        {"values": ["minecraft:iron_block"]},
    )
    write(data / "c/tags/item/dyes/black.json", {"values": ["minecraft:black_dye"]})
    write(data / "c/tags/item/nuggets/gold.json", {"values": ["minecraft:gold_nugget"]})
    write(data / "c/tags/item/nuggets/iron.json", {"values": ["minecraft:iron_nugget"]})
    write(
        data / "c/tags/item/glass_blocks.json",
        {
            "values": ["minecraft:glass", "minecraft:tinted_glass"]
            + [f"minecraft:{colour}_stained_glass" for colour in SEAT_COLOURS]
        },
    )
    write(
        data / "c/tags/item/glass_blocks/colorless.json",
        {"values": ["minecraft:glass", "minecraft:tinted_glass"]},
    )
    for colour in SEAT_COLOURS:
        write(
            data / f"c/tags/item/dyed/{colour}.json",
            {
                "values": [
                    f"minecraft:{colour}_dye",
                    f"minecraft:{colour}_stained_glass",
                ]
            },
        )
    # The fancy lanterns' glass: their recipes name `#c:glass_panes/colorless`.
    write(
        data / "c/tags/item/glass_panes/colorless.json",
        {"values": ["minecraft:glass_pane"]},
    )

    # ------------------------------------------------------------- storage
    # The two content menus and the one item declaration are 26.3 SDK content:
    # `horizon/menu/` sizes the menu the block's container names, and
    # `horizon/item/` declares a plain item (the redstone book: one per stack,
    # glowing, on vanilla's book item). Every wood type of a family shares the
    # family's block-entity type and menu.
    write(data / "bibliocraft/horizon/menu/bookcase.json", {"slots": 16})
    write(data / "bibliocraft/horizon/menu/shelf.json", {"slots": 4})
    write(data / "bibliocraft/horizon/menu/potion_shelf.json", {"slots": 12})
    write(data / "bibliocraft/horizon/menu/cookie_jar.json", {"slots": 8})
    write(data / "bibliocraft/horizon/menu/disc_rack.json", {"slots": 9})
    write(data / "bibliocraft/horizon/menu/label.json", {"slots": 3})
    write(data / "bibliocraft/horizon/menu/printing_table.json", {"slots": 11})
    write(data / "bibliocraft/horizon/menu/fancy_armor_stand.json", {"slots": 4})
    write(data / "bibliocraft/horizon/menu/tool_rack.json", {"slots": 4})
    # The fancy crafter's menu is a crafting one: the 3 x 3 grid over slots
    # 0-8 and the result at slot 9, which the engine crafts and consumes as a
    # crafting table's does (`MenuCrafting`).
    write(
        data / "bibliocraft/horizon/menu/fancy_crafter.json",
        {"slots": 18, "crafting": {"grid": 0, "size": 3, "result": 9}},
    )
    write(
        data / "bibliocraft/horizon/item/redstone_book.json",
        {
            "template": "minecraft:book",
            "max_stack_size": 1,
            # `RedstoneBookItem.isFoil`: the book always glints.
            "components": {"minecraft:enchantment_glint_override": True},
        },
    )
    # The typewriter page: one per stack (`TypewriterPageItem` `stacksTo(1)`).
    write(
        data / "bibliocraft/horizon/item/typewriter_page.json",
        {"template": "minecraft:paper", "max_stack_size": 1},
    )
    # The clipboard item: `ClipboardItem` is a BlockItem, one per stack
    # (`stacksTo(1)`), so the block declares no item of its own and this one
    # places it. Paper is the template whose components it copies, with the
    # stack size changed.
    write(
        data / "bibliocraft/horizon/item/clipboard.json",
        {
            "template": "minecraft:paper",
            "block": "bibliocraft:clipboard",
            "max_stack_size": 1,
        },
    )
    # The slotted book: `SlottedBookItem` is a plain `Item` with `stacksTo(1)`
    # and `isFoil` always true, carrying its one slot in `minecraft:container`.
    write(
        data / "bibliocraft/horizon/item/slotted_book.json",
        {
            "template": "minecraft:book",
            "max_stack_size": 1,
            "components": {"minecraft:enchantment_glint_override": True},
        },
    )
    write(data / "bibliocraft/horizon/menu/slotted_book.json", {"slots": 1})

    # --------------------------------------------------------- creative tab
    # Upstream's tab order: every bookcase, potion shelf, shelf, table and seat
    # (`BCCreativeTabs`), then the remaining items.
    tab_items = (
        wood_family_ids("bookcase")
        + wood_family_ids("potion_shelf")
        + wood_family_ids("shelf")
        + wood_family_ids("label")
        + wood_family_ids("table")
        + wood_family_ids("tool_rack")
        + seat_matrix()
        + seat_back_type_items()
        + lamp_matrix()
        + lantern_matrix()
        + display_case_matrix()
        + wood_family_ids("fancy_clock")
        + wood_family_ids("grandfather_clock")
        + wood_family_ids("fancy_armor_stand")
        + wood_family_ids("fancy_sign")
        + wood_family_ids("fancy_crafter")
        + typewriter_ids()
        + [
            "clipboard",
            "cookie_jar",
            "desk_bell",
            "dinner_plate",
            "disc_rack",
            "iron_fancy_armor_stand",
            "iron_printing_table",
            "printing_table",
            "sword_pedestal",
            "redstone_book",
            "slotted_book",
            "typewriter_page",
        ]
    )
    write(
        data / "bibliocraft/horizon/creative_tab/bibliocraft.json",
        {
            "title": "Bibliocraft",
            "icon": "bibliocraft:oak_bookcase",
            "items": [f"bibliocraft:{name}" for name in tab_items],
        },
    )

    # The manifest is NOT generated: since 0.2.0 the root `horizon-mod.toml` is
    # the package's only identity (id, version, api, capabilities and the exact
    # `[native]` pins), and a generator that rewrote it would drop the pins.
    # This tool owns `assets/` and `data/` only.


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--upstream",
        type=Path,
        default=Path(__file__).resolve().parents[2]
        / "_shared/upstream/bibliocraft",
    )
    parser.add_argument(
        # The package root: since the SDK migration (0.2.0) the carried content
        # lives at the root of the flat `.hmod` (`assets/` + `data/`), beside
        # `src/` and the one root `horizon-mod.toml`. There is no `content/` any
        # more — the retired tree is evidence under `_shared/evidence/bibliocraft/`.
        "--out",
        type=Path,
        default=Path(__file__).resolve().parents[1],
    )
    parser.add_argument(
        "--check",
        action="store_true",
        help="regenerate into a scratch tree and fail if assets/ or data/ differ",
    )
    args = parser.parse_args()
    upstream = args.upstream.resolve()
    out = args.out.resolve()
    if not (upstream / "gradle.properties").exists():
        raise SystemExit(f"no upstream checkout at {upstream}")
    if args.check:
        raise SystemExit(check_tree(upstream, out))
    generate(upstream, out)


if __name__ == "__main__":
    main()
