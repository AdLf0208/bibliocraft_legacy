#!/usr/bin/env bash
# In-game check for the Bibliocraft Legacy slice 1 (four plain furniture
# blocks: oak bookcase, oak shelf, black oak seat, desk bell) — SDK package,
# mod API 0.2.
#
# NEEDS A LAUNCHER-BUILT GAME. The retired `.hnmod` was compiled into a game by
# the staging tools and its content was loaded with `--dev-mod content/`; the
# flat SDK package is built by the launcher instead:
#
#   horizon-launcher native-build ports/bibliocraft --instance <instance> --trust-native-code
#   GAME=<instance>/horizon-client tools/e2e.sh
#
# The package carries its own content (`assets/` + `data/` are inside
# `bibliocraft.hmod`), so there is no `--dev-mod` leg and no embedded-content leg
# any more. `CONTROL_GAME=` optionally names the same build WITHOUT the mod: the
# run then checks that every Bibliocraft id is unknown there, so the default
# leg's blocks and items cannot come from a vanilla world. Without it the
# control is skipped and `SELFTEST=1` stays the fail-capable proof.
#
# Default run (creative launch, then survival for drops/crafting; The End):
#   1. all 30 declared states bind: bookcase and shelf 8 each (facing x
#      waterlogged), seat 12 (axis x occupied x waterlogged), desk bell 2
#      (waterlogged);
#   2. each block item places, and the bookcase's four placements read back
#      the player-facing `facing` (south/north/east/west);
#   3. breaking each block in survival drops itself; a vanilla white glazed terracotta
#      (the template) drops itself and never a Bibliocraft item;
#   4. the four shaped recipes craft in a crafting table, and the stick
#      control leaves the result empty;
#   5. the block tags (`bibliocraft:bookcases`/`shelves`/`seats`,
#      `minecraft:mineable/axe`, `minecraft:mineable/pickaxe`) contain them;
#   6. every item is give-able, and the package's creative tab declares all five;
#   7. slice 2, the storage furniture:
#      a. the bookcase opens a 16-slot menu (`ctl screen` lists slots 300-315);
#      b. a plain book goes into slot 5 and answers no comparator, a redstone
#         book in slot 3 answers 3 through a comparator onto a wire, and the
#         same book moved to slot 1 answers 0 (the book's own scale);
#      c. the bookcase hands back a stone put into a slot, while the shelf
#         (4 slots) keeps it;
#      d. a hopper above fills the bookcase and a hopper below empties it into
#         a chest;
#      e. a broken bookcase spills its books as a container's do (the engine's
#         `Containers.dropContents`), drops itself, and the item placed again
#         is empty;
#      f. the bookcase's enchanting-table bonus is 0.125 per filled slot: an
#         empty bookcase counts 0 (asserted); the filled and vanilla readings
#         are echoed as observations — at this pin a real launch counts 0 for
#         both (see notes, slice 3), so the filled count is blocked engine-side;
#      g. the desk bell rings on an empty-hand click and on a neighbour change
#         while its support is powered, counted at the game's
#         PlayLevelSoundEvent and read back through /bibliocraft bell, with a
#         stone click as the differential;
#      i. the table connects type/facing from its table neighbours (none,
#         one, curve, straight read back), its collision differs by type
#         (item rests on the lone post, falls through a straight run), and
#         its two slots spill on break;
#      k. the seat colour matrix: a red spruce seat places with occupied=false
#         and waterlogged=false, is in #bibliocraft:seats (whose delivered
#         package tag counts 192 = 12 woods x 16 colours) while stone is not,
#         and a seat in a wood type that does not exist is refused;
#      l. the fancy lamps: a red gold lamp places standing (type from the
#         clicked face, facing from the player), its cell reads block light 15
#         (glowstone 15, a gold block 0), a redstone block beside it darkens it
#         (light 0) and removing it relights it; hanging and wall placements read
#         their type back; 26 declared states bind; the delivered tag counts
#         17 gold + 17 iron; the uncarried copper lamp is refused;
#      m. the fancy lanterns: a red gold lantern places standing (type from the
#         clicked face, facing from the player), its cell reads block light 15,
#         a redstone block beside it changes nothing (the lantern has no
#         redstone rule, unlike the lamp), an empty-hand click extinguishes it
#         (light 0) and a firestarter relights it (light 15); hanging and wall
#         placements read their type back; 26 declared states bind; the
#         delivered tag counts 17 gold + 17 iron; the uncarried copper lantern
#         is refused;
#      n. the display cases: the floor case opens on the first click, swaps its
#         one item with the hand on the next (put in, then take back), closes
#         when empty, and places facing the player; the wall form (no item of
#         its own) is placed by a side click and swaps only from its facing
#         side; a vanilla barrel is the differential (a 27-slot menu, no slot
#         swap); 16 states bind per form; the delivered tags count 384 blocks
#         + 192 items; a wood type that does not exist is refused; the broken
#         wall case drops the floor item;
#      o. the potion shelves: a 12-slot potion-only shelf whose menu opens by a
#         click; a cell click swaps the hand with THAT cell's slot, so a second
#         potion lands in its clicked cell and not in the first slot; a stone
#         is refused (the tick hands it back and a stone cell click opens the
#         menu); a shift-clicked stack leaves one item in the slot; a vanilla
#         barrel is the differential (a 27-slot menu, no cell swap); 8 states
#         bind; the delivered tags count 12 blocks + 12 items, 8 potion kinds;
#      p. the cookie jar: an 8-slot cookie-only jar whose click opens its menu;
#         a cookie stored through it reads back, a shift-clicked stack clamps
#         to one, a stone is refused by the tick; the block reads open=true
#         with a comparator answer of 15 while the menu is open, and
#         open=false with 0 after it closes; 4 states bind; the delivered
#         cookie tag counts 1; a broken jar spills its cookies and drops
#         itself; a vanilla barrel is the differential;
#      q. the disc racks: a 9-slot disc-only rack whose menu opens by a click;
#         a disc stored through it reads back, a shift-clicked stack clamps
#         to one, a stone is refused by the tick; a hit-point click lands in
#         THAT slot; the wall form (no item of its own) is placed by a side
#         click, opens 9 slots from its facing side and drops the floor item
#         when broken; 8 states bind per form; the delivered tags count 1
#         reference over 22 music discs; a vanilla jukebox is the
#         differential (no menu, the disc in its record slot); a broken rack
#         spills its discs and drops itself;
#      r. the dinner plate: a one-slot plate whose `progress` state (0..3) a
#         food click fills, further clicks bite, and the third bite eats (the
#         player fed, the slot empty); a non-food click is refused; 8 states
#         bind; the pickaxe tag is live; a broken plate drops itself and its
#         stored food; a vanilla composter is the differential (its `level`
#         is a compost fill, never a bite counter);
#      s. the sword pedestal: a one-slot sword-only pedestal whose click swaps
#         the hand with its slot (a diamond sword stored and read back, the
#         empty hand taking it back, a stone refused), 8 states bind, a vanilla
#         barrel is the differential, and a broken pedestal drops itself and
#         its stored sword;
#      t. the clocks: the fancy clock reads the day time (the block entity's own
#         time field through /bibliocraft clock) and its hands follow it, a
#         12:00 trigger chimes and pulses the comparator, the wall form places
#         from a side click with the same item, the grandfather clock places
#         both halves (the upper carries the clock) and drops itself when the
#         lower breaks, 24 states bind (and a hand-set powered clears), and the
#         delivered tags count 24 + 12;
#      y. the clipboard: its item's content (title, line, checkbox, pages) is
#         edited through /bibliocraft clipboard held (the client screen is the
#         replacement's), a line outside the nine is refused, placing copies it
#         into the block entity (read back from the block and its saved data),
#         a click opens no menu (it is no container) while a barrel click does,
#         it stays when its support is removed (no survival rule), the break
#         gives it back on the dropped item and the pickup reads it again,
#         8 states bind, and an empty hand is refused;
#      u. the typewriter: paper in by click, fourteen typed lines complete the
#         page item in the output slot (one paper consumed, the page and paper
#         state reset, read back through /bibliocraft typewriter), the empty
#         hand takes it, and one written page plus three paper stacks clones it
#         three times carrying its text, while a vanilla lectern holds a written
#         book but copies nothing; 8 paper stages and 4 facing states bind; the
#         delivered tag counts 17;
#      v. the printing table: a written typewriter page in the 3 x 3 grid and
#         leather on the right input bind over 200 ticks into a written book
#         in the result slot (both inputs consumed, the book taken); plain
#         paper matches nothing; a vanilla lectern refuses the same page;
#         8 states bind per block and the delivered tag counts 2;
#      w. the labels: a sneak click opens the label's 3-slot menu and a written
#         book goes into a slot; a plain click is forwarded to the chest behind
#         the label (its 27-slot menu opens) while the same click over stone
#         opens nothing; a stored glowstone lights the label's cell 15 and
#         taking it out darkens it; 8 states bind; the delivered tags count
#         12 blocks + 12 items; a label whose support is removed goes with it;
#      x. the fancy armour stands: a two-block stand places both halves
#         (half=lower/upper), its 4-slot equipment menu stores a diamond
#         helmet in the head slot and takes it back, the slot filter hands a
#         chestplate back out of the head slot, a hand click swaps leggings
#         into the legs slot, the iron stand is its own block, a broken lower
#         half removes both halves and drops the stand exactly once, and 16
#         states bind;
#   8. unknown ids are refused by give and setblock.
#
# COUNTERFACTUAL=1 repeats the vanilla-white-glazed-terracotta differential, proves
# the port's `waterlogged` state is not a vanilla state (setblock with
# `waterlogged=true` on white_glazed_terracotta fails), and runs the storage
# phase against a vanilla barrel instead of the bookcase: 27 slots, not 16, and
# the barrel takes the stone a bookcase refuses.
# SELFTEST=1 ends the default leg with an assertion that the vanilla control cell
# is a Bibliocraft block, which is impossible: it MUST fail (exit 1), proving the
# drop/differential assertions are not vacuous. It replaces the 0.1.0 NEGATIVE=1
# knob (the same false expectation, read from the world instead of a break reply).
#
# The 0.1.0 runs in ../_shared/evidence/bibliocraft/ (e2e*.log, 2026-11-05/06) are
# historical: they drive the retired `.hnmod` + `--dev-mod content/` path, which no
# longer exists in the SDK package.
set -Eeuo pipefail

# Port root derived from this script's own location (tools/ sits directly under
# it, locally and in the hosted author repo alike), so no campaign path is
# baked in; CLONE (campaign root) is only the local default for PIN_BIN below.
PORT_DIR=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
CLONE=${CLONE:-$(cd "$PORT_DIR/../.." && pwd)}
PORT=${PORT:-$PORT_DIR}
# A launcher-built game carries the mod; the control client must come from a
# build of the same game version (the SDK pin's own ctl works, `CTL=` overrides).
PIN_BIN=$CLONE/ports/_shared/bin/horizon-ee172b7
CTL=${CTL:-$PIN_BIN/horizon-ctl}
GAME=${GAME:-}
CONTROL_GAME=${CONTROL_GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
SOCK=${SOCK:-/tmp/opencode/bibliocraft-e2e.sock}
COUNTERFACTUAL=${COUNTERFACTUAL:-0}
SELFTEST=${SELFTEST:-0}
KEEP=${KEEP:-0}
EVIDENCE=$CLONE/ports/_shared/evidence/bibliocraft

[ -x "$CTL" ] || { echo "missing horizon-ctl: $CTL (set CTL= to the launcher build's)" >&2; exit 1; }
[ -n "$GAME" ] || {
    echo "GAME is required: the SDK package is built into a game by the launcher," >&2
    echo "  horizon-launcher native-build ports/bibliocraft --instance <i> --trust-native-code" >&2
    exit 1
}
[ -x "$GAME" ] || { echo "missing horizon-client: $GAME" >&2; exit 1; }
[ -d "$RES/assets" ] || { echo "missing prepared resources: $RES" >&2; exit 1; }
[ -f "$PORT/bibliocraft.hmod" ] || { echo "missing package: $PORT/bibliocraft.hmod" >&2; exit 1; }

SCRATCH=$(mktemp -d /tmp/opencode/bibliocraft-home.XXXXXX)
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")"
rm -f "$SOCK"
cd "$SCRATCH"

ctl() { "$CTL" --socket "$SOCK" "$@"; }
fail() { ctl logs --lines 40 >&2 || true; echo "FAIL: $*" >&2; exit 1; }
say() { echo "+ $*"; }
count_item() { ctl inventory | jq -r --arg i "$1" '.counts[$i] // 0'; }
block_state() { ctl block "$1" "$2" "$3" | jq -r '.block // "unknown"'; }
full_state() { ctl block "$1" "$2" "$3" | jq -r '.state // "unknown"'; }
prop() { echo "$1" | grep -o "$2=[a-z]*" | head -1 | cut -d= -f2 || true; }
assert_prop() {
    local state=$1 key=$2 want=$3 got
    got=$(prop "$state" "$key")
    [ "$got" = "$want" ] || fail "$state: $key is '$got', expected '$want'"
}
# The same for a numeric property value (`progress=2`, `level=0`): `prop` above
# matches letters only.
num_prop() { echo "$1" | grep -o "$2=[0-9]*" | head -1 | cut -d= -f2 || true; }
assert_num_prop() {
    local state=$1 key=$2 want=$3 got
    got=$(num_prop "$state" "$key")
    [ "$got" = "$want" ] || fail "$state: $key is '$got', expected '$want'"
}
end() { ctl command "execute in minecraft:the_end run $1"; }
# The open menu's own container slots (300+), and the item in one of them.
container_slots() { ctl screen | jq '[.slots[] | select(.slot >= 300)] | length'; }
container_item() { ctl screen | jq -r --arg s "$1" '[.slots[] | select(.slot == ($s | tonumber))][0].item // ""'; }
# The first inventory slot (hotbar + main, below 100) holding `item`.
slot_with() { ctl screen | jq -r --arg i "$1" '[.slots[] | select(.item == $i and .slot < 100)][0].slot // ""'; }
# A redstone wire's strength (`power` in its block state).
wire_power() { ctl block "$1" "$2" "$3" | jq -r '.state // ""' | sed -n 's/.*power=\([0-9][0-9]*\).*/\1/p'; }

cleanup() {
    local status=$?
    ctl quit >/dev/null 2>&1 || true
    sleep 1
    if [ "$KEEP" = 1 ]; then
        echo "kept scratch: $SCRATCH" >&2
    else
        rm -rf "$SCRATCH" 2>/dev/null || true
    fi
    echo "EXIT:$status"
}
trap cleanup EXIT

# ------------------------------------------------------- the control leg
# The same build WITHOUT this package: every Bibliocraft id must be unknown, so
# the default leg's blocks cannot be vanilla content under another name.
if [ -n "$CONTROL_GAME" ]; then
    say "control leg: the same build without the package knows no Bibliocraft id"
    [ -x "$CONTROL_GAME" ] || fail "missing CONTROL_GAME: $CONTROL_GAME"
    rm -f "$SOCK"
    "$CTL" --socket "$SOCK" launch \
        --game "$CONTROL_GAME" --world BibliocraftControl --seed 20261105 --creative \
        --offscreen --wait --game-dir "$SCRATCH/game" --resources "$RES" >/dev/null
    ctl wait-ready 180
    if ctl give bibliocraft:oak_bookcase 1 >/dev/null 2>&1; then
        fail "the unmodded game accepted bibliocraft:oak_bookcase"
    fi
    # A cell far above the control world's terrain, which is air there. (The
    # first version probed 40 80 20 and read a hillside, failing on the world
    # rather than on the package — y=200 is air in every Overworld.)
    [ "$(block_state 40 200 20)" = "minecraft:air" ] \
        || fail "the control cell 40 200 20 is not air before the probe"
    ctl setblock 40 200 20 bibliocraft:oak_bookcase >/dev/null 2>&1 || true
    [ "$(block_state 40 200 20)" = "minecraft:air" ] || fail "the unmodded game placed a Bibliocraft block"
    echo "control: give and setblock refuse every Bibliocraft id"
    ctl quit >/dev/null 2>&1 || true
    sleep 1
    rm -f "$SOCK"
fi

say "launch (offscreen renderer, creative, the launcher-built game carries the package)"
"$CTL" --socket "$SOCK" launch \
    --game "$GAME" --world BibliocraftE2E --seed 20261105 --creative --offscreen --wait \
    --game-dir "$SCRATCH/game" --resources "$RES"
ctl wait-ready 180

say "The End platform at y=79 and an empty box above it"
end "forceload add -2 -2 32 24"
ctl wait 20
end "tp @s 0.5 80 2.5"
ctl wait 40
end "fill -2 79 -2 32 79 24 minecraft:stone"
end "fill -2 80 -2 32 88 24 minecraft:air"
end "kill @e[type=minecraft:item]"
end "kill @e[type=minecraft:ender_dragon]"
end "kill @e[type=minecraft:end_crystal]"
end "difficulty peaceful"
end "tp @s 0.5 80 2.5"
ctl wait 10
ctl close >/dev/null 2>&1 || true
ctl wait 3

# ---------------------------------------------------------------- state bind
say "all 30 declared states bind"
state_case() { # x z block props
    ctl setblock "$1" 80 "$2" "$3[$4]" >/dev/null || fail "setblock $3[$4] failed"
}
idx=0
for facing in north east south west; do
    for wl in false true; do
        state_case 0 "$idx" bibliocraft:oak_bookcase "facing=$facing,waterlogged=$wl"
        state_case 1 "$idx" bibliocraft:oak_shelf "facing=$facing,waterlogged=$wl"
        idx=$((idx + 1))
    done
done
idx=0
for axis in x y z; do
    for occupied in false true; do
        for wl in false true; do
            state_case 2 "$idx" bibliocraft:black_oak_seat "axis=$axis,occupied=$occupied,waterlogged=$wl"
            idx=$((idx + 1))
        done
    done
done
state_case 3 0 bibliocraft:desk_bell "waterlogged=false"
state_case 3 1 bibliocraft:desk_bell "waterlogged=true"
ctl wait 5

idx=0
for facing in north east south west; do
    for wl in false true; do
        assert_prop "$(full_state 0 80 "$idx")" facing "$facing"
        assert_prop "$(full_state 0 80 "$idx")" waterlogged "$wl"
        assert_prop "$(full_state 1 80 "$idx")" facing "$facing"
        assert_prop "$(full_state 1 80 "$idx")" waterlogged "$wl"
        idx=$((idx + 1))
    done
done
idx=0
for axis in x y z; do
    for occupied in false true; do
        for wl in false true; do
            assert_prop "$(full_state 2 80 "$idx")" axis "$axis"
            assert_prop "$(full_state 2 80 "$idx")" occupied "$occupied"
            assert_prop "$(full_state 2 80 "$idx")" waterlogged "$wl"
            idx=$((idx + 1))
        done
    done
done
assert_prop "$(full_state 3 80 0)" waterlogged false
assert_prop "$(full_state 3 80 1)" waterlogged true
echo "30/30 states bound: 8 bookcase + 8 shelf + 12 seat + 2 desk bell"

# ---------------------------------------------------------------- placement
say "bookcase places facing the player from all four sides"
place_case() { # target_x target_z player_x player_z yaw expected_facing
    ctl command "tp @s $3 80 $4 $5 30" >/dev/null
    ctl wait 4
    ctl give bibliocraft:oak_bookcase 1 >/dev/null || fail "cannot give oak bookcase"
    ctl wait 2
    reply=$(ctl place "$1" 80 "$2" --item bibliocraft:oak_bookcase 2>&1) || { echo "place reply: $reply"; fail "cannot place bookcase at $1,80,$2"; }
    ctl wait 3
    [ "$(block_state "$1" 80 "$2")" = "bibliocraft:oak_bookcase" ] || fail "bookcase not at $1,80,$2"
    assert_prop "$(full_state "$1" 80 "$2")" facing "$6"
    echo "bookcase $1,80,$2 facing=$6"
}
place_case 10 10 10.5 12.5 180 south
place_case 13 10 13.5 7.5 0 north
place_case 16 10 18.5 10.5 90 east
place_case 19 10 16.5 10.5 270 west

say "shelf, seat and desk bell place"
ctl command "tp @s 22.5 80 12.5 180 30" >/dev/null
ctl wait 3
ctl give bibliocraft:oak_shelf 1 >/dev/null || fail "cannot give oak shelf"
ctl wait 2
reply=$(ctl place 22 80 10 --item bibliocraft:oak_shelf 2>&1) || { echo "place reply: $reply"; fail "cannot place shelf"; }
ctl wait 3
[ "$(block_state 22 80 10)" = "bibliocraft:oak_shelf" ] || fail "shelf not placed"
assert_prop "$(full_state 22 80 10)" facing south

ctl command "tp @s 24.5 80 12.5 180 30" >/dev/null
ctl wait 3
ctl give bibliocraft:black_oak_seat 1 >/dev/null || fail "cannot give seat"
ctl wait 2
reply=$(ctl place 24 80 10 --item bibliocraft:black_oak_seat 2>&1) || { echo "place reply: $reply"; fail "cannot place seat"; }
ctl wait 3
[ "$(block_state 24 80 10)" = "bibliocraft:black_oak_seat" ] || fail "seat not placed"

ctl command "tp @s 25.5 80 12.5 180 30" >/dev/null
ctl wait 3
ctl give bibliocraft:desk_bell 1 >/dev/null || fail "cannot give desk bell"
ctl wait 2
reply=$(ctl place 25 80 10 --item bibliocraft:desk_bell 2>&1) || { echo "place reply: $reply"; fail "cannot place desk bell"; }
ctl wait 3
[ "$(block_state 25 80 10)" = "bibliocraft:desk_bell" ] || fail "desk bell not placed"
echo "shelf/seat/desk bell placed"

# ------------------------------------------------------------------- drops
say "survival drops: each block drops itself"
ctl command "gamemode survival @s" >/dev/null
ctl wait 20
[ "$(ctl state | jq -r '.gamemode')" = "survival" ] || fail "the client is not in survival"
ctl command "clear @s" >/dev/null
ctl give minecraft:iron_axe 1 >/dev/null
ctl give minecraft:diamond_pickaxe 1 >/dev/null
ctl wait 3
drop_case() { # x z item tool
    ctl command "tp @s $1.5 80 12.5" >/dev/null
    ctl wait 3
    ctl select "$4" >/dev/null || fail "cannot select $4"
    ctl wait 2
    ctl look-at-block "$1" 80 "$2" >/dev/null || true
    broken=$(ctl break "$1" 80 "$2") || { echo "break reply: $broken"; fail "cannot break $3"; }
    echo "$broken" | jq -c '{block,block_before,drops}'
    [ "$(echo "$broken" | jq -r '.block')" = "minecraft:air" ] || fail "$3 did not break"
    got=$(echo "$broken" | jq -r --arg i "bibliocraft:$3" '.drops[$i] // 0')
    [ "$got" -ge 1 ] || fail "$3 dropped $got of itself"
}
drop_case 10 10 oak_bookcase minecraft:iron_axe
drop_case 22 10 oak_shelf minecraft:iron_axe
drop_case 24 10 black_oak_seat minecraft:iron_axe
drop_case 25 10 desk_bell minecraft:diamond_pickaxe

say "vanilla white glazed terracotta control drops itself and no Bibliocraft item"
ctl command "tp @s 28.5 80 12.5" >/dev/null
ctl wait 3
ctl select minecraft:diamond_pickaxe >/dev/null
ctl wait 2
ctl command "setblock 28 80 10 minecraft:white_glazed_terracotta" >/dev/null || fail "cannot set the vanilla control"
ctl wait 3
ctl look-at-block 28 80 10 >/dev/null || true
broken=$(ctl break 28 80 10) || { echo "break reply: $broken"; fail "cannot break the vanilla control"; }
echo "$broken" | jq -c '{block,block_before,drops}'
[ "$(echo "$broken" | jq -r '.block')" = "minecraft:air" ] || fail "vanilla white glazed terracotta did not break"
vanilla=$(echo "$broken" | jq -r '.drops["minecraft:white_glazed_terracotta"] // 0')
[ "$vanilla" -ge 1 ] || fail "vanilla white glazed terracotta dropped $vanilla of itself"
for item in oak_bookcase oak_shelf black_oak_seat desk_bell; do
    got=$(echo "$broken" | jq -r --arg i "bibliocraft:$item" '.drops[$i] // 0')
    [ "$got" -eq 0 ] || fail "vanilla white glazed terracotta dropped $got bibliocraft:$item"
done
echo "vanilla white glazed terracotta: self only, no Bibliocraft item"

# ----------------------------------------------------------------- recipes
say "the four shaped recipes craft in a crafting table"
ctl command "gamemode creative @s" >/dev/null
ctl wait 10
ctl command "clear @s" >/dev/null
end "setblock 30 80 10 minecraft:crafting_table"
ctl command "tp @s 30.5 80 11.5" >/dev/null
ctl wait 5
python3 "$PORT/tools/craft_check.py" "$SOCK" "$CTL" 30 80 10 || fail "the recipe check failed"
ctl close >/dev/null 2>&1 || true
ctl wait 3

# -------------------------------------------------------------------- tags
say "the blocks carry their 26.3 tags"
ctl setblock 0 80 20 bibliocraft:oak_bookcase >/dev/null
ctl setblock 1 80 20 bibliocraft:oak_shelf >/dev/null
ctl setblock 2 80 20 bibliocraft:black_oak_seat >/dev/null
ctl setblock 3 80 20 bibliocraft:desk_bell >/dev/null
ctl wait 3
ctl command "execute in minecraft:the_end if block 0 80 20 #bibliocraft:bookcases run say TAG_BOOKCASE" >/dev/null
ctl command "execute in minecraft:the_end if block 1 80 20 #bibliocraft:shelves run say TAG_SHELF" >/dev/null
ctl command "execute in minecraft:the_end if block 2 80 20 #bibliocraft:seats run say TAG_SEAT" >/dev/null
ctl command "execute in minecraft:the_end if block 0 80 20 #minecraft:mineable/axe run say TAG_BOOKCASE_AXE" >/dev/null
ctl command "execute in minecraft:the_end if block 1 80 20 #minecraft:mineable/axe run say TAG_SHELF_AXE" >/dev/null
ctl command "execute in minecraft:the_end if block 2 80 20 #minecraft:mineable/axe run say TAG_SEAT_AXE" >/dev/null
ctl command "execute in minecraft:the_end if block 3 80 20 #minecraft:mineable/pickaxe run say TAG_BELL_PICKAXE" >/dev/null
ctl wait 3
messages=$(ctl messages 60 | jq -r '.chat[]')
for tag in TAG_BOOKCASE TAG_SHELF TAG_SEAT TAG_BOOKCASE_AXE TAG_SHELF_AXE TAG_SEAT_AXE TAG_BELL_PICKAXE; do
    grep -q "$tag" <<< "$messages" || fail "missing tag message $tag"
done
echo "tags: bookcases/shelves/seats + mineable/axe + mineable/pickaxe"

# ---------------------------------------------------------------- item side
say "all nine items are give-able and the creative tab lists them"
ctl command "clear @s" >/dev/null
for item in oak_bookcase oak_shelf black_oak_seat desk_bell redstone_book cookie_jar dinner_plate disc_rack sword_pedestal; do
    ctl give "bibliocraft:$item" 1 >/dev/null || fail "give bibliocraft:$item failed"
done
ctl wait 5
for item in oak_bookcase oak_shelf black_oak_seat desk_bell redstone_book cookie_jar dinner_plate disc_rack sword_pedestal; do
    [ "$(count_item "bibliocraft:$item")" -ge 1 ] || fail "bibliocraft:$item is missing"
done
# The creative tab is a content declaration inside the delivered package: a
# native package's merged content is baked into the package at build time, so
# there is no `--dev-mod` cache for it (the 0.1.0 assertion read one). The tab
# is checked where it is declared, and the items themselves are given above in
# the running game.
TAB=$(unzip -p "$PORT/bibliocraft.hmod" data/bibliocraft/horizon/creative_tab/bibliocraft.json) \
    || fail "the delivered package has no creative_tab declaration"
echo "creative tab (package data): $(echo "$TAB" | jq -c .)"
for item in oak_bookcase oak_shelf black_oak_seat desk_bell redstone_book cookie_jar dinner_plate disc_rack sword_pedestal; do
    grep -q "\"bibliocraft:$item\"" <<< "$TAB" || fail "creative tab misses bibliocraft:$item"
done
echo "9/9 items give-able in game; the package's creative tab declares 9"


# ------------------------------------------------- storage (slice 2)
# The bookcase is a 16-slot, book-only block entity with a content menu, a
# comparator answer and contents that survive a break; the shelf is a plain
# 4-slot one. Everything below is read back through the game (the menu, the
# comparator's wire, the hopper's chest), never through the port's own code.
open_menu() { # x y z face
    ctl close >/dev/null 2>&1 || true
    ctl wait 3
    ctl interact "$1" "$2" "$3" "$4" >/dev/null || fail "the click on $1,$2,$3 failed"
    ctl wait-for screen container --timeout 10 >/dev/null 2>&1 \
        || fail "no container menu opened at $1,$2,$3 (screen=$(ctl state | jq -r '.screen // ""'))"
    ctl wait 3
}
# Put `item` into container slot `to`: pick the stack up from the inventory,
# right-click one into the slot, put the rest back where it came from.
put_one() { # item to
    local from
    from=$(slot_with "$1")
    [ -n "$from" ] || fail "no $1 in the inventory to put in slot $2"
    ctl click-slot "$from" >/dev/null || fail "cannot pick up $1"
    ctl wait 2
    ctl click-slot "$2" right >/dev/null || fail "cannot put $1 in slot $2"
    ctl wait 2
    ctl click-slot "$from" >/dev/null || fail "cannot put the rest of $1 back"
    ctl wait 3
}
# Take container slot `from` and put it in the first free inventory slot.
take_one() { # from
    local free
    free=$(ctl screen | jq -r '[.slots[] | select(.slot >= 9 and .slot < 36) | select(.item == null)][0].slot // ""')
    [ -n "$free" ] || fail "no free inventory slot to put the taken stack in"
    ctl click-slot "$1" >/dev/null || fail "cannot take from slot $1"
    ctl wait 2
    ctl click-slot "$free" >/dev/null || fail "cannot put the taken stack in $free"
    ctl wait 3
}

AX=8
AZ=16
ctl setblock $AX 80 $AZ bibliocraft:oak_bookcase >/dev/null || fail "cannot set the bookcase"
ctl wait 5
ctl command "tp @s $AX.5 80 $((AZ + 2)).5 180 20" >/dev/null
ctl wait 6

if [ "$COUNTERFACTUAL" = 1 ]; then
    say "counterfactual: a vanilla barrel opens a 27-slot menu and takes the stone a bookcase refuses"
    ctl setblock $AX 80 $AZ minecraft:barrel >/dev/null || fail "cannot set the barrel"
    ctl wait 5
    open_menu $AX 80 $AZ south
    slots=$(container_slots)
    echo "vanilla barrel menu slots: $slots"
    [ "$slots" = 27 ] || fail "the vanilla barrel menu shows $slots slots, expected 27"
    ctl command "clear @s" >/dev/null
    ctl give minecraft:stone 1 >/dev/null
    ctl wait 4
    put_one minecraft:stone 300
    [ "$(container_item 300)" = "minecraft:stone" ] \
        || fail "the vanilla barrel did not keep the stone the bookcase refuses"
    ctl close >/dev/null 2>&1 || true
    ctl wait 3
    echo "COUNTERFACTUAL PASS: a barrel is a 27-slot chest that takes stone; the bookcase's 16 slots and its book filter are its own code"
else
    say "the bookcase opens a 16-slot menu"
    open_menu $AX 80 $AZ south
    slots=$(container_slots)
    echo "bookcase menu slots: $slots"
    [ "$slots" = 16 ] || fail "the bookcase menu shows $slots slots, expected 16 (upstream BookcaseBlockEntity: SLOTS = 16)"

    say "a book goes into the bookcase through its menu"
    ctl close >/dev/null 2>&1 || true
    ctl wait 3
    ctl command "clear @s" >/dev/null
    ctl give minecraft:book 3 >/dev/null || fail "cannot give books"
    ctl give bibliocraft:redstone_book 1 >/dev/null || fail "cannot give a redstone book"
    ctl wait 4
    open_menu $AX 80 $AZ south
    put_one minecraft:book 305
    [ "$(container_item 305)" = "minecraft:book" ] || fail "slot 305 holds '$(container_item 305)', expected a book"
    echo "slot 5 (300+5) holds a plain book"

    # ------------------------------------------------------------ comparator
    say "a plain book answers no comparator; a redstone book answers its slot index"
    ctl close >/dev/null 2>&1 || true
    ctl wait 3
    # The comparator at X+1 faces west, so it reads the bookcase at X and drives
    # the wire at X+2 (`diode_input_signal` reads `pos + facing`).
    ctl setblock $((AX + 1)) 80 $AZ "minecraft:comparator[facing=west]" >/dev/null \
        || fail "cannot place the comparator"
    ctl setblock $((AX + 2)) 80 $AZ minecraft:redstone_wire >/dev/null || fail "cannot place the wire"
    ctl wait 20
    power=$(wire_power $((AX + 2)) 80 $AZ)
    echo "wire power with a plain book in slot 5: ${power:-none}"
    [ "$power" = 0 ] || fail "a plain book answered ${power}, expected 0 (only a redstone book does)"

    open_menu $AX 80 $AZ south
    put_one bibliocraft:redstone_book 303
    [ "$(container_item 303)" = "bibliocraft:redstone_book" ] \
        || fail "slot 303 holds '$(container_item 303)', expected the redstone book"
    ctl close >/dev/null 2>&1 || true
    ctl wait 20
    power=$(wire_power $((AX + 2)) 80 $AZ)
    echo "wire power with a redstone book in slot 3: ${power:-none}"
    [ "$power" = 3 ] || fail "a redstone book in slot 4 (index 3) answered ${power}, expected 3"

    # The book's own text: slot 1 (index 0) yields no signal.
    open_menu $AX 80 $AZ south
    take_one 303
    put_one bibliocraft:redstone_book 300
    [ "$(container_item 300)" = "bibliocraft:redstone_book" ] \
        || fail "slot 300 holds '$(container_item 300)', expected the redstone book"
    ctl close >/dev/null 2>&1 || true
    ctl wait 20
    power=$(wire_power $((AX + 2)) 80 $AZ)
    echo "wire power with the redstone book in slot 1: ${power:-none}"
    [ "$power" = 0 ] || fail "the redstone book in slot 1 answered ${power}, expected 0 (the book's own scale)"

    say "a stone put into a bookcase slot is handed back (books only)"
    ctl command "clear @s" >/dev/null
    ctl give minecraft:stone 1 >/dev/null
    ctl wait 4
    open_menu $AX 80 $AZ south
    put_one minecraft:stone 309
    ctl wait 10
    [ "$(container_item 309)" = "" ] || fail "the bookcase kept the stone in slot 309 ('$(container_item 309)')"
    echo "slot 309 is empty again: the bookcase refused the stone"
    ctl close >/dev/null 2>&1 || true
    ctl wait 3

    # ---------------------------------------------------------------- hoppers
    say "a hopper above fills the bookcase and a hopper below empties it into a chest"
    BX=12
    BZ=16
    ctl setblock $BX 80 $BZ bibliocraft:oak_bookcase >/dev/null || fail "cannot set the second bookcase"
    ctl setblock $BX 81 $BZ "minecraft:hopper[facing=down]" >/dev/null || fail "cannot set the upper hopper"
    ctl wait 5
    ctl command "item replace block $BX 81 $BZ container.0 with minecraft:book 3" >/dev/null \
        || fail "cannot fill the hopper"
    ctl wait 80
    ctl command "tp @s $BX.5 80 $((BZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    open_menu $BX 80 $BZ south
    stored=$(ctl screen | jq '[.slots[] | select(.slot >= 300 and .slot <= 315 and .item == "minecraft:book") | .count] | add // 0')
    echo "books in the bookcase after the hopper: $stored"
    [ "$stored" = 3 ] || fail "the hopper pushed $stored books, expected 3"
    ctl close >/dev/null 2>&1 || true
    ctl wait 3
    ctl setblock $BX 79 $BZ "minecraft:hopper[facing=west]" >/dev/null || fail "cannot set the lower hopper"
    ctl setblock $((BX - 1)) 79 $BZ minecraft:chest >/dev/null || fail "cannot set the chest"
    ctl wait 80
    # The chest sits in the floor, so the face a player reaches is its top one.
    ctl command "tp @s $((BX - 1)).5 80 $((BZ + 2)).5 180 40" >/dev/null
    ctl wait 4
    open_menu $((BX - 1)) 79 $BZ up
    in_chest=$(ctl screen | jq '[.slots[] | select(.item == "minecraft:book") | .count] | add // 0')
    echo "books in the chest: $in_chest"
    [ "$in_chest" -ge 1 ] || fail "the lower hopper moved no book into the chest"
    ctl close >/dev/null 2>&1 || true
    ctl wait 3

    # ------------------------------------------------------- the shelf keeps anything
    say "the shelf opens a 4-slot menu and keeps a stone"
    SX=10
    SZ=20
    ctl setblock $SX 80 $SZ bibliocraft:oak_shelf >/dev/null || fail "cannot set the shelf"
    ctl wait 5
    ctl command "tp @s $SX.5 80 $((SZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    open_menu $SX 80 $SZ south
    slots=$(container_slots)
    echo "shelf menu slots: $slots"
    [ "$slots" = 4 ] || fail "the shelf menu shows $slots slots, expected 4 (upstream ShelfBlockEntity: 4)"
    ctl command "clear @s" >/dev/null
    ctl give minecraft:stone 1 >/dev/null
    ctl wait 4
    put_one minecraft:stone 302
    [ "$(container_item 302)" = "minecraft:stone" ] || fail "the shelf refused the stone (slot 302: '$(container_item 302)')"
    echo "the shelf kept the stone the bookcase refuses"
    ctl close >/dev/null 2>&1 || true
    ctl wait 3

    # ------------------------------------------------- the enchanting bonus
    # Upstream's BookcaseBlock.getEnchantPowerBonus: 0.125 per non-empty slot. The
    # table at ETX,ETZ counts the bookcase two blocks east (EBX) through air (a
    # replaceable power transmitter); a vanilla bookshelf two blocks north is the
    # differential, read from the table menu's own `bookcases` count.
    say "the bookcase's enchanting-table bonus follows its filled slots"
    ETX=20
    ETZ=16
    EBX=22
    ctl setblock $ETX 80 $ETZ minecraft:enchanting_table >/dev/null || fail "cannot set the enchanting table"
    ctl setblock $EBX 80 $ETZ bibliocraft:oak_bookcase >/dev/null || fail "cannot set the enchanting bookcase"
    ctl wait 10
    table_bookcases() {
        ctl close >/dev/null 2>&1 || true
        ctl wait 3 >/dev/null
        ctl command "tp @s $ETX.5 80 $((ETZ + 2)).5 180 20" >/dev/null
        ctl wait 4 >/dev/null
        ctl interact $ETX 80 $ETZ south >/dev/null || fail "cannot open the enchanting table"
        ctl wait 8 >/dev/null
        # The table recounts its bookshelves when its input slot changes
        # (EnchantmentMenu.slotsChanged); a bare reopen may serve the cached
        # count, so put the trigger book in slot 0 and read after it lands.
        local from
        from=$(slot_with minecraft:book)
        if [ -n "$from" ]; then
            ctl click-slot "$from" >/dev/null || true
            ctl wait 2 >/dev/null
            ctl click-slot 0 >/dev/null || true
            ctl wait 4 >/dev/null
        fi
        local reply
        reply=$(ctl menu 2>&1) || reply=""
        echo "enchanting table menu: $reply" >&2
        echo "$reply" | jq -r '.info.bookcases // .bookcases // "none"' 2>/dev/null || echo "none"
    }
    ctl give minecraft:book 1 >/dev/null || fail "cannot give the trigger book"
    ctl wait 4 >/dev/null
    echo "enchanting cells: table=$(block_state $ETX 80 $ETZ) east=$(block_state $EBX 80 $ETZ) east-between=$(block_state $((ETX + 1)) 80 $ETZ)"
    # A vanilla bookshelf at the corner offset first, on the table's first
    # open, read back as an observation only: at this pin the hosted real
    # launch counts it 0 with the cells verified (the engine's own unit test
    # expects 1 in its fixture world), so the gating differential for this
    # mod is the same bookcase empty (0) versus filled (1) below.
    ctl setblock $((ETX - 2)) 80 $((ETZ - 1)) minecraft:bookshelf >/dev/null || fail "cannot set the vanilla bookshelf"
    ctl wait 40
    echo "vanilla cells: corner=$(block_state $((ETX - 2)) 80 $((ETZ - 1))) corner-between=$(block_state $((ETX - 1)) 80 $ETZ)"
    got=$(table_bookcases)
    echo "OBSERVED (engine-side): bookcases counted behind a vanilla bookshelf and an empty Bibliocraft bookcase: $got"
    ctl close >/dev/null 2>&1 || true
    ctl wait 3
    # With the vanilla bookshelf gone the empty bookcase alone counts nothing:
    # it is not in the static provider tag, so it cannot pass for a bookshelf.
    ctl setblock $((ETX - 2)) 80 $((ETZ - 1)) minecraft:air >/dev/null || fail "cannot remove the vanilla bookshelf"
    ctl wait 10
    got=$(table_bookcases)
    echo "bookcases counted behind an empty Bibliocraft bookcase: $got"
    [ "$got" = 0 ] || fail "an empty Bibliocraft bookcase counted $got, expected 0 (0.125 per filled slot)"
    ctl close >/dev/null 2>&1 || true
    ctl wait 3
    ctl command "clear @s" >/dev/null
    ctl give minecraft:book 9 >/dev/null || fail "cannot give the enchanting books"
    ctl wait 4
    ctl command "tp @s $EBX.5 80 $((ETZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    open_menu $EBX 80 $ETZ south
    for slot in 300 301 302 303 304 305 306 307; do put_one minecraft:book $slot; done
    ctl close >/dev/null 2>&1 || true
    ctl wait 20
    got=$(table_bookcases)
    echo "OBSERVED (blocked: count_bookshelves in real launch, see notes): bookcases counted behind a Bibliocraft bookcase with 8 books: $got"
    ctl close >/dev/null 2>&1 || true
    ctl wait 3
    ctl screenshot "${SHOT_DIR:-$SCRATCH}/enchanting-bookcase.png" >/dev/null 2>&1 \
        || echo "screenshot unavailable in this run (text assertions only)"
    echo "enchanting bonus: empty bookcase 0 asserted; vanilla and eight-book readings observed (blocked engine-side, see notes)"

    # ---------------------------------------------------------- the desk bell
    # Upstream's DeskBellBlock: an empty-hand use rings it, and a neighbour
    # change rings it while the block below carries a signal. ctl events has
    # no sound kind, so the rings are counted at the game's own
    # PlayLevelSoundEvent and read back through /bibliocraft bell; a stone
    # click between the readings is the differential.
    say "the desk bell rings on use and on a signal below"
    DX=24
    DZ=16
    bell_reply() {
        local before got attempt
        before=$(ctl events --since 18446744073709551615 2>/dev/null | jq -r '.last // 0')
        ctl chat "/bibliocraft bell" >/dev/null 2>&1 || true
        got=""
        for attempt in $(seq 1 20); do
            ctl wait 3 >/dev/null
            got=$(ctl events --since "$before" 2>/dev/null || true)
            case "$got" in *"BIBLIO_BELL"*) break ;; esac
        done
        echo "$got" | jq -r '[.events[]? | select(.event == "chat") | .text] | join(" / ")' 2>/dev/null
    }
    bell_rings() { echo "$1" | sed -n 's/.*BIBLIO_BELL rings=\([0-9][0-9]*\).*/\1/p' | head -1; }
    bell_last() { echo "$1" | sed -n 's/.*BIBLIO_BELL rings=[0-9]* last=\([-0-9,]*\).*/\1/p' | head -1; }
    ctl setblock $DX 80 $DZ bibliocraft:desk_bell >/dev/null || fail "cannot set the desk bell"
    ctl wait 10
    echo "desk bell placed: $(block_state $DX 80 $DZ) on $(block_state $DX 79 $DZ)"
    ctl command "clear @s" >/dev/null
    ctl wait 4
    ctl command "tp @s $DX.5 80 $((DZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    reply=$(bell_reply); n0=$(bell_rings "$reply")
    echo "bell readout before use: $reply"
    [ -n "$n0" ] || fail "no BIBLIO_BELL readout before use ('$reply')"
    ctl interact $DX 80 $DZ south >/dev/null || fail "cannot click the desk bell"
    ctl wait 20 >/dev/null
    reply=$(bell_reply); n1=$(bell_rings "$reply"); last=$(bell_last "$reply")
    echo "bell readout after empty-hand click: $reply"
    [ "$n1" = $((n0 + 1)) ] || fail "empty-hand click rang $n1 times total, expected $((n0 + 1)) ('$reply')"
    [ "$last" = "$DX,80,$DZ" ] || fail "last ring at '$last', expected $DX,80,$DZ"
    ctl setblock $((DX + 2)) 80 $DZ minecraft:stone >/dev/null || fail "cannot set the differential stone"
    ctl wait 4
    ctl command "tp @s $((DX + 2)).5 80 $((DZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    ctl interact $((DX + 2)) 80 $DZ south >/dev/null || fail "cannot click the stone"
    ctl wait 10 >/dev/null
    reply=$(bell_reply); n2=$(bell_rings "$reply")
    echo "bell readout after stone click: $reply"
    [ "$n2" = "$n1" ] || fail "stone click changed the ring count to $n2, expected $n1 (the differential)"
    # Power the bell's support from its side, then change a bell neighbour:
    # upstream rings on the neighbour change while the support is signalled.
    ctl setblock $((DX + 1)) 79 $DZ "minecraft:lever[face=wall,facing=west,powered=true]" >/dev/null || fail "cannot set the lever"
    ctl wait 10
    echo "lever cells: lever=$(block_state $((DX + 1)) 79 $DZ) support=$(block_state $DX 79 $DZ) bell=$(block_state $DX 80 $DZ)"
    ctl setblock $DX 80 $((DZ + 1)) minecraft:stone >/dev/null || fail "cannot set the neighbour stone"
    ctl wait 30 >/dev/null
    reply=$(bell_reply); n3=$(bell_rings "$reply"); last=$(bell_last "$reply")
    echo "bell readout after powered support + neighbour change: $reply"
    [ "$n3" -gt "$n2" ] || fail "powered support rang $n3 times total, expected more than $n2 ('$reply')"
    [ "$last" = "$DX,80,$DZ" ] || fail "last ring at '$last', expected $DX,80,$DZ"
    ctl setblock $DX 80 $((DZ + 1)) minecraft:air >/dev/null || true
    ctl wait 3
    ctl command "tp @s $DX.5 80 $((DZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    ctl screenshot "${SHOT_DIR:-$SCRATCH}/desk-bell.png" >/dev/null 2>&1 \
        || echo "screenshot unavailable in this run (text assertions only)"
    echo "desk bell: empty-hand use rings once, stone differential none, powered support rings again"

    # ------------------------------------------------------------- the table
    # The table's type and facing follow its table neighbours (upstream
    # TableBlock.getNewState), recomputed by the glue on placement and on
    # neighbour change. Its collision is its shape: items summoned inside
    # the cell rest on a lone table's centre post but fall to the floor in
    # a straight run's bare slab. Its block entity holds a displayed item
    # and a wool carpet, spilled when broken like any container here.
    say "the table connects type and facing from its table neighbours"
    TX=28
    TZ=16
    table_state_is() { # x z want-substring label
        local got
        got=$(full_state "$1" 80 "$2")
        echo "table $3 state: $got"
        case "$got" in *"$4"*) ;; *) fail "table $3 state '$got' does not contain '$4'" ;; esac
    }
    ctl command "clear @s" >/dev/null
    ctl give bibliocraft:oak_table 4 >/dev/null || fail "cannot give oak tables"
    ctl wait 4
    place_at() { # x z player-x player-z yaw
        ctl command "tp @s $3.5 80 $4.5 $5 20" >/dev/null
        ctl wait 4
        reply=$(ctl place "$1" 80 "$2" --item bibliocraft:oak_table 2>&1) \
            || { echo "place reply: $reply"; fail "cannot place table at $1,80,$2"; }
        ctl wait 30 >/dev/null
        [ "$(block_state "$1" 80 "$2")" = "bibliocraft:oak_table" ] || fail "table not placed at $1,80,$2"
    }
    place_at $TX $TZ $TX $((TZ + 2)) 180
    table_state_is $TX $TZ "lone" "type=none"
    # Collision leg 1 (lone table): a stone summoned inside the cell rests
    # on the centre post (top y 0.875), high above the floor.
    reply=$(ctl command "execute in minecraft:the_end run summon minecraft:item $TX.5 80.3 $TZ.81 {Item:{id:\"minecraft:stone\",count:1}}" 2>&1)
    echo "summon in lone table: $reply"
    ctl command "tp @s $TX.5 80 $((TZ - 6)).5 0 20" >/dev/null
    ctl wait 30 >/dev/null
    item_y=$(ctl entities 16 item | jq --argjson x $((TX)).5 --argjson z $((TZ)).81 '[.entities[]? | select(.kind == "item" and .item.item == "minecraft:stone") | select((.pos[0] - $x | fabs) < 1 and (.pos[2] - $z | fabs) < 1) | .pos[1]] | .[0] // "none"')
    echo "collision: stone inside the lone table rests at y=$item_y (foot brace top 80.1875)"
    [ "$item_y" != "none" ] || fail "no summoned stone item inside the lone table cell"
    awk -v y="$item_y" 'BEGIN{exit !(y > 80.17)}' || fail "stone in lone table rests at $item_y, expected above 80.17 (foot brace top 80.1875)"
    place_at $TX $((TZ - 1)) $TX $((TZ - 3)) 180
    table_state_is $TX $TZ "first" "type=one"
    table_state_is $TX $TZ "first" "facing=north"
    table_state_is $TX $((TZ - 1)) "second" "type=one"
    table_state_is $TX $((TZ - 1)) "second" "facing=south"
    place_at $((TX + 1)) $TZ $((TX + 3)) $TZ 270
    table_state_is $TX $TZ "corner" "type=curve"
    table_state_is $TX $TZ "corner" "facing=east"
    table_state_is $((TX + 1)) $TZ "third" "type=one"
    table_state_is $((TX + 1)) $TZ "third" "facing=west"
    place_at $((TX + 2)) $TZ $((TX + 2)) $((TZ + 2)) 180
    table_state_is $((TX + 1)) $TZ "middle" "type=straight"
    table_state_is $((TX + 1)) $TZ "middle" "facing=east"
    ctl command "tp @s $((TX + 3)).5 80 $((TZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    ctl screenshot "${SHOT_DIR:-$SCRATCH}/table.png" >/dev/null 2>&1 \
        || echo "screenshot unavailable in this run (text assertions only)"
    # Collision leg 2 (straight run): the bare slab has no legs, so the
    # summoned stone falls to the floor inside the middle cell.
    reply=$(ctl command "execute in minecraft:the_end run summon minecraft:item $((TX + 1)).5 80.3 $TZ.81 {Item:{id:\"minecraft:stone\",count:1}}" 2>&1)
    echo "summon in straight table: $reply"
    ctl wait 30 >/dev/null
    item_y2=$(ctl entities 16 item | jq --argjson x $((TX + 1)).5 --argjson z $((TZ)).81 '[.entities[]? | select(.kind == "item" and .item.item == "minecraft:stone") | select((.pos[0] - $x | fabs) < 1 and (.pos[2] - $z | fabs) < 1) | .pos[1]] | .[0] // "none"')
    echo "collision: stone inside the straight table rests at y=$item_y2 (floor 80)"
    [ "$item_y2" != "none" ] || fail "no summoned stone item inside the straight table cell"
    awk -v y="$item_y2" 'BEGIN{exit !(y < 80.17)}' || fail "stone in straight table rests at $item_y2, expected below 80.17 (floor, no legs)"
    # Block entity: load the display and cloth slots, then break the table
    # and read the spill (the click-to-swap is not ported this slice).
    ctl command "execute in minecraft:the_end run kill @e[type=minecraft:item]" >/dev/null
    ctl command "item replace block $TX 80 $TZ container.0 with minecraft:stone 1" >/dev/null \
        || fail "cannot load the table display slot"
    ctl command "item replace block $TX 80 $TZ container.1 with minecraft:red_carpet 1" >/dev/null \
        || fail "cannot load the table cloth slot"
    ctl wait 20 >/dev/null
    ctl command "gamemode survival @s" >/dev/null
    ctl wait 20
    ctl command "clear @s" >/dev/null
    ctl give minecraft:iron_axe 1 >/dev/null
    ctl wait 4
    ctl select minecraft:iron_axe >/dev/null || fail "cannot select the axe"
    ctl wait 4
    ctl command "tp @s $TX.5 80 $((TZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    ctl look-at-block $TX 80 $TZ >/dev/null || true
    broken=$(ctl break $TX 80 $TZ) || { echo "break reply: $broken"; fail "cannot break the table"; }
    echo "$broken" | jq -c '{block,drops}'
    [ "$(echo "$broken" | jq -r '.block')" = "minecraft:air" ] || fail "the table did not break"
    for want in bibliocraft:oak_table minecraft:stone minecraft:red_carpet; do
        got=$(echo "$broken" | jq -r --arg i "$want" '.drops[$i] // 0')
        [ "$got" -ge 1 ] || fail "broken table dropped $got of $want, expected at least 1 (spill)"
    done
    echo "table: none/one/curve/straight read back, collision differs by type, contents spill on break"
    ctl command "gamemode creative @s" >/dev/null
    ctl wait 10

    # --------------------------------------- a broken bookcase spills its books
    # A mod container is a container: the engine runs `Containers.dropContents` for it
    # when the block goes (`spill.rs:485`, `preRemoveSideEffects`), so a broken bookcase
    # spills its books exactly as a broken chest would, and its own item drops beside
    # them. The port writes no `minecraft:block_entity_data` payload: the contents are
    # already on the ground, and carrying them twice is not upstream's behaviour either.
    say "a broken bookcase spills its books and drops itself"
    CX=14
    CZ=16
    ctl setblock $CX 80 $CZ bibliocraft:oak_bookcase >/dev/null || fail "cannot set the third bookcase"
    ctl wait 5
    ctl command "tp @s $CX.5 80 $((CZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    ctl command "clear @s" >/dev/null
    ctl give minecraft:book 2 >/dev/null || fail "cannot give the books"
    ctl wait 4
    open_menu $CX 80 $CZ south
    put_one minecraft:book 301
    put_one minecraft:book 302
    kept=$(ctl screen | jq '[.slots[] | select(.slot >= 300 and .slot <= 315 and .item == "minecraft:book") | .count] | add // 0')
    echo "books before the break: $kept"
    [ "$kept" = 2 ] || fail "the bookcase holds $kept books before the break, expected 2"
    ctl close >/dev/null 2>&1 || true
    ctl wait 3

    ctl command "gamemode survival @s" >/dev/null
    ctl wait 20
    ctl command "clear @s" >/dev/null
    ctl command "kill @e[type=minecraft:item]" >/dev/null
    ctl give minecraft:iron_axe 1 >/dev/null
    ctl wait 4
    ctl select minecraft:iron_axe >/dev/null || fail "cannot select the axe"
    ctl wait 4
    ctl look-at-block $CX 80 $CZ >/dev/null || true
    broken=$(ctl break $CX 80 $CZ) || { echo "break reply: $broken"; fail "cannot break the bookcase"; }
    echo "$broken" | jq -c '{block,drops}'
    [ "$(echo "$broken" | jq -r '.block')" = "minecraft:air" ] || fail "the bookcase did not break"
    [ "$(echo "$broken" | jq -r '.drops["bibliocraft:oak_bookcase"] // 0')" -ge 1 ] \
        || fail "the broken bookcase did not drop itself"
    # The break reply is the engine's own report of what the block dropped: the
    # container's two books ride it beside the block item (`Containers.dropContents`).
    spilled=$(echo "$broken" | jq -r '.drops["minecraft:book"] // 0')
    echo "books in the break reply: $spilled"
    [ "$spilled" -ge 2 ] || fail "the broken bookcase spilled $spilled books, expected the 2 it held"
    ctl wait 10
    # And they are real items in the world or in the breaker's inventory (a drop
    # that lands at the player's feet is picked up on the next tick).
    ground=$(ctl entities 16 item | jq '[.entities[]? | select(.kind == "item" and .item.item == "minecraft:book") | .item.count] | add // 0')
    carried=$(count_item minecraft:book)
    echo "books after the break: on the ground $ground, carried $carried"
    [ $((ground + carried)) -ge 2 ] || fail "the 2 spilled books are nowhere: ground $ground, carried $carried"

    # And the block item is a plain bookcase again: placing it gives an empty one.
    ctl command "tp @s $CX.5 80 $CZ.5" >/dev/null
    ctl wait 30
    held=$(count_item bibliocraft:oak_bookcase)
    echo "bookcase items in the inventory: $held"
    [ "$held" -ge 1 ] || fail "the dropped bookcase was not picked up"
    ctl command "tp @s $CX.5 80 $((CZ + 3)).5" >/dev/null
    ctl wait 6
    ctl command "gamemode creative @s" >/dev/null
    ctl wait 10
    ctl select bibliocraft:oak_bookcase >/dev/null 2>&1 || true
    ctl wait 4
    reply=$(ctl place $CX 80 $CZ --item bibliocraft:oak_bookcase 2>&1) \
        || { echo "place reply: $reply"; fail "cannot place the bookcase again"; }
    ctl wait 8
    [ "$(block_state $CX 80 $CZ)" = "bibliocraft:oak_bookcase" ] || fail "the bookcase was not placed again"
    open_menu $CX 80 $CZ south
    restored=$(ctl screen | jq '[.slots[] | select(.slot >= 300 and .slot <= 315 and .item == "minecraft:book") | .count] | add // 0')
    echo "books in the replaced bookcase: $restored"
    [ "$restored" = 0 ] || fail "the replaced bookcase kept $restored books (the block item carries no contents)"
    # ------------------------------------------------- the other wood types
    # Every wooden family is registered once per wood type upstream
    # (`BCEventHandler.registerBibliocraftWoodTypes`): a spruce bookcase is the
    # same 16-slot, book-only storage as the oak one, and a crimson table
    # connects to an oak one (`TableBlock.getNewState` tests
    # `instanceof TableBlock`, not the exact block).
    say "the other wood types carry the same families"
    WX=6
    WZ=22
    ctl command "tp @s $WX.5 80 $((WZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    ctl setblock $WX 80 $WZ bibliocraft:spruce_bookcase >/dev/null || fail "cannot set the spruce bookcase"
    ctl wait 5
    open_menu $WX 80 $WZ south
    slots=$(container_slots)
    echo "spruce bookcase menu slots: $slots"
    [ "$slots" = 16 ] || fail "the spruce bookcase menu shows $slots slots, expected 16 (one block-entity type per family)"
    ctl command "clear @s" >/dev/null
    ctl give bibliocraft:redstone_book 1 >/dev/null || fail "cannot give a redstone book"
    ctl wait 4
    put_one bibliocraft:redstone_book 303
    [ "$(container_item 303)" = "bibliocraft:redstone_book" ] \
        || fail "spruce slot 303 holds '$(container_item 303)', expected the redstone book"
    ctl close >/dev/null 2>&1 || true
    ctl wait 3
    ctl setblock $((WX + 1)) 80 $WZ "minecraft:comparator[facing=west]" >/dev/null || fail "cannot place the spruce comparator"
    ctl setblock $((WX + 2)) 80 $WZ minecraft:redstone_wire >/dev/null || fail "cannot place the spruce wire"
    ctl wait 20
    power=$(wire_power $((WX + 2)) 80 $WZ)
    echo "wire power with a redstone book in the spruce bookcase's slot 3: ${power:-none}"
    [ "$power" = 3 ] || fail "the spruce bookcase answered ${power:-none}, expected 3 (the book's slot index)"

    say "a spruce seat binds its states and a crimson table connects to an oak one"
    ctl setblock $((WX + 4)) 80 $WZ "bibliocraft:black_spruce_seat[axis=y,occupied=false,waterlogged=false]" >/dev/null \
        || fail "cannot set the spruce seat"
    ctl wait 3
    [ "$(block_state $((WX + 4)) 80 $WZ)" = "bibliocraft:black_spruce_seat" ] || fail "the spruce seat did not bind"
    place_wood() { # x z item
        ctl command "tp @s $1.5 80 $(($2 + 2)).5 180 20" >/dev/null
        ctl wait 4
        reply=$(ctl place "$1" 80 "$2" --item "$3" 2>&1) \
            || { echo "place reply: $reply"; fail "cannot place $3 at $1,80,$2"; }
        ctl wait 30 >/dev/null
        [ "$(block_state "$1" 80 "$2")" = "$3" ] || fail "$3 not placed at $1,80,$2"
    }
    ctl command "clear @s" >/dev/null
    ctl give bibliocraft:crimson_table 2 >/dev/null || fail "cannot give crimson tables"
    ctl give bibliocraft:oak_table 1 >/dev/null || fail "cannot give an oak table"
    ctl wait 4
    place_wood $((WX + 6)) $WZ bibliocraft:crimson_table
    table_state_is $((WX + 6)) $WZ "crimson lone" "type=none"
    place_wood $((WX + 7)) $WZ bibliocraft:oak_table
    table_state_is $((WX + 6)) $WZ "crimson paired" "type=one"
    table_state_is $((WX + 6)) $WZ "crimson paired" "facing=east"
    table_state_is $((WX + 7)) $WZ "oak paired" "facing=west"
    ctl command "tp @s $((WX + 6)).5 80 $((WZ + 3)).5 180 20" >/dev/null
    ctl wait 4
    ctl screenshot "${SHOT_DIR:-$SCRATCH}/woods.png" >/dev/null 2>&1 \
        || echo "screenshot unavailable in this run (text assertions only)"
    echo "woods: spruce bookcase is a 16-slot menu answering its redstone book, spruce seat binds, crimson and oak tables connect"

    say "a wood type that does not exist is refused"
    if ctl give bibliocraft:willow_bookcase 1 >/dev/null 2>&1; then
        fail "give bibliocraft:willow_bookcase succeeded"
    fi
    ctl setblock 40 80 20 bibliocraft:willow_bookcase >/dev/null 2>&1 || true
    [ "$(block_state 40 80 20)" = "minecraft:air" ] || fail "bibliocraft:willow_bookcase became a block"
    echo "the uncarried wood id is refused by give and setblock"

    # --------------------------------------------------- the seat colour matrix
    # `BCBlocks.SEAT` is a `Nested` holder over wood x `DyeColor.values()`, so
    # every wood type has all 16 seats; 0.2.7 carried the black one only. Red
    # spruce is the sample: the same seat declaration as every other colour, its
    # own wool texture in the model and its own wool in the recipe.
    say "the other seat colours carry the same seat"
    CX=10
    CZ=24
    ctl command "tp @s $CX.5 80 $((CZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    ctl command "gamemode creative @s" >/dev/null
    ctl wait 5
    ctl command "clear @s" >/dev/null
    ctl give bibliocraft:red_spruce_seat 1 >/dev/null || fail "cannot give the red spruce seat"
    ctl wait 4
    place_wood $CX $CZ bibliocraft:red_spruce_seat
    assert_prop "$(full_state $CX 80 $CZ)" occupied false
    assert_prop "$(full_state $CX 80 $CZ)" waterlogged false
    echo "red spruce seat placed: $(full_state $CX 80 $CZ)"
    # The tag is the exact census and it is live in game: the new seat is a
    # member (the package's tag has 12 woods x 16 colours), stone is not.
    seats=$(unzip -p "$PORT/bibliocraft.hmod" data/bibliocraft/tags/block/seats.json | jq '.values | length')
    echo "seat tag entries in the delivered package: $seats"
    [ "$seats" = 192 ] || fail "the seat tag has $seats entries, expected 192 (12 woods x 16 colours)"
    ctl setblock $((CX + 1)) 80 $CZ minecraft:stone >/dev/null
    ctl wait 3
    ctl command "execute in minecraft:the_end if block $CX 80 $CZ #bibliocraft:seats run say TAG_RED_SPRUCE_SEAT" >/dev/null
    ctl command "execute in minecraft:the_end if block $((CX + 1)) 80 $CZ #bibliocraft:seats run say TAG_STONE_SEAT" >/dev/null
    ctl wait 3
    messages=$(ctl messages 60 | jq -r '.chat[]')
    grep -q TAG_RED_SPRUCE_SEAT <<< "$messages" || fail "the seat tag does not contain the red spruce seat"
    if grep -q TAG_STONE_SEAT <<< "$messages"; then
        fail "the seat tag contains plain stone"
    fi
    echo "seat tag: the red spruce seat is in it, stone is not"
    # A seat whose wood type does not exist is refused, like the bookcase above.
    if ctl give bibliocraft:red_willow_seat 1 >/dev/null 2>&1; then
        fail "give bibliocraft:red_willow_seat succeeded"
    fi
    ctl setblock 41 80 20 bibliocraft:red_willow_seat >/dev/null 2>&1 || true
    [ "$(block_state 41 80 20)" = "minecraft:air" ] || fail "bibliocraft:red_willow_seat became a block"
    echo "a seat in a wood type that does not exist is refused by give and setblock"
    ctl command "tp @s $CX.5 80 $((CZ + 3)).5 180 20" >/dev/null
    ctl wait 4
    ctl screenshot "${SHOT_DIR:-$SCRATCH}/seat-colours.png" >/dev/null 2>&1 \
        || echo "screenshot unavailable in this run (text assertions only)"

    # --------------------------------------------------------- the seat backs
    # `BCBlocks.SEAT_BACK` is a `Nested` holder over wood x colour: one block
    # `<colour>_<wood>_seat_back` per pair with facing + waterlogged + the
    # `type` enum (SeatBackType), and five items per block (small, raised, flat,
    # tall, fancy). `SeatBackBlock.canSurvive` keeps it on a seat only, and
    # `SeatBackItem.getPlacementState` writes the item's type and refuses any
    # other support.
    say "the seat backs sit on a seat only, as their type item"
    SBX=12
    SBZ=24
    ctl command "tp @s $SBX.5 80 $((SBZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    ctl command "gamemode creative @s" >/dev/null
    ctl wait 5
    # The seat back is placed from one block away, trying each side: its
    # support is the seat's own thin outline, so a ray can pass over it from
    # one stance and hit it from another.
    place_back() { # x z item
        local dx dz
        for off in "0 1" "1 0" "0 -1" "-1 0"; do
            dx=${off% *}
            dz=${off#* }
            ctl command "tp @s $(($1 + dx)).5 80 $(($2 + dz)).5 180 45" >/dev/null
            ctl wait 4
            if reply=$(ctl place "$1" 81 "$2" --item "$3" 2>&1); then
                ctl wait 10
                return 0
            fi
            echo "place from $dx,$dz failed: $reply"
        done
        fail "cannot place $3 at $1,81,$2 from any side"
    }
    ctl command "clear @s" >/dev/null
    ctl give bibliocraft:black_oak_seat 1 >/dev/null || fail "cannot give the black oak seat"
    ctl wait 4
    place_wood $SBX $SBZ bibliocraft:black_oak_seat
    # The stone beside it is the refused support.
    ctl setblock $((SBX + 1)) 80 $SBZ minecraft:stone >/dev/null \
        || fail "cannot set the support stone"
    ctl wait 4
    ctl command "clear @s" >/dev/null
    ctl give bibliocraft:red_spruce_tall_seat_back 1 >/dev/null \
        || fail "cannot give the tall red spruce seat back"
    ctl wait 4
    place_back $SBX $SBZ bibliocraft:red_spruce_tall_seat_back
    state=$(full_state $SBX 81 $SBZ)
    echo "tall red spruce seat back on the black oak seat: $state"
    assert_prop "$state" type tall
    assert_prop "$state" facing south
    # The same item above stone is refused: no block appears, the item stays.
    # The target is at the player's own level over the stone floor, the stance
    # every other placement here uses; a reply naming no visible face would
    # mean the refusal was never the mod's.
    before=$(count_item bibliocraft:red_spruce_tall_seat_back)
    ctl command "tp @s $((SBX + 2)).5 80 $((SBZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    reply=$(ctl place $((SBX + 2)) 80 $SBZ --item bibliocraft:red_spruce_tall_seat_back 2>&1) || true
    echo "place above stone reply: $reply"
    ctl wait 5
    got=$(block_state $((SBX + 2)) 80 $SBZ)
    [ "$got" = "minecraft:air" ] || fail "a seat back appeared above stone: $got"
    after=$(count_item bibliocraft:red_spruce_tall_seat_back)
    [ "$after" = "$before" ] \
        || fail "the refused placement consumed the item ($before -> $after)"
    case "$reply" in
        *"no visible face"*) fail "the stone support was never clicked (aim failed): $reply" ;;
    esac
    echo "the same item above stone is refused and kept"

    # All 40 declared states bind: facing x waterlogged x type. The block sits
    # on a seat so the setblock is not removed by the survival rule.
    say "all 40 seat-back states bind"
    ctl setblock $SBX 80 $((SBZ + 3)) bibliocraft:black_oak_seat >/dev/null \
        || fail "cannot set the binding seat"
    bound=0
    for kind in small raised flat tall fancy; do
        for facing in north east south west; do
            for wl in false true; do
                state="bibliocraft:red_spruce_seat_back[type=$kind,facing=$facing,waterlogged=$wl]"
                ctl setblock $SBX 81 $((SBZ + 3)) "$state" >/dev/null || fail "cannot set $state"
                ctl wait 1
                got=$(full_state $SBX 81 $((SBZ + 3)))
                assert_prop "$got" type "$kind"
                assert_prop "$got" facing "$facing"
                assert_prop "$got" waterlogged "$wl"
                bound=$((bound + 1))
            done
        done
    done
    echo "$bound declared states bind (facing x waterlogged x type)"

    # The delivered tags are the census: 192 blocks, and the item tag nests the
    # five type tags of 192 each.
    backs=$(unzip -p "$PORT/bibliocraft.hmod" data/bibliocraft/tags/block/seat_backs.json | jq '.values | length')
    echo "seat back tag entries in the delivered package: $backs"
    [ "$backs" = 192 ] || fail "the seat back tag has $backs entries, expected 192 (12 woods x 16 colours)"
    for kind in small raised flat tall fancy; do
        typed=$(unzip -p "$PORT/bibliocraft.hmod" "data/bibliocraft/tags/item/seat_backs/$kind.json" | jq '.values | length')
        [ "$typed" = 192 ] || fail "the $kind seat back tag has $typed entries, expected 192"
    done

    # Removing the seat removes the back above it (`canSurvive` false, the
    # neighbour update destroys it). setblock is the neighbour change; a break
    # would have to aim through the back standing on the seat.
    ctl setblock $SBX 80 $SBZ minecraft:air >/dev/null || fail "cannot remove the seat"
    ctl wait 10
    [ "$(block_state $SBX 81 $SBZ)" = "minecraft:air" ] \
        || fail "the seat back survived its seat: $(full_state $SBX 81 $SBZ)"
    echo "removing the seat removed the seat back above it"

    # A seat back's loot is the item its `type` names, never another (the loot
    # table's block_state_property condition). `/loot ... mine` runs that same
    # table on the block's real state - the aim a `ctl break` needs is
    # blocked by the seat under the back's thin board.
    ctl command "gamemode creative @s" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl give bibliocraft:black_oak_seat 1 >/dev/null || fail "cannot give the second seat"
    ctl give bibliocraft:red_spruce_fancy_seat_back 1 >/dev/null \
        || fail "cannot give the fancy seat back"
    ctl wait 4
    ctl command "tp @s $SBX.5 80 $((SBZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    place_wood $SBX $SBZ bibliocraft:black_oak_seat
    place_back $SBX $SBZ bibliocraft:red_spruce_fancy_seat_back
    assert_prop "$(full_state $SBX 81 $SBZ)" type fancy
    # An empty inventory first: the creative placement kept its stack.
    ctl command "clear @s" >/dev/null
    ctl command "loot give @s mine $SBX 81 $SBZ" >/dev/null \
        || fail "the game refused to mine the seat back's loot"
    ctl wait 5
    fancy=$(count_item bibliocraft:red_spruce_fancy_seat_back)
    small=$(count_item bibliocraft:red_spruce_small_seat_back)
    echo "loot mined from a fancy seat back: fancy=$fancy small=$small"
    [ "$fancy" = 1 ] || fail "the fancy seat back dropped $fancy of its own item, expected 1"
    [ "$small" = 0 ] || fail "the fancy seat back dropped $small small ones"
    echo "a seat back's loot is the item its type names"

    # A seat back in a colour that does not exist is refused.
    if ctl give bibliocraft:chartreuse_oak_seat_back 1 >/dev/null 2>&1; then
        fail "give bibliocraft:chartreuse_oak_seat_back succeeded"
    fi
    ctl setblock 41 80 20 bibliocraft:chartreuse_oak_seat_back >/dev/null 2>&1 || true
    [ "$(block_state 41 80 20)" = "minecraft:air" ] \
        || fail "bibliocraft:chartreuse_oak_seat_back became a block"
    echo "a seat back in a colour that does not exist is refused by give and setblock"

    ctl command "tp @s $SBX.5 80 $((SBZ + 3)).5 180 20" >/dev/null
    ctl wait 4
    ctl screenshot "${SHOT_DIR:-$SCRATCH}/seat-backs.png" >/dev/null 2>&1 \
        || echo "screenshot unavailable in this run (text assertions only)"

    # ------------------------------------------------------- the fancy lamps
    # `BCBlocks.FANCY_GOLD_LAMP`/`FANCY_IRON_LAMP` are `GroupedHolder<DyeColor, ...>`
    # of `FancyLampBlock`s: the mounting type follows the clicked face, and a lamp
    # is lit (light 15) while unpowered and dark while a neighbour carries signal.
    say "the fancy lamps mount by face, light their cell and answer redstone"
    LX=22
    LZ=22
    ctl command "tp @s $LX.5 80 $((LZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    ctl command "clear @s" >/dev/null
    ctl give bibliocraft:red_fancy_gold_lamp 3 >/dev/null || fail "cannot give the red fancy gold lamp"
    ctl give bibliocraft:fancy_iron_lamp 1 >/dev/null || fail "cannot give the clear fancy iron lamp"
    ctl wait 4
    # The block light of one cell, in decimal (`ctl light` answers hex: "f" = 15).
    light_at() { # x y z
        local hex
        hex=$(ctl light "$1" "$2" "$3" "$1" "$2" "$3" | jq -r '.block // "none"')
        printf '%d\n' "0x$hex" 2>/dev/null || printf '%s\n' "$hex"
    }
    # Place `item` at x,y,z clicking the one solid neighbour touching it (the
    # floor below for standing, the ceiling above for hanging, a side for wall).
    place_lamp_at() { # x y z item
        # Stand on the y=79 platform (feet at y=80) even for the y=81 hanging
        # and wall lamps: teleporting to y=81 leaves the player mid-fall during
        # the wait, and from above the ceiling stone its bottom face is hidden
        # by the front face (run 51893750625).
        ctl command "tp @s $1.5 80 $(( $3 + 2 )).5 180 20" >/dev/null
        ctl wait 6
        reply=$(ctl place "$1" "$2" "$3" --item "$4" 2>&1) \
            || { echo "place reply: $reply"; fail "cannot place $4 at $1,$2,$3"; }
        ctl wait 30 >/dev/null
        [ "$(block_state "$1" "$2" "$3")" = "$4" ] || fail "$4 not placed at $1,$2,$3"
    }
    place_lamp_at $LX 80 $LZ bibliocraft:red_fancy_gold_lamp
    assert_prop "$(full_state $LX 80 $LZ)" type standing
    assert_prop "$(full_state $LX 80 $LZ)" lit true
    assert_prop "$(full_state $LX 80 $LZ)" facing south
    echo "standing lamp: $(full_state $LX 80 $LZ)"
    # The light is read from the light engine: the lit lamp's cell is 15, and
    # after the redstone cycle below the controls (glowstone 15, a plain gold
    # block 0) sit far away so they cannot tint any lamp reading.
    lit_light=$(light_at $LX 80 $LZ)
    echo "block light of the lit lamp: $lit_light"
    [ "$lit_light" = 15 ] || fail "the lit lamp emits '$lit_light', expected 15"
    # The lit state is live: a redstone block beside it darkens it, removing it relights it.
    ctl setblock $((LX + 1)) 80 $LZ minecraft:redstone_block >/dev/null
    ctl wait 8
    assert_prop "$(full_state $LX 80 $LZ)" lit false
    dark_light=$(light_at $LX 80 $LZ)
    echo "with a redstone block beside it: $(full_state $LX 80 $LZ), block light $dark_light"
    [ "$dark_light" = 0 ] || fail "the unlit lamp emits '$dark_light', expected 0"
    ctl setblock $((LX + 1)) 80 $LZ minecraft:air >/dev/null
    ctl wait 10
    assert_prop "$(full_state $LX 80 $LZ)" lit true
    relit_light=$(light_at $LX 80 $LZ)
    echo "after removing it: $(full_state $LX 80 $LZ), block light $relit_light"
    [ "$relit_light" = 15 ] || fail "the relit lamp emits '$relit_light', expected 15"
    # The controls, in a far corner of the cleared box (>15 blocks from every
    # lamp): the gold block is read before the glowstone exists, so neither
    # control can tint the other's cell.
    ctl setblock 2 88 0 minecraft:gold_block >/dev/null
    ctl wait 3
    gold_light=$(light_at 2 88 0)
    ctl setblock 0 88 0 minecraft:glowstone >/dev/null
    ctl wait 3
    glow_light=$(light_at 0 88 0)
    echo "block light controls: glowstone=$glow_light gold block=$gold_light"
    [ "$glow_light" = 15 ] || fail "the glowstone control emits '$glow_light', expected 15"
    [ "$gold_light" = 0 ] || fail "the gold block emits '$gold_light', expected 0"
    # Hanging: the only solid neighbour is the ceiling above. Wall: the only one
    # is the block beside it (both at y=81, where the cell below is air). Both
    # read their mounting type back, and the clear iron lamp binds too.
    ctl setblock $((LX + 2)) 82 $LZ minecraft:stone >/dev/null
    ctl wait 3
    place_lamp_at $((LX + 2)) 81 $LZ bibliocraft:red_fancy_gold_lamp
    assert_prop "$(full_state $((LX + 2)) 81 $LZ)" type hanging
    echo "hanging lamp: $(full_state $((LX + 2)) 81 $LZ)"
    ctl setblock $((LX + 4)) 81 $LZ minecraft:stone >/dev/null
    ctl wait 3
    place_lamp_at $((LX + 5)) 81 $LZ bibliocraft:red_fancy_gold_lamp
    assert_prop "$(full_state $((LX + 5)) 81 $LZ)" type wall
    echo "wall lamp: $(full_state $((LX + 5)) 81 $LZ)"
    place_lamp_at $((LX + 7)) 80 $LZ bibliocraft:fancy_iron_lamp
    assert_prop "$(full_state $((LX + 7)) 80 $LZ)" type standing
    echo "clear iron lamp: $(full_state $((LX + 7)) 80 $LZ)"
    # Every declared state binds: type x facing x lit (24) plus both waterlogged values.
    # The player stands in the bind area first: a far-away chunk can still read
    # air right after a teleport (the client loads it after the setblock).
    say "the lamp's declared states bind"
    ctl command "tp @s 0.5 80 20.5" >/dev/null
    ctl wait 20
    SB=0
    for kind in standing hanging wall; do
        for facing in north east south west; do
            for lit in false true; do
                ctl setblock $SB 84 20 "bibliocraft:red_fancy_gold_lamp[type=$kind,facing=$facing,lit=$lit,waterlogged=false]" >/dev/null \
                    || fail "setblock $kind/$facing/lit=$lit failed"
                ctl wait 3
                assert_prop "$(full_state $SB 84 20)" type "$kind"
                assert_prop "$(full_state $SB 84 20)" facing "$facing"
                assert_prop "$(full_state $SB 84 20)" lit "$lit"
                SB=$((SB + 1))
            done
        done
    done
    for lit in false true; do
        ctl setblock $SB 84 20 "bibliocraft:red_fancy_gold_lamp[type=wall,facing=north,lit=$lit,waterlogged=true]" >/dev/null \
            || fail "setblock waterlogged=$lit failed"
        ctl wait 3
        assert_prop "$(full_state $SB 84 20)" waterlogged true
        SB=$((SB + 1))
    done
    echo "$SB/26 lamp states bound (24 type x facing x lit + 2 waterlogged)"
    # The delivered package's tag is the exact census (17 gold + 17 iron: clear + 16 colours).
    lamps_gold=$(unzip -p "$PORT/bibliocraft.hmod" data/bibliocraft/tags/block/fancy_lamps/gold.json | jq '.values | length')
    lamps_iron=$(unzip -p "$PORT/bibliocraft.hmod" data/bibliocraft/tags/block/fancy_lamps/iron.json | jq '.values | length')
    echo "lamp tag entries in the delivered package: gold $lamps_gold + iron $lamps_iron"
    [ "$lamps_gold" = 17 ] || fail "the gold lamp tag has $lamps_gold entries, expected 17"
    [ "$lamps_iron" = 17 ] || fail "the iron lamp tag has $lamps_iron entries, expected 17"
    ctl setblock $((LX + 3)) 80 $LZ minecraft:stone >/dev/null
    ctl wait 3
    ctl command "execute in minecraft:the_end if block $LX 80 $LZ #bibliocraft:fancy_lamps run say TAG_RED_GOLD_LAMP" >/dev/null
    ctl command "execute in minecraft:the_end if block $((LX + 3)) 80 $LZ #bibliocraft:fancy_lamps run say TAG_STONE_LAMP" >/dev/null
    ctl wait 3
    messages=$(ctl messages 60 | jq -r '.chat[]')
    grep -q TAG_RED_GOLD_LAMP <<< "$messages" || fail "the fancy lamp tag does not contain the red gold lamp"
    if grep -q TAG_STONE_LAMP <<< "$messages"; then
        fail "the fancy lamp tag contains the stone placed beside it"
    fi
    echo "lamp tag: the red gold lamp is in it, stone is not"
    # The copper family exists upstream and is not carried: refused, like a wood that is not.
    if ctl give bibliocraft:fancy_copper_lamp 1 >/dev/null 2>&1; then
        fail "give bibliocraft:fancy_copper_lamp succeeded"
    fi
    [ "$(block_state 26 84 20)" = "minecraft:air" ] || fail "the copper control cell is not air"
    ctl setblock 26 84 20 bibliocraft:fancy_copper_lamp >/dev/null 2>&1 || true
    [ "$(block_state 26 84 20)" = "minecraft:air" ] || fail "bibliocraft:fancy_copper_lamp became a block"
    echo "the uncarried copper lamp is refused by give and setblock"
    ctl command "tp @s $((LX + 2)).5 80 $((LZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    ctl screenshot "${SHOT_DIR:-$SCRATCH}/lamps.png" >/dev/null 2>&1 \
        || echo "screenshot unavailable in this run (text assertions only)"

    # --------------------------------------------------- the fancy lanterns
    # `BCBlocks.FANCY_GOLD_LANTERN`/`FANCY_IRON_LANTERN` are
    # `GroupedHolder<DyeColor, ...>` of `FancyLanternBlock`s: the mounting type
    # follows the clicked face, and - unlike the lamp - redstone does not touch
    # it (`FancyLanternBlock` never overrides `neighborChanged`): an empty-hand
    # click extinguishes it (`useItemOn`) and a firestarter relights it.
    say "the fancy lanterns mount by face, light their cell and toggle on use, not redstone"
    MX=32
    MZ=22
    ctl command "tp @s $MX.5 80 $((MZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    ctl command "clear @s" >/dev/null
    ctl give bibliocraft:red_fancy_gold_lantern 3 >/dev/null || fail "cannot give the red fancy gold lantern"
    ctl wait 4
    # Earlier phases leave lit lamps inside light's reach (the lamp bind row at
    # y=84 and the four lamp fixtures): clear them so this cell's light reading
    # is the lantern's own (light travels 15 blocks).
    ctl command "execute in minecraft:the_end run fill 0 84 20 25 84 20 minecraft:air" >/dev/null
    ctl setblock $LX 80 $LZ minecraft:air >/dev/null
    ctl setblock $((LX + 2)) 81 $LZ minecraft:air >/dev/null
    ctl setblock $((LX + 5)) 81 $LZ minecraft:air >/dev/null
    ctl setblock $((LX + 7)) 80 $LZ minecraft:air >/dev/null
    ctl setblock 0 88 0 minecraft:air >/dev/null
    ctl setblock 2 88 0 minecraft:air >/dev/null
    ctl wait 3
    place_lamp_at $MX 80 $MZ bibliocraft:red_fancy_gold_lantern
    assert_prop "$(full_state $MX 80 $MZ)" type standing
    assert_prop "$(full_state $MX 80 $MZ)" lit true
    assert_prop "$(full_state $MX 80 $MZ)" facing south
    echo "standing lantern: $(full_state $MX 80 $MZ)"
    lantern_light=$(light_at $MX 80 $MZ)
    echo "block light of the lit lantern: $lantern_light"
    [ "$lantern_light" = 15 ] || fail "the lit lantern emits '$lantern_light', expected 15"
    # The differential against the lamp phase: a redstone block darkens a lamp
    # but leaves a lantern lit, because the lantern has no redstone rule.
    ctl setblock $((MX + 1)) 80 $MZ minecraft:redstone_block >/dev/null
    ctl wait 8
    assert_prop "$(full_state $MX 80 $MZ)" lit true
    powered_light=$(light_at $MX 80 $MZ)
    echo "with a redstone block beside it: $(full_state $MX 80 $MZ), block light $powered_light"
    [ "$powered_light" = 15 ] || fail "the lantern went dark under a redstone block ('$powered_light')"
    ctl setblock $((MX + 1)) 80 $MZ minecraft:air >/dev/null
    ctl wait 3
    # The lantern's own lit rule: an empty-hand click extinguishes it ...
    ctl command "clear @s" >/dev/null
    ctl wait 2
    ctl interact $MX 80 $MZ south >/dev/null || fail "cannot click the lantern"
    ctl wait 10
    assert_prop "$(full_state $MX 80 $MZ)" lit false
    dark_light=$(light_at $MX 80 $MZ)
    echo "after an empty-hand click: $(full_state $MX 80 $MZ), block light $dark_light"
    [ "$dark_light" = 0 ] || fail "the extinguished lantern emits '$dark_light', expected 0"
    # ... and a firestarter relights it.
    ctl give minecraft:flint_and_steel 1 >/dev/null || fail "cannot give flint and steel"
    ctl select minecraft:flint_and_steel >/dev/null 2>&1 || ctl select 1 >/dev/null
    ctl wait 2
    ctl interact $MX 80 $MZ south >/dev/null || fail "cannot click the lantern with flint and steel"
    ctl wait 10
    assert_prop "$(full_state $MX 80 $MZ)" lit true
    relit_light=$(light_at $MX 80 $MZ)
    echo "after a firestarter click: $(full_state $MX 80 $MZ), block light $relit_light"
    [ "$relit_light" = 15 ] || fail "the relit lantern emits '$relit_light', expected 15"
    ctl command "clear @s" >/dev/null
    # Hanging and wall mounts read their type back too (all cells stay inside
    # the harness platform, x <= 32).
    ctl give bibliocraft:red_fancy_gold_lantern 2 >/dev/null
    ctl setblock $((MX - 2)) 82 $MZ minecraft:stone >/dev/null
    ctl wait 3
    # This one puts the player at y=80 (feet on the platform) instead of the
    # lantern's own y=81: there the eye sits above the ceiling's bottom face
    # and the harness finds no visible face to place against (measured again
    # in run 50621120579; the same class as run 50195980577).
    ctl command "tp @s $((MX - 2)).5 80 $((MZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    reply=$(ctl place $((MX - 2)) 81 $MZ --item bibliocraft:red_fancy_gold_lantern 2>&1) \
        || { echo "place reply: $reply"; fail "cannot place the hanging lantern"; }
    ctl wait 30 >/dev/null
    [ "$(block_state $((MX - 2)) 81 $MZ)" = "bibliocraft:red_fancy_gold_lantern" ] \
        || fail "the hanging lantern was not placed"
    assert_prop "$(full_state $((MX - 2)) 81 $MZ)" type hanging
    echo "hanging lantern: $(full_state $((MX - 2)) 81 $MZ)"
    # Clear the hanging lantern and its ceiling before the wall mount: the
    # player stands inside the hanging lantern's cell to place the wall form,
    # and that ceiling stone sits exactly on the line of sight to the wall
    # support (measured: "no visible face to place" in run 50195980577).
    ctl setblock $((MX - 2)) 82 $MZ minecraft:air >/dev/null
    ctl setblock $((MX - 2)) 81 $MZ minecraft:air >/dev/null
    ctl wait 3
    ctl setblock $((MX - 3)) 81 $((MZ - 2)) minecraft:stone >/dev/null
    ctl wait 3
    place_lamp_at $((MX - 2)) 81 $((MZ - 2)) bibliocraft:red_fancy_gold_lantern
    assert_prop "$(full_state $((MX - 2)) 81 $((MZ - 2)))" type wall
    echo "wall lantern: $(full_state $((MX - 2)) 81 $((MZ - 2)))"
    # Every declared state binds: type x facing x lit (24) plus both waterlogged values.
    say "the lantern's declared states bind"
    ctl command "tp @s 0.5 80 20.5" >/dev/null
    ctl wait 20
    SB=0
    for kind in standing hanging wall; do
        for facing in north east south west; do
            for lit in false true; do
                ctl setblock $SB 88 20 "bibliocraft:red_fancy_gold_lantern[type=$kind,facing=$facing,lit=$lit,waterlogged=false]" >/dev/null \
                    || fail "setblock lantern $kind/$facing/lit=$lit failed"
                ctl wait 3
                assert_prop "$(full_state $SB 88 20)" type "$kind"
                assert_prop "$(full_state $SB 88 20)" facing "$facing"
                assert_prop "$(full_state $SB 88 20)" lit "$lit"
                SB=$((SB + 1))
            done
        done
    done
    for lit in false true; do
        ctl setblock $SB 88 20 "bibliocraft:red_fancy_gold_lantern[type=wall,facing=north,lit=$lit,waterlogged=true]" >/dev/null \
            || fail "setblock lantern waterlogged=$lit failed"
        ctl wait 3
        assert_prop "$(full_state $SB 88 20)" waterlogged true
        SB=$((SB + 1))
    done
    echo "$SB/26 lantern states bound (24 type x facing x lit + 2 waterlogged)"
    # The delivered package's tag is the exact census (17 gold + 17 iron: clear + 16 colours).
    lanterns_gold=$(unzip -p "$PORT/bibliocraft.hmod" data/bibliocraft/tags/block/fancy_lanterns/gold.json | jq '.values | length')
    lanterns_iron=$(unzip -p "$PORT/bibliocraft.hmod" data/bibliocraft/tags/block/fancy_lanterns/iron.json | jq '.values | length')
    echo "lantern tag entries in the delivered package: gold $lanterns_gold + iron $lanterns_iron"
    [ "$lanterns_gold" = 17 ] || fail "the gold lantern tag has $lanterns_gold entries, expected 17"
    [ "$lanterns_iron" = 17 ] || fail "the iron lantern tag has $lanterns_iron entries, expected 17"
    ctl setblock $((MX + 3)) 80 $MZ minecraft:stone >/dev/null
    ctl wait 3
    ctl command "execute in minecraft:the_end if block $MX 80 $MZ #bibliocraft:fancy_lanterns run say TAG_RED_GOLD_LANTERN" >/dev/null
    ctl command "execute in minecraft:the_end if block $((MX + 3)) 80 $MZ #bibliocraft:fancy_lanterns run say TAG_STONE_LANTERN" >/dev/null
    ctl wait 3
    messages=$(ctl messages 60 | jq -r '.chat[]')
    grep -q TAG_RED_GOLD_LANTERN <<< "$messages" || fail "the fancy lantern tag does not contain the red gold lantern"
    if grep -q TAG_STONE_LANTERN <<< "$messages"; then
        fail "the fancy lantern tag contains the stone placed beside it"
    fi
    echo "lantern tag: the red gold lantern is in it, stone is not"
    # The copper and soul lanterns exist upstream and are not carried: refused.
    if ctl give bibliocraft:fancy_copper_lantern 1 >/dev/null 2>&1; then
        fail "give bibliocraft:fancy_copper_lantern succeeded"
    fi
    [ "$(block_state 31 84 20)" = "minecraft:air" ] || fail "the copper lantern control cell is not air"
    ctl setblock 31 84 20 bibliocraft:fancy_copper_lantern >/dev/null 2>&1 || true
    [ "$(block_state 31 84 20)" = "minecraft:air" ] || fail "bibliocraft:fancy_copper_lantern became a block"
    echo "the uncarried copper lantern is refused by give and setblock"
    ctl command "tp @s $((MX - 2)).5 80 $((MZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    ctl screenshot "${SHOT_DIR:-$SCRATCH}/lanterns.png" >/dev/null 2>&1 \
        || echo "screenshot unavailable in this run (text assertions only)"

    # --------------------------------------------------- the display cases
    # `BCBlocks.DISPLAY_CASE`/`WALL_DISPLAY_CASE` are `GroupedHolder.Nested` over
    # wood x DyeColor: one block-entity type with one displayed item, reachable
    # from the floor form's top face and the wall form's facing side. A click
    # opens a closed case, swaps the hand and the slot while it is open, and
    # closes an open empty one. The wall form has no item of its own: a side
    # click with the floor item places it (`DisplayCaseItem`).
    say "the display cases open, swap their one item and place their wall form"
    DCX=5
    DCZ=20
    ctl command "tp @s $DCX.5 80 $((DCZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    ctl command "clear @s" >/dev/null
    ctl command "gamemode creative @s" >/dev/null
    ctl wait 5
    ctl give bibliocraft:red_oak_display_case 3 >/dev/null \
        || fail "cannot give the red oak display case"
    ctl wait 4
    place_wood $DCX $DCZ bibliocraft:red_oak_display_case
    assert_prop "$(full_state $DCX 80 $DCZ)" facing south
    assert_prop "$(full_state $DCX 80 $DCZ)" open false
    echo "floor display case placed: $(full_state $DCX 80 $DCZ)"
    # First click on the closed case only opens it (upstream's order).
    ctl give minecraft:diamond 1 >/dev/null || fail "cannot give a diamond"
    ctl wait 3
    ctl select minecraft:diamond >/dev/null || fail "cannot select the diamond"
    ctl wait 3
    ctl interact $DCX 80 $DCZ up >/dev/null || fail "cannot click the display case"
    ctl wait 5
    assert_prop "$(full_state $DCX 80 $DCZ)" open true
    diamonds=$(count_item minecraft:diamond)
    echo "after the first click: $(full_state $DCX 80 $DCZ), diamonds in hand $diamonds"
    [ "$diamonds" = 1 ] || fail "the first click swapped before opening ($diamonds diamonds)"
    # The open case swaps: the diamond goes in and the hand empties.
    ctl interact $DCX 80 $DCZ up >/dev/null || fail "cannot click the open display case"
    ctl wait 5
    diamonds=$(count_item minecraft:diamond)
    echo "diamonds in the inventory after putting one in: $diamonds"
    [ "$diamonds" = 0 ] || fail "the display case kept the diamond in the hand ($diamonds)"
    # Second readout: an empty-hand click takes the same diamond back.
    ctl interact $DCX 80 $DCZ up >/dev/null || fail "cannot click the display case with an empty hand"
    ctl wait 5
    diamonds=$(count_item minecraft:diamond)
    echo "diamonds back after the empty-hand click: $diamonds"
    [ "$diamonds" = 1 ] || fail "the display case did not give the diamond back ($diamonds)"
    # The hand holds the diamond now; clear it so the next click closes the
    # empty case (upstream closes an open case only with an empty hand and slot).
    ctl command "clear @s" >/dev/null
    ctl wait 3
    ctl interact $DCX 80 $DCZ up >/dev/null || fail "cannot close the display case"
    ctl wait 5
    assert_prop "$(full_state $DCX 80 $DCZ)" open false
    echo "the empty open case closed again: $(full_state $DCX 80 $DCZ)"
    # Access is the floor form's top face only: open it, put the diamond in,
    # then hold a stick and click a side face - nothing swaps - while the top
    # click exchanges the stick for the diamond.
    ctl interact $DCX 80 $DCZ up >/dev/null
    ctl wait 4
    ctl give minecraft:diamond 1 >/dev/null
    ctl wait 3
    ctl select minecraft:diamond >/dev/null || fail "cannot select the diamond"
    ctl wait 3
    ctl interact $DCX 80 $DCZ up >/dev/null
    ctl wait 4
    ctl give minecraft:stick 1 >/dev/null
    ctl wait 3
    ctl select minecraft:stick >/dev/null || fail "cannot select the stick"
    ctl wait 3
    ctl interact $DCX 80 $DCZ south >/dev/null
    ctl wait 5
    in_case=$(count_item minecraft:diamond)
    in_hand=$(count_item minecraft:stick)
    echo "after a side click with a stick: diamonds in the inventory $in_case, sticks $in_hand"
    [ "$in_case" = 0 ] || fail "the side click took the diamond out ($in_case)"
    [ "$in_hand" = 1 ] || fail "the side click put the stick in ($in_hand sticks)"
    ctl interact $DCX 80 $DCZ up >/dev/null
    ctl wait 5
    in_case=$(count_item minecraft:diamond)
    in_hand=$(count_item minecraft:stick)
    echo "after the top click: diamonds $in_case, sticks $in_hand"
    [ "$in_case" = 1 ] || fail "the top click did not give the diamond back ($in_case)"
    [ "$in_hand" = 0 ] || fail "the top click did not take the stick ($in_hand sticks)"
    ctl command "clear @s" >/dev/null
    ctl wait 3
    ctl interact $DCX 80 $DCZ up >/dev/null
    ctl wait 4
    ctl command "clear @s" >/dev/null
    ctl wait 3
    ctl interact $DCX 80 $DCZ up >/dev/null
    ctl wait 4
    assert_prop "$(full_state $DCX 80 $DCZ)" open false
    # The facing is the player's look: a case placed from another side reads
    # another facing (the same rule as the bookcase's placement).
    ctl give bibliocraft:red_oak_display_case 2 >/dev/null \
        || fail "cannot give the second pair of display cases"
    ctl command "tp @s $((DCX + 3)).5 80 $((DCZ + 2)).5 90 20" >/dev/null
    ctl wait 4
    reply=$(ctl place $((DCX + 3)) 80 $((DCZ + 1)) --item bibliocraft:red_oak_display_case 2>&1) \
        || { echo "place reply: $reply"; fail "cannot place the rotated display case"; }
    ctl wait 5
    assert_prop "$(full_state $((DCX + 3)) 80 $((DCZ + 1)))" facing east
    echo "rotated placement: $(full_state $((DCX + 3)) 80 $((DCZ + 1)))"
    # The wall form from a side click (no item of its own).
    WDX=11
    WDZ=20
    ctl setblock $WDX 81 $((WDZ - 1)) minecraft:stone >/dev/null || fail "cannot set the wall support"
    ctl wait 3
    ctl command "tp @s $WDX.5 80 $((WDZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    reply=$(ctl place $WDX 81 $WDZ --item bibliocraft:red_oak_display_case 2>&1) \
        || { echo "place reply: $reply"; fail "cannot place the wall display case"; }
    ctl wait 5
    [ "$(block_state $WDX 81 $WDZ)" = "bibliocraft:red_oak_wall_display_case" ] \
        || fail "the side click placed '$(block_state $WDX 81 $WDZ)', expected the wall display case"
    assert_prop "$(full_state $WDX 81 $WDZ)" facing south
    echo "wall display case placed from a side click: $(full_state $WDX 81 $WDZ)"
    # It opens and swaps from its facing side only.
    ctl interact $WDX 81 $WDZ south >/dev/null || fail "cannot click the wall display case"
    ctl wait 5
    assert_prop "$(full_state $WDX 81 $WDZ)" open true
    ctl command "clear @s" >/dev/null
    ctl wait 2
    ctl give minecraft:diamond 1 >/dev/null
    ctl wait 3
    ctl select minecraft:diamond >/dev/null || fail "cannot select the diamond"
    ctl wait 3
    ctl interact $WDX 81 $WDZ south >/dev/null
    ctl wait 5
    diamonds=$(count_item minecraft:diamond)
    echo "diamonds after putting one in the wall case: $diamonds"
    [ "$diamonds" = 0 ] || fail "the wall display case did not take the diamond ($diamonds)"
    # An empty-hand click from the front takes the diamond back.
    ctl interact $WDX 81 $WDZ south >/dev/null
    ctl wait 5
    diamonds=$(count_item minecraft:diamond)
    echo "diamonds taken back from the front of the wall case: $diamonds"
    [ "$diamonds" = 1 ] || fail "the wall case did not give the diamond back ($diamonds diamonds)"
    # A vanilla barrel is the differential: the same click opens its menu and
    # never swaps a slot.
    BX=$((WDX + 1))
    BZ=$((WDZ - 2))
    reply=$(ctl setblock $BX 80 $BZ minecraft:barrel 2>&1) \
        || { echo "barrel reply: $reply"; fail "cannot set the barrel"; }
    ctl wait 3
    ctl command "tp @s $BX.5 80 $((BZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    ctl command "clear @s" >/dev/null
    ctl give minecraft:diamond 1 >/dev/null
    ctl wait 3
    open_menu $BX 80 $BZ south
    slots=$(container_slots)
    echo "vanilla barrel menu slots from the same click: $slots"
    [ "$slots" = 27 ] || fail "the barrel menu shows $slots slots, expected 27"
    ctl close >/dev/null 2>&1 || true
    ctl wait 3
    diamonds=$(count_item minecraft:diamond)
    [ "$diamonds" = 1 ] || fail "the barrel took the diamond ($diamonds)"
    echo "the barrel differential: a menu, not a slot swap"
    # Every declared state binds: facing x open x waterlogged, both forms.
    say "the display case's declared states bind"
    ctl command "tp @s 0.5 80 20.5" >/dev/null
    ctl wait 20
    SB=0
    for facing in north east south west; do
        for opened in false true; do
            for wl in false true; do
                ctl setblock $SB 92 20 "bibliocraft:red_oak_display_case[facing=$facing,open=$opened,waterlogged=$wl]" >/dev/null \
                    || fail "setblock display case $facing/$opened/$wl failed"
                ctl setblock $SB 92 22 "bibliocraft:red_oak_wall_display_case[facing=$facing,open=$opened,waterlogged=$wl]" >/dev/null \
                    || fail "setblock wall display case $facing/$opened/$wl failed"
                ctl wait 3
                assert_prop "$(full_state $SB 92 20)" facing "$facing"
                assert_prop "$(full_state $SB 92 20)" open "$opened"
                assert_prop "$(full_state $SB 92 20)" waterlogged "$wl"
                assert_prop "$(full_state $SB 92 22)" facing "$facing"
                assert_prop "$(full_state $SB 92 22)" open "$opened"
                assert_prop "$(full_state $SB 92 22)" waterlogged "$wl"
                SB=$((SB + 1))
            done
        done
    done
    echo "$SB x 2 display case states bound (facing x open x waterlogged)"
    # The delivered package's tags are the exact census (384 blocks, 192 items).
    cases=$(unzip -p "$PORT/bibliocraft.hmod" data/bibliocraft/tags/block/display_cases.json | jq '.values | length')
    case_items=$(unzip -p "$PORT/bibliocraft.hmod" data/bibliocraft/tags/item/display_cases.json | jq '.values | length')
    echo "display case tag entries in the delivered package: $cases blocks + $case_items items"
    [ "$cases" = 384 ] || fail "the display case block tag has $cases entries, expected 384"
    [ "$case_items" = 192 ] || fail "the display case item tag has $case_items entries, expected 192"
    ctl setblock 17 92 20 bibliocraft:red_oak_display_case >/dev/null
    ctl setblock 18 92 20 minecraft:stone >/dev/null
    ctl wait 3
    ctl command "execute in minecraft:the_end if block 17 92 20 #bibliocraft:display_cases run say TAG_DISPLAY_CASE" >/dev/null
    ctl command "execute in minecraft:the_end if block 18 92 20 #bibliocraft:display_cases run say TAG_STONE_CASE" >/dev/null
    ctl wait 3
    messages=$(ctl messages 60 | jq -r '.chat[]')
    grep -q TAG_DISPLAY_CASE <<< "$messages" || fail "the display case tag does not contain the red oak display case"
    if grep -q TAG_STONE_CASE <<< "$messages"; then
        fail "the display case tag contains plain stone"
    fi
    echo "display case tag: the red oak display case is in it, stone is not"
    # A wood type that does not exist is refused.
    if ctl give bibliocraft:red_willow_display_case 1 >/dev/null 2>&1; then
        fail "give bibliocraft:red_willow_display_case succeeded"
    fi
    ctl setblock 42 80 20 bibliocraft:red_willow_display_case >/dev/null 2>&1 || true
    [ "$(block_state 42 80 20)" = "minecraft:air" ] || fail "bibliocraft:red_willow_display_case became a block"
    echo "a display case in a wood type that does not exist is refused by give and setblock"
    # The wall case has no item: broken, it drops the floor one.
    ctl command "gamemode survival @s" >/dev/null
    ctl wait 20
    ctl command "clear @s" >/dev/null
    ctl give minecraft:iron_axe 1 >/dev/null
    ctl wait 4
    ctl select minecraft:iron_axe >/dev/null || fail "cannot select the axe"
    ctl wait 4
    # Within reach of the wall case (it is one block up and three north of the
    # barrel the menu left the player at).
    ctl command "tp @s $WDX.5 80 $((WDZ + 1)).5 180 20" >/dev/null
    ctl wait 4
    ctl look-at-block $WDX 81 $WDZ >/dev/null || true
    broken=$(ctl break $WDX 81 $WDZ) || { echo "break reply: $broken"; fail "cannot break the wall display case"; }
    echo "$broken" | jq -c '{block,drops}'
    [ "$(echo "$broken" | jq -r '.block')" = "minecraft:air" ] || fail "the wall display case did not break"
    got=$(echo "$broken" | jq -r '.drops["bibliocraft:red_oak_display_case"] // 0')
    [ "$got" -ge 1 ] || fail "the wall display case dropped $got floor display cases, expected 1"
    echo "the broken wall display case dropped its floor item"
    ctl command "gamemode creative @s" >/dev/null
    ctl wait 10
    ctl command "tp @s $((DCX + 3)).5 80 $((DCZ + 3)).5 180 20" >/dev/null
    ctl wait 4
    ctl screenshot "${SHOT_DIR:-$SCRATCH}/display-cases.png" >/dev/null 2>&1 \
        || echo "screenshot unavailable in this run (text assertions only)"

    # --------------------------------------------------- the potion shelves
    # `BCBlocks.POTION_SHELF` is a GroupedHolder over the 12 wood types: a
    # 12-slot, potion-only container (`PotionShelfBlockEntity`) whose 3 x 4
    # menu opens by a click, and a click on an accessible face and one cell
    # swaps the hand with THAT cell's slot (`PotionShelfBlock.lookingAtSlot`).
    say "the potion shelf stores potions per cell"
    PX=16
    PZ=22
    ctl command "clear @s" >/dev/null
    ctl command "tp @s $PX.5 80 $((PZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    ctl give bibliocraft:oak_potion_shelf 1 >/dev/null || fail "cannot give the oak potion shelf"
    ctl wait 4
    place_wood $PX $PZ bibliocraft:oak_potion_shelf
    assert_prop "$(full_state $PX 80 $PZ)" facing south
    echo "potion shelf placed: $(full_state $PX 80 $PZ)"
    # The cell click aims at a point ON the shelf's panel face (the cells are
    # the empty space in front of it): the ray stops on the panel and the hit
    # point is what `lookingAtSlot` reads.
    click_shelf() { # x y z
        ctl look-at "$1" "$2" "$3" >/dev/null || fail "cannot look at $1,$2,$3"
        ctl wait 2
        ctl mouse right click >/dev/null || fail "cannot right-click at $1,$2,$3"
        ctl wait 6
    }
    # An empty hand on an empty cell falls back to the menu.
    click_shelf $PX.5 80.5 $PZ.25
    ctl wait-for screen container --timeout 10 >/dev/null 2>&1 \
        || fail "no potion shelf menu opened (screen=$(ctl state | jq -r '.screen // ""'))"
    slots=$(container_slots)
    echo "potion shelf menu slots: $slots"
    [ "$slots" = 12 ] || fail "the potion shelf menu shows $slots slots, expected 12"
    # The first potion goes into slot 0 through the menu.
    ctl command "clear @s" >/dev/null
    ctl give minecraft:glass_bottle 6 >/dev/null || fail "cannot give glass bottles"
    ctl wait 4
    put_one minecraft:glass_bottle 300
    [ "$(container_item 300)" = "minecraft:glass_bottle" ] \
        || fail "slot 300 holds '$(container_item 300)', expected a glass bottle"
    echo "slot 0 (300) holds a glass bottle"
    # Upstream's slotCapacity is one: a shift-clicked stack leaves one in the
    # slot and the tick hands the rest back (slot 0 is taken, so the stack
    # lands in slot 1).
    ctl give minecraft:experience_bottle 5 >/dev/null || fail "cannot give experience bottles"
    ctl wait 4
    from=$(slot_with minecraft:experience_bottle)
    ctl click-slot "$from" shift >/dev/null || fail "cannot shift-click the bottles"
    ctl wait 20
    held=$(ctl screen | jq -r '[.slots[] | select(.slot == 301)][0].count // 0')
    echo "after a shift-click of the bottle stack, slot 301 holds $held"
    [ "$held" = 1 ] || fail "slot 301 holds '$held' bottles, expected 1 (upstream slotCapacity 1)"
    # The potion filter: a stone is handed back by the tick.
    ctl give minecraft:stone 1 >/dev/null || fail "cannot give a stone"
    ctl wait 4
    put_one minecraft:stone 302
    ctl wait 15
    [ "$(container_item 302)" = "" ] || fail "the potion shelf kept the stone in slot 302 ('$(container_item 302)')"
    echo "slot 302 is empty again: the potion shelf refused the stone"
    ctl close >/dev/null 2>&1 || true
    ctl wait 3
    # A cell click with a potion lands in THAT cell's slot, not the first one.
    ctl command "clear @s" >/dev/null
    ctl give minecraft:honey_bottle 1 >/dev/null || fail "cannot give a honey bottle"
    ctl wait 4
    ctl select minecraft:honey_bottle >/dev/null || fail "cannot select the honey bottle"
    ctl wait 4
    click_shelf $PX.8 80.8 $PZ.25
    # Reopen on an empty cell with the (now empty) hand and read the two cells.
    click_shelf $PX.5 80.5 $PZ.25
    ctl wait-for screen container --timeout 10 >/dev/null 2>&1 \
        || fail "the reopen click did not open the potion shelf menu"
    [ "$(container_item 303)" = "minecraft:honey_bottle" ] \
        || fail "the click on cell 3 landed in slot 303 as '$(container_item 303)', expected the honey bottle"
    [ "$(container_item 300)" = "minecraft:glass_bottle" ] \
        || fail "the first potion left slot 0 ('$(container_item 300)')"
    echo "the second potion landed in its clicked cell: slot 3 holds $(container_item 303), slot 0 still $(container_item 300)"
    ctl close >/dev/null 2>&1 || true
    ctl wait 3
    # A refused item in a cell click opens the menu instead of filling a slot.
    ctl command "clear @s" >/dev/null
    ctl give minecraft:stone 1 >/dev/null
    ctl wait 4
    ctl select minecraft:stone >/dev/null || fail "cannot select the stone"
    ctl wait 4
    click_shelf $PX.5 80.5 $PZ.25
    ctl wait-for screen container --timeout 10 >/dev/null 2>&1 \
        || fail "the stone cell click did not open the menu"
    [ "$(container_item 306)" = "" ] || fail "the stone landed in slot 306 ('$(container_item 306)')"
    echo "a stone cell click opens the menu instead of filling the cell"
    ctl close >/dev/null 2>&1 || true
    ctl wait 3
    # The differential: a vanilla barrel opens its 27-slot menu from the same
    # click and takes nothing out of the hand.
    BX=$((PX + 3))
    BZ=$PZ
    ctl setblock $BX 80 $BZ minecraft:barrel >/dev/null || fail "cannot set the barrel"
    ctl wait 3
    ctl command "tp @s $BX.5 80 $((BZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    ctl command "clear @s" >/dev/null
    ctl give minecraft:honey_bottle 1 >/dev/null
    ctl wait 4
    open_menu $BX 80 $BZ south
    slots=$(container_slots)
    echo "vanilla barrel menu slots from the same click: $slots"
    [ "$slots" = 27 ] || fail "the barrel menu shows $slots slots, expected 27"
    ctl close >/dev/null 2>&1 || true
    ctl wait 3
    [ "$(count_item minecraft:honey_bottle)" = 1 ] || fail "the barrel took the honey bottle"
    echo "the barrel differential: a 27-slot menu, no cell swap"
    # The delivered tags are the exact census, and live in game.
    say "the potion shelf's tags are the exact census"
    ctl command "execute in minecraft:the_end if block $PX 80 $PZ #bibliocraft:potion_shelves run say TAG_POTION_SHELF" >/dev/null
    ctl command "execute in minecraft:the_end if block $PX 80 $PZ #minecraft:mineable/axe run say TAG_POTION_SHELF_AXE" >/dev/null
    ctl wait 3
    messages=$(ctl messages 40 | jq -r '.chat[]')
    for tag in TAG_POTION_SHELF TAG_POTION_SHELF_AXE; do
        grep -q "$tag" <<< "$messages" || fail "missing tag message $tag"
    done
    potion_blocks=$(unzip -p "$PORT/bibliocraft.hmod" data/bibliocraft/tags/block/potion_shelves.json | jq '.values | length') \
        || fail "the delivered package has no potion shelf block tag"
    potion_items=$(unzip -p "$PORT/bibliocraft.hmod" data/bibliocraft/tags/item/potion_shelves.json | jq '.values | length') \
        || fail "the delivered package has no potion shelf item tag"
    potion_kinds=$(unzip -p "$PORT/bibliocraft.hmod" data/bibliocraft/tags/item/potion_shelf_potions.json | jq '.values | length') \
        || fail "the delivered package has no potion kind tag"
    echo "potion shelf tag entries in the delivered package: $potion_blocks blocks + $potion_items items, $potion_kinds potion kinds"
    [ "$potion_blocks" = 12 ] || fail "the potion shelf block tag has $potion_blocks entries, expected 12"
    [ "$potion_items" = 12 ] || fail "the potion shelf item tag has $potion_items entries, expected 12"
    [ "$potion_kinds" = 8 ] || fail "the potion kind tag has $potion_kinds entries, expected 8"
    # Every declared state binds: facing x waterlogged.
    say "the potion shelf's declared states bind"
    ctl command "tp @s 0.5 80 20.5" >/dev/null
    ctl wait 20
    SB=0
    for facing in north east south west; do
        for wl in false true; do
            ctl setblock $SB 86 21 "bibliocraft:oak_potion_shelf[facing=$facing,waterlogged=$wl]" >/dev/null \
                || fail "setblock potion shelf $facing/$wl failed"
            ctl wait 3
            assert_prop "$(full_state $SB 86 21)" facing "$facing"
            assert_prop "$(full_state $SB 86 21)" waterlogged "$wl"
            SB=$((SB + 1))
        done
    done
    echo "$SB/8 potion shelf states bound (facing x waterlogged)"
    ctl command "tp @s $((PX + 2)).5 80 $((PZ + 2)).5 135 25" >/dev/null
    ctl wait 6
    ctl screenshot "${SHOT_DIR:-$SCRATCH}/potion-shelf.png" >/dev/null 2>&1 \
        || echo "screenshot unavailable in this run (text assertions only)"

    # --------------------------------------------------------- the cookie jar
    # `BCBlocks.COOKIE_JAR` is one block: an 8-slot, cookie-only container
    # (`CookieJarBlockEntity`, capacity 1) with a menu (`CookieJarMenu`), an
    # `open` state its opener counter writes, and a comparator that answers 15
    # while it is open (`CookieJarBlock.getAnalogOutputSignal`).
    say "the cookie jar stores cookies and answers its open state"
    JX=26
    JZ=20
    ctl command "gamemode creative @s" >/dev/null
    ctl wait 4
    ctl command "clear @s" >/dev/null
    ctl command "tp @s $JX.5 80 $((JZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    ctl give bibliocraft:cookie_jar 2 >/dev/null || fail "cannot give the cookie jar"
    ctl wait 4
    place_wood $JX $JZ bibliocraft:cookie_jar
    echo "cookie jar placed: $(full_state $JX 80 $JZ)"
    assert_prop "$(full_state $JX 80 $JZ)" open false
    # A comparator reads the jar from the west and a wire carries its answer.
    ctl setblock $((JX + 1)) 80 $JZ "minecraft:comparator[facing=west]" >/dev/null \
        || fail "cannot place the cookie jar comparator"
    ctl setblock $((JX + 2)) 80 $JZ minecraft:redstone_wire >/dev/null \
        || fail "cannot place the cookie jar wire"
    ctl wait 5
    open_menu $JX 80 $JZ south
    slots=$(container_slots)
    echo "cookie jar menu slots: $slots"
    [ "$slots" = 8 ] || fail "the cookie jar menu shows $slots slots, expected 8"
    assert_prop "$(full_state $JX 80 $JZ)" open true
    echo "the jar reads open=true while its menu is open"
    ctl wait 10
    power=$(wire_power $((JX + 2)) 80 $JZ)
    echo "wire power while the jar is open: ${power:-none}"
    [ "$power" = 15 ] || fail "the open jar answered ${power:-none}, expected 15"
    # A cookie goes into slot 0 through the menu and reads back.
    ctl command "clear @s" >/dev/null
    ctl give minecraft:cookie 4 >/dev/null || fail "cannot give cookies"
    ctl wait 4
    put_one minecraft:cookie 300
    [ "$(container_item 300)" = "minecraft:cookie" ] \
        || fail "slot 300 holds '$(container_item 300)', expected a cookie"
    echo "slot 0 (300) holds a cookie"
    # Capacity one: a shift-clicked stack merges into slot 0 but the tick
    # clamps it to one item and hands the rest back.
    ctl give minecraft:cookie 5 >/dev/null || fail "cannot give more cookies"
    ctl wait 4
    from=$(slot_with minecraft:cookie)
    ctl click-slot "$from" shift >/dev/null || fail "cannot shift-click the cookies"
    ctl wait 20
    held=$(ctl screen | jq -r '[.slots[] | select(.slot == 300)][0].count // 0')
    echo "after a shift-click of the cookie stack, slot 0 holds $held"
    [ "$held" = 1 ] || fail "slot 0 holds '$held' cookies, expected 1 (upstream slotCapacity 1)"
    # The filter: a stone is handed back by the tick.
    ctl give minecraft:stone 1 >/dev/null || fail "cannot give a stone"
    ctl wait 4
    put_one minecraft:stone 301
    ctl wait 15
    [ "$(container_item 301)" = "" ] || fail "the cookie jar kept the stone in slot 301 ('$(container_item 301)')"
    echo "slot 301 is empty again: the cookie jar refused the stone"
    ctl close >/dev/null 2>&1 || true
    ctl wait 5
    assert_prop "$(full_state $JX 80 $JZ)" open false
    ctl wait 10
    power=$(wire_power $((JX + 2)) 80 $JZ)
    echo "wire power after the menu closed: ${power:-none}"
    [ "$power" = 0 ] || fail "the closed jar answered ${power:-none}, expected 0"
    # The delivered tags are the exact census, and the block tag lives in game.
    say "the cookie jar's tags are the exact census"
    ctl command "execute in minecraft:the_end if block $JX 80 $JZ #minecraft:mineable/pickaxe run say TAG_COOKIE_JAR_PICKAXE" >/dev/null
    ctl wait 3
    messages=$(ctl messages 40 | jq -r '.chat[]')
    grep -q TAG_COOKIE_JAR_PICKAXE <<< "$messages" || fail "missing tag message TAG_COOKIE_JAR_PICKAXE"
    cookie_kinds=$(unzip -p "$PORT/bibliocraft.hmod" data/bibliocraft/tags/item/cookie_jar_cookies.json | jq '.values | length') \
        || fail "the delivered package has no cookie kind tag"
    echo "cookie jar tag entries in the delivered package: $cookie_kinds cookie kinds"
    [ "$cookie_kinds" = 1 ] || fail "the cookie kind tag has $cookie_kinds entries, expected 1"
    # Every declared state binds: open x waterlogged.
    say "the cookie jar's declared states bind"
    ctl command "tp @s 0.5 80 20.5" >/dev/null
    ctl wait 20
    SB=0
    for opened in false true; do
        for wl in false true; do
            ctl setblock $((10 + SB)) 86 23 "bibliocraft:cookie_jar[open=$opened,waterlogged=$wl]" >/dev/null \
                || fail "setblock cookie jar $opened/$wl failed"
            ctl wait 3
            assert_prop "$(full_state $((10 + SB)) 86 23)" open "$opened"
            assert_prop "$(full_state $((10 + SB)) 86 23)" waterlogged "$wl"
            SB=$((SB + 1))
        done
    done
    echo "$SB/4 cookie jar states bound (open x waterlogged)"
    # The differential: a vanilla barrel opens 27 slots from the same click.
    say "a vanilla barrel is the cookie jar's differential"
    BX2=$((JX + 4))
    ctl setblock $BX2 80 $JZ minecraft:barrel >/dev/null || fail "cannot set the differential barrel"
    ctl wait 3
    ctl command "tp @s $BX2.5 80 $((JZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    open_menu $BX2 80 $JZ south
    slots=$(container_slots)
    echo "vanilla barrel menu slots from the same click: $slots"
    [ "$slots" = 27 ] || fail "the barrel menu shows $slots slots, expected 27"
    ctl close >/dev/null 2>&1 || true
    ctl wait 3
    # A broken jar spills its contents and drops itself, as any container does.
    say "a broken cookie jar spills its cookies and drops itself"
    ctl command "tp @s $JX.5 80 $((JZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    open_menu $JX 80 $JZ south
    ctl command "clear @s" >/dev/null
    ctl give minecraft:cookie 2 >/dev/null || fail "cannot give the spill cookies"
    ctl wait 4
    put_one minecraft:cookie 304
    put_one minecraft:cookie 305
    kept=$(ctl screen | jq '[.slots[] | select(.slot >= 304 and .slot <= 305 and .item == "minecraft:cookie") | .count] | add // 0')
    echo "cookies before the break: $kept"
    [ "$kept" = 2 ] || fail "the cookie jar holds $kept cookies before the break, expected 2"
    ctl close >/dev/null 2>&1 || true
    ctl wait 3
    ctl command "gamemode survival @s" >/dev/null
    ctl wait 20
    ctl command "clear @s" >/dev/null
    ctl command "kill @e[type=minecraft:item]" >/dev/null
    ctl give minecraft:iron_pickaxe 1 >/dev/null
    ctl wait 4
    ctl select minecraft:iron_pickaxe >/dev/null || fail "cannot select the pickaxe"
    ctl wait 4
    ctl look-at-block $JX 80 $JZ >/dev/null || true
    broken=$(ctl break $JX 80 $JZ) || { echo "break reply: $broken"; fail "cannot break the cookie jar"; }
    echo "$broken" | jq -c '{block,drops}'
    [ "$(echo "$broken" | jq -r '.block')" = "minecraft:air" ] || fail "the cookie jar did not break"
    [ "$(echo "$broken" | jq -r '.drops["bibliocraft:cookie_jar"] // 0')" -ge 1 ] \
        || fail "the broken cookie jar did not drop itself"
    spilled=$(echo "$broken" | jq -r '.drops["minecraft:cookie"] // 0')
    echo "cookies in the break reply: $spilled"
    [ "$spilled" -ge 2 ] || fail "the broken cookie jar spilled $spilled cookies, expected the 2 it held"
    ctl command "gamemode creative @s" >/dev/null
    ctl wait 10
    ctl command "tp @s $((JX + 2)).5 80 $((JZ + 3)).5 135 25" >/dev/null
    ctl wait 6
    ctl screenshot "${SHOT_DIR:-$SCRATCH}/cookie-jar.png" >/dev/null 2>&1 \
        || echo "screenshot unavailable in this run (text assertions only)"

    # --------------------------------------------------------- the disc racks
    # `BCBlocks.DISC_RACK`/`WALL_DISC_RACK` are one block and its wall form
    # over one 9-slot, capacity-1 container (`DiscRackBlockEntity`) with a
    # menu (`DiscRackMenu`) over the disc tag, and a click that swaps the hand
    # with the hit slot (`lookingAtSlot`).
    say "the disc rack stores discs in its hit slots"
    DX=30
    DZ=14
    ctl command "gamemode creative @s" >/dev/null
    ctl wait 4
    ctl command "clear @s" >/dev/null
    ctl command "tp @s $DX.5 80 $((DZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    ctl give bibliocraft:disc_rack 3 >/dev/null || fail "cannot give the disc rack"
    ctl wait 4
    place_wood $DX $DZ bibliocraft:disc_rack
    # The floor form faces the look clockwise (`getHorizontalDirection().getClockWise()`):
    # looking north places it east.
    assert_prop "$(full_state $DX 80 $DZ)" facing east
    echo "disc rack placed: $(full_state $DX 80 $DZ)"
    open_menu $DX 80 $DZ up
    slots=$(container_slots)
    echo "disc rack menu slots: $slots"
    [ "$slots" = 9 ] || fail "the disc rack menu shows $slots slots, expected 9"
    # A music disc goes into slot 0 through the menu and reads back.
    ctl command "clear @s" >/dev/null
    ctl give minecraft:music_disc_cat 2 >/dev/null || fail "cannot give a music disc"
    ctl wait 4
    put_one minecraft:music_disc_cat 300
    [ "$(container_item 300)" = "minecraft:music_disc_cat" ] \
        || fail "slot 300 holds '$(container_item 300)', expected a music disc"
    echo "slot 0 (300) holds a music disc"
    # A shift-clicked disc lands in the next slot (a disc is one item: the
    # capacity-1 clamp is unobservable for this family, every accepted item
    # being unstackable).
    ctl give minecraft:music_disc_13 2 >/dev/null || fail "cannot give more discs"
    ctl wait 4
    from=$(slot_with minecraft:music_disc_13)
    ctl click-slot "$from" shift >/dev/null || fail "cannot shift-click the disc"
    ctl wait 6
    held=$(ctl screen | jq -r '[.slots[] | select(.slot == 301)][0].count // 0')
    echo "after a shift-click of a disc, slot 1 holds $held"
    [ "$held" = 1 ] || fail "slot 301 holds '$held' discs, expected 1"
    # The filter: a stone is handed back by the tick.
    ctl give minecraft:stone 1 >/dev/null || fail "cannot give a stone"
    ctl wait 4
    put_one minecraft:stone 302
    ctl wait 15
    [ "$(container_item 302)" = "" ] || fail "the disc rack kept the stone in slot 302 ('$(container_item 302)')"
    echo "slot 302 is empty again: the disc rack refused the stone"
    ctl close >/dev/null 2>&1 || true
    ctl wait 3
    # A slot click lands in the hit slot: the row runs along the facing axis.
    click_rack() { # x y z
        ctl look-at "$1" "$2" "$3" >/dev/null || fail "cannot look at $1,$2,$3"
        ctl wait 2
        ctl mouse right click >/dev/null || fail "cannot right-click at $1,$2,$3"
        ctl wait 6
    }
    ctl command "clear @s" >/dev/null
    ctl give minecraft:music_disc_mall 1 >/dev/null || fail "cannot give the second disc"
    ctl wait 4
    ctl select minecraft:music_disc_mall >/dev/null || fail "cannot select the second disc"
    ctl wait 4
    click_rack ${DX}.75 80.1 ${DZ}.5
    # Reopen on an empty slot (a click on an occupied one would take it back).
    click_rack ${DX}.37 80.1 ${DZ}.5
    ctl wait-for screen container --timeout 10 >/dev/null 2>&1 \
        || fail "the reopen click did not open the disc rack menu"
    [ "$(container_item 308)" = "minecraft:music_disc_mall" ] \
        || fail "the click on the row landed in slot 308 as '$(container_item 308)', expected the mall disc"
    [ "$(container_item 300)" = "minecraft:music_disc_cat" ] \
        || fail "the first disc left slot 0 ('$(container_item 300)')"
    echo "the second disc landed in its hit slot: slot 8 holds $(container_item 308), slot 0 still $(container_item 300)"
    ctl close >/dev/null 2>&1 || true
    ctl wait 3
    # The wall form is the same item's side placement (no item of its own).
    # One block east of the floor rack: directly above it, `place` aims at the
    # rack below (a solid neighbour of the target) and its click opens the
    # floor rack's menu instead of placing (measured run 50264166881).
    say "the wall disc rack is the same item's side placement"
    DXW=$((DX + 1))
    ctl command "tp @s $DXW.5 80 $((DZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    ctl setblock $DXW 81 $((DZ - 1)) minecraft:stone >/dev/null || fail "cannot set the wall support"
    ctl wait 3
    # The clears above took the remaining racks: give one for the wall placement.
    ctl give bibliocraft:disc_rack 1 >/dev/null || fail "cannot give the wall disc rack"
    ctl wait 4
    reply=$(ctl place $DXW 81 $DZ --item bibliocraft:disc_rack 2>&1) \
        || { echo "place reply: $reply"; fail "cannot place the wall disc rack"; }
    ctl wait 5
    [ "$(block_state $DXW 81 $DZ)" = "bibliocraft:wall_disc_rack" ] \
        || fail "the side click placed '$(block_state $DXW 81 $DZ)', expected the wall disc rack"
    assert_prop "$(full_state $DXW 81 $DZ)" facing south
    echo "wall disc rack placed from a side click: $(full_state $DXW 81 $DZ)"
    open_menu $DXW 81 $DZ south
    slots=$(container_slots)
    echo "wall disc rack menu slots: $slots"
    [ "$slots" = 9 ] || fail "the wall disc rack menu shows $slots slots, expected 9"
    ctl close >/dev/null 2>&1 || true
    ctl wait 3
    # A broken wall rack drops the floor item.
    ctl command "gamemode survival @s" >/dev/null
    ctl wait 20
    ctl command "clear @s" >/dev/null
    ctl command "kill @e[type=minecraft:item]" >/dev/null
    ctl give minecraft:iron_axe 1 >/dev/null
    ctl wait 4
    ctl select minecraft:iron_axe >/dev/null || fail "cannot select the axe"
    ctl wait 4
    ctl look-at-block $DXW 81 $DZ >/dev/null || true
    broken=$(ctl break $DXW 81 $DZ) || { echo "break reply: $broken"; fail "cannot break the wall disc rack"; }
    echo "$broken" | jq -c '{block,drops}'
    [ "$(echo "$broken" | jq -r '.block')" = "minecraft:air" ] || fail "the wall disc rack did not break"
    [ "$(echo "$broken" | jq -r '.drops["bibliocraft:disc_rack"] // 0')" -ge 1 ] \
        || fail "the broken wall disc rack did not drop the floor item"
    echo "the broken wall disc rack dropped its floor item"
    ctl command "gamemode creative @s" >/dev/null
    ctl wait 10
    # Every declared state binds: facing x waterlogged on both forms.
    say "the disc rack's declared states bind"
    ctl command "tp @s 0.5 80 20.5" >/dev/null
    ctl wait 20
    SB=0
    for facing in north east south west; do
        for wl in false true; do
            ctl setblock $((20 + SB)) 86 23 "bibliocraft:disc_rack[facing=$facing,waterlogged=$wl]" >/dev/null \
                || fail "setblock disc rack $facing/$wl failed"
            ctl setblock $((20 + SB)) 86 24 "bibliocraft:wall_disc_rack[facing=$facing,waterlogged=$wl]" >/dev/null \
                || fail "setblock wall disc rack $facing/$wl failed"
            ctl wait 3
            assert_prop "$(full_state $((20 + SB)) 86 23)" facing "$facing"
            assert_prop "$(full_state $((20 + SB)) 86 23)" waterlogged "$wl"
            assert_prop "$(full_state $((20 + SB)) 86 24)" facing "$facing"
            assert_prop "$(full_state $((20 + SB)) 86 24)" waterlogged "$wl"
            SB=$((SB + 1))
        done
    done
    echo "$SB x 2 disc rack states bound (facing x waterlogged)"
    # The delivered tags are the census, and the block tag is live in game.
    say "the disc rack's tags are the exact census"
    ctl command "execute in minecraft:the_end if block $DX 80 $DZ #minecraft:mineable/axe run say TAG_DISC_RACK_AXE" >/dev/null
    ctl wait 3
    messages=$(ctl messages 40 | jq -r '.chat[]')
    grep -q TAG_DISC_RACK_AXE <<< "$messages" || fail "missing tag message TAG_DISC_RACK_AXE"
    disc_refs=$(unzip -p "$PORT/bibliocraft.hmod" data/bibliocraft/tags/item/disc_rack_discs.json | jq '.values | length') \
        || fail "the delivered package has no disc rack tag"
    disc_kinds=$(unzip -p "$PORT/bibliocraft.hmod" data/c/tags/item/music_discs.json | jq '.values | length') \
        || fail "the delivered package has no music disc tag"
    echo "disc rack tag entries in the delivered package: $disc_refs reference(s), $disc_kinds music disc kinds"
    [ "$disc_refs" = 1 ] || fail "the disc rack tag has $disc_refs entries, expected 1 (the music-disc tag)"
    [ "$disc_kinds" = 22 ] || fail "the music disc tag has $disc_kinds entries, expected the 22 vanilla discs"
    # The differential: a jukebox takes the same disc into its record slot
    # and opens no menu.
    say "a vanilla jukebox is the disc rack's differential"
    JX3=$((DX - 3))
    ctl setblock $JX3 80 $DZ minecraft:jukebox >/dev/null || fail "cannot set the differential jukebox"
    ctl wait 3
    ctl command "tp @s $JX3.5 80 $((DZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    ctl command "clear @s" >/dev/null
    ctl give minecraft:music_disc_cat 1 >/dev/null
    ctl wait 4
    ctl select minecraft:music_disc_cat >/dev/null || fail "cannot select the cat disc"
    ctl wait 2
    ctl interact $JX3 80 $DZ up >/dev/null || fail "cannot click the jukebox"
    ctl wait 5
    assert_prop "$(full_state $JX3 80 $DZ)" has_record true
    [ "$(ctl state | jq -r '.screen // "playing"')" != "container" ] \
        || fail "the jukebox opened a container menu"
    echo "the jukebox differential: no menu, the disc in its record slot"
    # A broken disc rack spills its discs and drops itself.
    say "a broken disc rack spills its discs and drops itself"
    ctl command "tp @s $DX.5 80 $((DZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    ctl command "clear @s" >/dev/null
    ctl wait 2
    click_rack ${DX}.37 80.1 ${DZ}.5
    ctl wait-for screen container --timeout 10 >/dev/null 2>&1 \
        || fail "no disc rack menu before the break"
    kept=$(ctl screen | jq '[.slots[] | select(.slot >= 300 and .slot <= 308) | select(.item != null) | .count] | add // 0')
    echo "discs before the break: $kept"
    [ "$kept" -ge 2 ] || fail "the disc rack holds $kept discs before the break, expected at least 2"
    ctl close >/dev/null 2>&1 || true
    ctl wait 3
    ctl command "gamemode survival @s" >/dev/null
    ctl wait 20
    ctl command "clear @s" >/dev/null
    ctl command "kill @e[type=minecraft:item]" >/dev/null
    ctl give minecraft:iron_axe 1 >/dev/null
    ctl wait 4
    ctl select minecraft:iron_axe >/dev/null || fail "cannot select the axe"
    ctl wait 4
    ctl look-at-block $DX 80 $DZ >/dev/null || true
    broken=$(ctl break $DX 80 $DZ) || { echo "break reply: $broken"; fail "cannot break the disc rack"; }
    echo "$broken" | jq -c '{block,drops}'
    [ "$(echo "$broken" | jq -r '.block')" = "minecraft:air" ] || fail "the disc rack did not break"
    [ "$(echo "$broken" | jq -r '.drops["bibliocraft:disc_rack"] // 0')" -ge 1 ] \
        || fail "the broken disc rack did not drop itself"
    spilled=$(echo "$broken" | jq -r '[.drops | to_entries[] | select(.key | startswith("minecraft:music_disc_")) | .value] | add // 0')
    echo "discs in the break reply: $spilled"
    [ "$spilled" -ge 2 ] || fail "the broken disc rack spilled $spilled discs, expected the 2 it held"
    ctl command "gamemode creative @s" >/dev/null
    ctl wait 10
    ctl command "tp @s $((DX + 2)).5 80 $((DZ + 3)).5 135 25" >/dev/null
    ctl wait 6
    ctl screenshot "${SHOT_DIR:-$SCRATCH}/disc-racks.png" >/dev/null 2>&1 \
        || echo "screenshot unavailable in this run (text assertions only)"

    # ------------------------------------------------------- the dinner plate
    # `BCBlocks.DINNER_PLATE` is one block-entity block (`DinnerPlateBlockEntity`,
    # one food-only slot) with a `progress` state 0..3: a food click fills an
    # empty plate, further clicks bite it, and the third bite eats the stored
    # food and empties the plate (`DinnerPlateBlock.useItemOn`).
    say "the dinner plate fills, bites and eats"
    PLX=20
    PLZ=20
    food_level() { ctl state | jq -r '.player.food'; }
    plate_item() { ctl container "$1" 80 "$2" | jq -r '.slots[0].item // ""'; }
    ctl command "gamemode creative @s" >/dev/null
    ctl wait 4
    ctl command "clear @s" >/dev/null
    ctl command "tp @s $PLX.5 80 $((PLZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    ctl give bibliocraft:dinner_plate 2 >/dev/null || fail "cannot give the dinner plate"
    ctl give minecraft:cooked_beef 3 >/dev/null || fail "cannot give cooked beef"
    ctl wait 4
    place_wood $PLX $PLZ bibliocraft:dinner_plate
    echo "dinner plate placed: $(full_state $PLX 80 $PLZ)"
    assert_num_prop "$(full_state $PLX 80 $PLZ)" progress 0
    [ -z "$(plate_item $PLX $PLZ)" ] || fail "a fresh dinner plate is not empty"
    # Its block is in the delivered pickaxe tag, live in game.
    ctl command "execute in minecraft:the_end if block $PLX 80 $PLZ #minecraft:mineable/pickaxe run say TAG_DINNER_PLATE_PICKAXE" >/dev/null
    ctl wait 3
    messages=$(ctl messages 60 | jq -r '.chat[]')
    grep -q TAG_DINNER_PLATE_PICKAXE <<< "$messages" || fail "missing tag message TAG_DINNER_PLATE_PICKAXE"
    # A non-food item is refused: the click passes and the plate stays empty.
    ctl give bibliocraft:oak_bookcase 1 >/dev/null || fail "cannot give the bookcase"
    ctl wait 3
    ctl select bibliocraft:oak_bookcase >/dev/null || fail "cannot select the bookcase"
    ctl wait 3
    ctl interact $PLX 80 $PLZ up >/dev/null || fail "cannot click the empty plate with a bookcase"
    ctl wait 5
    [ -z "$(plate_item $PLX $PLZ)" ] || fail "the dinner plate accepted a bookcase ('$(plate_item $PLX $PLZ)')"
    echo "the dinner plate refused the bookcase and stayed empty"
    # The bookcase item may have placed itself on the plate; clear the cell above.
    end "setblock $PLX 81 $PLZ minecraft:air"
    # A food click fills it with one cooked beef.
    ctl select minecraft:cooked_beef >/dev/null || fail "cannot select the cooked beef"
    ctl wait 3
    ctl interact $PLX 80 $PLZ up >/dev/null || fail "cannot click the plate with beef"
    ctl wait 5
    got=$(plate_item $PLX $PLZ)
    echo "the plate holds $got after the beef click"
    [ "$got" = "minecraft:cooked_beef" ] || fail "the plate holds '$got', expected one cooked beef"
    assert_num_prop "$(full_state $PLX 80 $PLZ)" progress 0
    # Drain the food level (survival, where food ticks) so the beef's nutrition
    # is visible, then three clicks: progress 1, 2, then 0 with the plate eaten.
    say "three bites eat the plate's food and feed the player"
    ctl command "gamemode survival @s" >/dev/null
    ctl wait 20
    ctl command "difficulty normal" >/dev/null
    ctl command "effect give @s minecraft:hunger 30 255" >/dev/null
    for _ in $(seq 1 80); do
        [ "$(food_level)" -le 14 ] && break
        ctl wait 5
    done
    ctl command "effect clear @s" >/dev/null
    for _ in $(seq 1 40); do
        sat=$(ctl state | jq -r '.player.saturation')
        awk -v s="$sat" 'BEGIN { exit !(s <= 0.001) }' && break
        ctl wait 5
    done
    ctl wait 20
    before=$(food_level)
    echo "the player's food before the bites: $before"
    [ "$before" -le 14 ] || fail "the hunger drain left $before food, expected at most 14"
    ctl command "clear @s" >/dev/null
    ctl wait 3
    for expected in 1 2 0; do
        ctl interact $PLX 80 $PLZ up >/dev/null || fail "cannot bite the plate"
        ctl wait 5
        assert_num_prop "$(full_state $PLX 80 $PLZ)" progress "$expected"
        echo "after a bite, progress=$expected"
    done
    after=$(food_level)
    echo "the player's food after the eaten beef: $after"
    [ "$after" -gt "$before" ] || fail "eating the plate's beef left the player's food at $after (was $before)"
    [ -z "$(plate_item $PLX $PLZ)" ] || fail "the eaten plate still holds '$(plate_item $PLX $PLZ)'"
    # Break it while it holds food: the plate and the stored beef both drop.
    say "a broken dinner plate drops itself and its stored food"
    ctl command "gamemode creative @s" >/dev/null
    ctl wait 4
    ctl command "clear @s" >/dev/null
    ctl give minecraft:cooked_beef 1 >/dev/null || fail "cannot give the refill beef"
    ctl wait 3
    ctl select minecraft:cooked_beef >/dev/null || fail "cannot select the refill beef"
    ctl wait 3
    ctl interact $PLX 80 $PLZ up >/dev/null || fail "cannot refill the plate"
    ctl wait 5
    [ "$(plate_item $PLX $PLZ)" = "minecraft:cooked_beef" ] || fail "the plate did not refill before the break"
    ctl command "gamemode survival @s" >/dev/null
    ctl wait 20
    ctl command "kill @e[type=minecraft:item]" >/dev/null
    ctl command "clear @s" >/dev/null
    # The plate is quartz-hard (`requires_tool`), so the break holds a pickaxe;
    # the food the plate holds is what the spill assertion is about.
    ctl give minecraft:iron_pickaxe 1 >/dev/null
    ctl wait 4
    ctl select minecraft:iron_pickaxe >/dev/null || fail "cannot select the pickaxe"
    ctl wait 4
    ctl look-at-block $PLX 80 $PLZ >/dev/null || true
    broken=$(ctl break $PLX 80 $PLZ) || { echo "break reply: $broken"; fail "cannot break the dinner plate"; }
    echo "$broken" | jq -c '{block,drops}'
    [ "$(echo "$broken" | jq -r '.block')" = "minecraft:air" ] || fail "the dinner plate did not break"
    [ "$(echo "$broken" | jq -r '.drops["bibliocraft:dinner_plate"] // 0')" -ge 1 ] \
        || fail "the broken dinner plate did not drop itself"
    [ "$(echo "$broken" | jq -r '.drops["minecraft:cooked_beef"] // 0')" -ge 1 ] \
        || fail "the broken dinner plate did not drop its stored beef"
    echo "the broken dinner plate dropped itself and its beef"
    ctl command "gamemode creative @s" >/dev/null
    ctl wait 10
    # Every declared state binds: progress x waterlogged.
    say "the dinner plate's declared states bind"
    ctl command "tp @s 0.5 80 20.5" >/dev/null
    ctl wait 20
    SB=0
    for progress in 0 1 2 3; do
        for wl in false true; do
            ctl setblock $((10 + SB)) 87 23 "bibliocraft:dinner_plate[progress=$progress,waterlogged=$wl]" >/dev/null \
                || fail "setblock dinner plate $progress/$wl failed"
            ctl wait 3
            assert_num_prop "$(full_state $((10 + SB)) 87 23)" progress "$progress"
            assert_prop "$(full_state $((10 + SB)) 87 23)" waterlogged "$wl"
            SB=$((SB + 1))
        done
    done
    echo "$SB/8 dinner plate states bound (progress x waterlogged)"
    # The differential: a vanilla composter's `level` is a compost fill, not a
    # bite counter - it has no `progress` property at all.
    say "a vanilla composter is the dinner plate's differential"
    CX2=$((PLX + 3))
    ctl setblock $CX2 80 $PLZ minecraft:composter >/dev/null || fail "cannot set the differential composter"
    ctl wait 3
    if ctl setblock $CX2 80 $PLZ "minecraft:composter[progress=1]" >/dev/null 2>&1; then
        fail "the vanilla composter accepted progress=1"
    fi
    composter=$(full_state $CX2 80 $PLZ)
    echo "the composter reads: $composter"
    case "$composter" in *progress=*) fail "the composter carries a progress property" ;; esac
    assert_num_prop "$composter" level 0
    echo "the composter differential: no progress property, level is a compost fill"
    ctl command "tp @s $((PLX + 2)).5 80 $((PLZ + 3)).5 135 25" >/dev/null
    ctl wait 6
    ctl screenshot "${SHOT_DIR:-$SCRATCH}/dinner-plate.png" >/dev/null 2>&1 \
        || echo "screenshot unavailable in this run (text assertions only)"

    # ---------------------------------------------------- the sword pedestal
    # `BCBlocks.SWORD_PEDESTAL` is one block-entity block
    # (`SwordPedestalBlockEntity`, one sword-only slot): a click from any face
    # but the bottom swaps the hand with that slot
    # (`BCFacingInteractibleBlock.useItemOn`), a comparator answers 15 while it
    # holds a sword, and it opens no menu. Upstream also mends a stored
    # enchanted sword from nearby XP orbs; that tick is not ported (notes).
    say "the sword pedestal stores swords by click"
    SWX=28
    SWZ=22
    pedestal_item() { ctl container "$1" 80 "$2" | jq -r '.slots[0].item // ""'; }
    ctl command "gamemode creative @s" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl command "tp @s $SWX.5 80 $((SWZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    end "fill $((SWX - 1)) 80 $((SWZ - 1)) $((SWX + 2)) 80 $((SWZ + 1)) minecraft:air"
    ctl give bibliocraft:sword_pedestal 2 >/dev/null || fail "cannot give the sword pedestal"
    ctl give minecraft:diamond_sword 1 >/dev/null || fail "cannot give the diamond sword"
    ctl give minecraft:stone 1 >/dev/null || fail "cannot give the stone"
    ctl wait 4
    place_wood $SWX $SWZ bibliocraft:sword_pedestal
    echo "sword pedestal placed: $(full_state $SWX 80 $SWZ)"
    [ -z "$(pedestal_item $SWX $SWZ)" ] || fail "a fresh sword pedestal is not empty"
    # Its block is in the delivered pickaxe tag, live in game.
    ctl command "execute in minecraft:the_end if block $SWX 80 $SWZ #minecraft:mineable/pickaxe run say TAG_SWORD_PEDESTAL_PICKAXE" >/dev/null
    ctl wait 3
    messages=$(ctl messages 60 | jq -r '.chat[]')
    grep -q TAG_SWORD_PEDESTAL_PICKAXE <<< "$messages" || fail "missing tag message TAG_SWORD_PEDESTAL_PICKAXE"
    # A diamond sword goes in by click and reads back from the block.
    ctl select minecraft:diamond_sword >/dev/null || fail "cannot select the diamond sword"
    ctl wait 3
    ctl interact $SWX 80 $SWZ up >/dev/null || fail "cannot click the pedestal with the sword"
    ctl wait 5
    got=$(pedestal_item $SWX $SWZ)
    echo "the pedestal holds '$got' after the sword click"
    [ "$got" = "minecraft:diamond_sword" ] || fail "the pedestal holds '$got', expected the diamond sword"
    # A comparator beside it answers 15 while it holds the sword (the tick's
    # cache reaches the wire), 0 once the empty hand takes it back.
    ctl setblock $((SWX + 1)) 80 $SWZ "minecraft:comparator[facing=west]" >/dev/null || fail "cannot place the pedestal comparator"
    ctl setblock $((SWX + 2)) 80 $SWZ minecraft:redstone_wire >/dev/null || fail "cannot place the pedestal wire"
    ctl wait 20
    power=$(wire_power $((SWX + 2)) 80 $SWZ)
    echo "wire power with a sword in the pedestal: ${power:-none}"
    [ "$power" = 15 ] || fail "the pedestal answered ${power:-none} with a sword, expected 15"
    # The empty hand takes it back.
    ctl interact $SWX 80 $SWZ up >/dev/null || fail "cannot click the pedestal with an empty hand"
    ctl wait 5
    [ -z "$(pedestal_item $SWX $SWZ)" ] || fail "the empty-hand click left '$(pedestal_item $SWX $SWZ)' in the pedestal"
    [ "$(count_item minecraft:diamond_sword)" = 1 ] || fail "the sword did not come back to the inventory"
    echo "the empty-hand click returned the sword and emptied the slot"
    ctl wait 20
    power=$(wire_power $((SWX + 2)) 80 $SWZ)
    echo "wire power after the sword was taken back: ${power:-none}"
    [ "$power" = 0 ] || fail "the pedestal answered ${power:-none} empty, expected 0"
    ctl setblock $((SWX + 2)) 80 $SWZ minecraft:air >/dev/null
    # A stone is refused: the slot stays empty and the hand keeps it.
    ctl select minecraft:stone >/dev/null || fail "cannot select the stone"
    ctl wait 3
    ctl interact $SWX 80 $SWZ up >/dev/null || fail "cannot click the pedestal with the stone"
    ctl wait 5
    [ -z "$(pedestal_item $SWX $SWZ)" ] || fail "the sword pedestal accepted a stone"
    [ "$(count_item minecraft:stone)" = 1 ] || fail "the stone left the hand on a refused click"
    echo "the stone click is refused: the slot stays empty and the stone stays in hand"
    # The container differential: a vanilla barrel keeps the same stone. (The
    # brief named an item frame; ctl lists no item-frame entity id at this pin,
    # so a barrel is the vanilla container the differential reads.)
    ctl setblock $((SWX + 2)) 80 $SWZ minecraft:barrel >/dev/null || fail "cannot set the differential barrel"
    ctl wait 3
    open_menu $((SWX + 2)) 80 $SWZ south
    put_one minecraft:stone 300
    [ "$(container_item 300)" = "minecraft:stone" ] || fail "the barrel did not keep the stone"
    ctl close >/dev/null 2>&1 || true
    echo "the barrel differential keeps the stone the pedestal refuses"
    # Store the sword again and break it in survival: the pedestal and the
    # sword both drop.
    say "a broken sword pedestal drops itself and its sword"
    ctl command "gamemode creative @s" >/dev/null
    ctl wait 4
    ctl command "clear @s" >/dev/null
    ctl give minecraft:diamond_sword 1 >/dev/null || fail "cannot give the sword before the break"
    ctl wait 4
    ctl select minecraft:diamond_sword >/dev/null || fail "cannot select the sword before the break"
    ctl wait 3
    ctl interact $SWX 80 $SWZ up >/dev/null || fail "cannot store the sword before the break"
    ctl wait 5
    [ "$(pedestal_item $SWX $SWZ)" = "minecraft:diamond_sword" ] || fail "the pedestal did not hold the sword before the break"
    ctl command "gamemode survival @s" >/dev/null
    ctl wait 20
    ctl command "kill @e[type=minecraft:item]" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl give minecraft:iron_pickaxe 1 >/dev/null
    ctl wait 4
    ctl select minecraft:iron_pickaxe >/dev/null || fail "cannot select the pickaxe"
    ctl wait 4
    ctl look-at-block $SWX 80 $SWZ >/dev/null || true
    broken=$(ctl break $SWX 80 $SWZ) || { echo "break reply: $broken"; fail "cannot break the sword pedestal"; }
    echo "$broken" | jq -c '{block,drops}'
    [ "$(echo "$broken" | jq -r '.block')" = "minecraft:air" ] || fail "the sword pedestal did not break"
    [ "$(echo "$broken" | jq -r '.drops["bibliocraft:sword_pedestal"] // 0')" -ge 1 ] \
        || fail "the broken sword pedestal did not drop itself"
    [ "$(echo "$broken" | jq -r '.drops["minecraft:diamond_sword"] // 0')" -ge 1 ] \
        || fail "the broken sword pedestal did not drop its stored sword"
    echo "the broken sword pedestal dropped itself and its sword"
    ctl command "gamemode creative @s" >/dev/null
    ctl wait 10
    # Every declared state binds: facing x waterlogged.
    say "the sword pedestal's declared states bind"
    ctl command "tp @s 0.5 80 2.5" >/dev/null
    ctl wait 20
    SB=0
    for facing in north east south west; do
        for wl in false true; do
            ctl setblock $((10 + SB)) 87 23 "bibliocraft:sword_pedestal[facing=$facing,waterlogged=$wl]" >/dev/null \
                || fail "setblock sword pedestal $facing/$wl failed"
            ctl wait 3
            assert_prop "$(full_state $((10 + SB)) 87 23)" facing "$facing"
            assert_prop "$(full_state $((10 + SB)) 87 23)" waterlogged "$wl"
            SB=$((SB + 1))
        done
    done
    echo "$SB/8 sword pedestal states bound (facing x waterlogged)"
    ctl command "tp @s $((SWX - 1)).5 80 $((SWZ + 2)).5 135 25" >/dev/null
    ctl wait 6
    ctl screenshot "${SHOT_DIR:-$SCRATCH}/sword-pedestal.png" >/dev/null 2>&1 \
        || echo "screenshot unavailable in this run (text assertions only)"

fi

# ---------------------------------------------------------------- the clocks
say "the clocks: the fancy, wall and grandfather forms read the day time"
CLX=0
CLZ=14
clock_reply() { # pos-x pos-y pos-z [subcommand words...]
    local px=$1 py=$2 pz=$3
    shift 3
    local before got attempt
    before=$(ctl events --since 18446744073709551615 2>/dev/null | jq -r '.last // 0')
    ctl chat "/bibliocraft clock $px $py $pz $*" >/dev/null 2>&1 || true
    got=""
    for attempt in $(seq 1 20); do
        ctl wait 3 >/dev/null
        got=$(ctl events --since "$before" 2>/dev/null || true)
        case "$got" in *"BIBLIO_CLOCK"*) break ;; esac
    done
    echo "$got" | jq -r '[.events[]? | select(.event == "chat") | .text] | join(" / ")' 2>/dev/null
}
clock_field() { echo "$1" | grep -o "\\b$2=[^ ,]*" | head -1 | cut -d= -f2; }
hands_eq() { awk -v a="$1" -v b="$2" 'BEGIN { exit !(a == b) }'; }
sound_sum() { echo "$1" | awk -F/ '{ print $1 + $2 }'; }

ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "tp @s $CLX.5 80 $((CLZ + 2)).5 180 20" >/dev/null
ctl wait 4
ctl give bibliocraft:oak_fancy_clock 1 >/dev/null || fail "cannot give the oak fancy clock"
ctl wait 3
reply=$(ctl place $CLX 80 $CLZ --item bibliocraft:oak_fancy_clock 2>&1) \
    || { echo "place reply: $reply"; fail "cannot place the fancy clock"; }
ctl wait 5
[ "$(block_state $CLX 80 $CLZ)" = "bibliocraft:oak_fancy_clock" ] \
    || fail "the fancy clock is not at $CLX,80,$CLZ: $(block_state $CLX 80 $CLZ)"
echo "fancy clock placed: $(full_state $CLX 80 $CLZ)"
ctl command "execute in minecraft:the_end if block $CLX 80 $CLZ #bibliocraft:fancy_clocks run say TAG_CLOCK" >/dev/null
# The day time is frozen so each readout is exact.
ctl command "gamerule advance_time false" >/dev/null
ctl wait 3
for t in 9000 18000 6000 3000; do
    ctl command "time set $t" >/dev/null
    ctl wait 4
    reply=$(clock_reply $CLX 80 $CLZ)
    echo "clock readout at $t: $reply"
    got=$(clock_field "$reply" time)
    [ "$got" = "$t" ] || fail "the clock read time $got, expected $t ('$reply')"
    eval "hands_$t=$(clock_field "$reply" hands)"
    eval "hour_$t=$(clock_field "$reply" hour)"
done
[ "$hour_18000" = "0" ] || fail "the clock read hour $hour_18000 at midnight"
[ "$hour_6000" = "12" ] || fail "the clock read hour $hour_6000 at noon"
hands_eq "$hands_6000" 0 || fail "the noon hands read $hands_6000, expected 0"
hands_eq "$hands_3000" -270 || fail "the 3000 hands read $hands_3000, expected -270"
hands_eq "$hands_18000" "$hands_6000" \
    || fail "the 12-hour face should repeat at midnight and noon ($hands_18000 vs $hands_6000)"
echo "clock hands follow the time: midnight $hands_18000, noon $hands_6000 (a 12-hour face repeats), 3000 $hands_3000"
# The ticking sound: every 20 ticks while time advances.
ctl command "time set 100" >/dev/null
ctl command "gamerule advance_time true" >/dev/null
ctl wait 3
sounds_before=$(sound_sum "$(clock_field "$(clock_reply $CLX 80 $CLZ)" sounds)")
ctl wait 25
sounds_after=$(sound_sum "$(clock_field "$(clock_reply $CLX 80 $CLZ)" sounds)")
[ "$sounds_after" -gt "$sounds_before" ] \
    || fail "the clock played no tick/tock while time advanced ($sounds_before -> $sounds_after)"
echo "clock ticking sounds: $sounds_before -> $sounds_after"
# A 12:00 trigger chimes and pulses the redstone while the time stands on it.
ctl command "gamerule advance_time false" >/dev/null
ctl command "time set 6001" >/dev/null
ctl wait 3
reply=$(clock_reply $CLX 80 $CLZ trigger 12 0 true true)
echo "clock trigger added: $reply"
[ "$(clock_field "$reply" triggers)" = "1" ] || fail "the trigger was not stored: '$reply'"
ctl setblock $((CLX + 1)) 80 $CLZ "minecraft:comparator[facing=west]" >/dev/null || fail "cannot place the clock comparator"
ctl setblock $((CLX + 2)) 80 $CLZ minecraft:redstone_wire >/dev/null || fail "cannot place the clock wire"
ctl wait 3
ctl command "time set 6000" >/dev/null
ctl wait 6
[ "$(wire_power $((CLX + 2)) 80 $CLZ)" = "15" ] \
    || fail "the powered clock did not drive its comparator (wire $(wire_power $((CLX + 2)) 80 $CLZ))"
reply=$(clock_reply $CLX 80 $CLZ)
echo "clock readout while the trigger holds: $reply"
[ "$(clock_field "$reply" powered)" = "true" ] \
    || fail "the clock did not read powered while the trigger matched ('$reply')"
[ "$(clock_field "$reply" sounds | cut -d/ -f3)" -gt 0 ] || fail "the clock trigger did not chime ('$reply')"
ctl command "time set 6001" >/dev/null
ctl wait 6
[ "$(wire_power $((CLX + 2)) 80 $CLZ)" = "0" ] \
    || fail "the clock stayed powered after the trigger time passed (wire $(wire_power $((CLX + 2)) 80 $CLZ))"
echo "clock trigger: chime + comparator 15 while it matched, 0 after it passed"
# The wall form places from a side click with the same item.
ctl command "clear @s" >/dev/null
ctl give bibliocraft:oak_fancy_clock 1 >/dev/null || fail "cannot give the second fancy clock"
ctl setblock $((CLX + 3)) 81 $((CLZ - 1)) minecraft:stone >/dev/null || fail "cannot set the wall clock support"
ctl command "tp @s $((CLX + 3)).5 80 $((CLZ + 2)).5 180 20" >/dev/null
ctl wait 4
reply=$(ctl place $((CLX + 3)) 81 $CLZ --item bibliocraft:oak_fancy_clock 2>&1) \
    || { echo "place reply: $reply"; fail "cannot place the wall clock"; }
ctl wait 5
[ "$(block_state $((CLX + 3)) 81 $CLZ)" = "bibliocraft:oak_wall_fancy_clock" ] \
    || fail "the side click placed '$(block_state $((CLX + 3)) 81 $CLZ)', expected the wall clock"
assert_prop "$(full_state $((CLX + 3)) 81 $CLZ)" facing south
echo "wall clock placed from a side click: $(full_state $((CLX + 3)) 81 $CLZ)"
# The grandfather clock is two blocks; the upper half carries the clock.
ctl command "clear @s" >/dev/null
ctl give bibliocraft:oak_grandfather_clock 1 >/dev/null || fail "cannot give the grandfather clock"
ctl command "tp @s $((CLX + 5)).5 80 $((CLZ + 2)).5 180 20" >/dev/null
ctl wait 4
reply=$(ctl place $((CLX + 5)) 80 $CLZ --item bibliocraft:oak_grandfather_clock 2>&1) \
    || { echo "place reply: $reply"; fail "cannot place the grandfather clock"; }
ctl wait 5
[ "$(block_state $((CLX + 5)) 80 $CLZ)" = "bibliocraft:oak_grandfather_clock" ] \
    || fail "the grandfather clock lower half is not placed: $(block_state $((CLX + 5)) 80 $CLZ)"
[ "$(block_state $((CLX + 5)) 81 $CLZ)" = "bibliocraft:oak_grandfather_clock" ] \
    || fail "the grandfather clock upper half is not placed: $(block_state $((CLX + 5)) 81 $CLZ)"
assert_prop "$(full_state $((CLX + 5)) 80 $CLZ)" half lower
assert_prop "$(full_state $((CLX + 5)) 81 $CLZ)" half upper
ctl command "execute in minecraft:the_end if block $((CLX + 5)) 81 $CLZ #bibliocraft:grandfather_clocks run say TAG_GRANDFATHER" >/dev/null
reply=$(clock_reply $((CLX + 5)) 80 $CLZ)
echo "grandfather clock readout: $reply"
[ -n "$(clock_field "$reply" time)" ] || fail "the grandfather clock has no time readout ('$reply')"
ctl wait 3
messages=$(ctl messages 200 | jq -r '.chat[]')
for tag in TAG_CLOCK TAG_GRANDFATHER; do
    grep -q "$tag" <<< "$messages" || fail "missing clock tag message $tag"
done
ctl command "gamemode survival @s" >/dev/null
ctl wait 20
ctl command "kill @e[type=minecraft:item]" >/dev/null
ctl command "clear @s" >/dev/null
ctl give minecraft:iron_axe 1 >/dev/null
ctl wait 4
ctl select minecraft:iron_axe >/dev/null || fail "cannot select the axe"
ctl wait 3
ctl look-at-block $((CLX + 5)) 80 $CLZ >/dev/null || true
broken=$(ctl break $((CLX + 5)) 80 $CLZ) || { echo "break reply: $broken"; fail "cannot break the grandfather clock"; }
echo "$broken" | jq -c '{block,drops}'
[ "$(block_state $((CLX + 5)) 80 $CLZ)" = "minecraft:air" ] || fail "the grandfather lower half survived"
[ "$(block_state $((CLX + 5)) 81 $CLZ)" = "minecraft:air" ] || fail "the grandfather upper half survived the lower break"
[ "$(echo "$broken" | jq -r '.drops["bibliocraft:oak_grandfather_clock"] // 0')" -ge 1 ] \
    || fail "the broken grandfather clock did not drop itself"
echo "the grandfather clock drops itself when its lower half breaks"
# The wall clock's table drops the fancy item (it has no item of its own).
ctl command "tp @s $((CLX + 3)).5 80 $((CLZ + 2)).5 180 20" >/dev/null
ctl wait 4
ctl look-at-block $((CLX + 3)) 81 $CLZ >/dev/null || true
broken=$(ctl break $((CLX + 3)) 81 $CLZ) || { echo "break reply: $broken"; fail "cannot break the wall clock"; }
echo "$broken" | jq -c '{block,drops}'
[ "$(echo "$broken" | jq -r '.drops["bibliocraft:oak_fancy_clock"] // 0')" -ge 1 ] \
    || fail "the broken wall clock did not drop the fancy clock item"
echo "the wall clock drops the fancy clock item"
ctl command "gamemode creative @s" >/dev/null
ctl wait 5
# The differential: the vanilla clock item places no block.
say "the vanilla clock item places no block (the differential)"
ctl command "clear @s" >/dev/null
ctl give minecraft:clock 1 >/dev/null
ctl command "tp @s $((CLX + 7)).5 80 $((CLZ + 2)).5 180 20" >/dev/null
ctl wait 4
ctl place $((CLX + 7)) 80 $CLZ --item minecraft:clock >/dev/null 2>&1 || true
ctl wait 4
[ "$(block_state $((CLX + 7)) 80 $CLZ)" = "minecraft:air" ] \
    || fail "the vanilla clock item placed $(block_state $((CLX + 7)) 80 $CLZ)"
echo "the vanilla clock item placed nothing"
# Every declared state binds: facing x waterlogged on the fancy and wall
# clocks, facing x half on the grandfather. A `powered=true` set by hand has no
# pulse behind it and the clock's tick clears it.
say "the clocks' declared states bind"
idx=0
for facing in north east south west; do
    for wl in false true; do
        ctl setblock 18 87 $((10 + idx)) "bibliocraft:oak_fancy_clock[facing=$facing,powered=false,waterlogged=$wl]" >/dev/null \
            || fail "setblock fancy clock $facing/$wl failed"
        ctl wait 3 >/dev/null
        assert_prop "$(full_state 18 87 $((10 + idx)))" facing "$facing"
        assert_prop "$(full_state 18 87 $((10 + idx)))" waterlogged "$wl"
        idx=$((idx + 1))
    done
done
echo "8 fancy clock states bound (facing x waterlogged)"
idx=0
for facing in north east south west; do
    for half in lower upper; do
        ctl setblock 19 87 $((10 + idx)) "bibliocraft:oak_grandfather_clock[facing=$facing,half=$half,powered=false,waterlogged=false]" >/dev/null \
            || fail "setblock grandfather clock $facing/$half failed"
        ctl wait 3 >/dev/null
        assert_prop "$(full_state 19 87 $((10 + idx)))" facing "$facing"
        assert_prop "$(full_state 19 87 $((10 + idx)))" half "$half"
        idx=$((idx + 1))
    done
done
echo "8 grandfather clock states bound (facing x half)"
idx=0
for facing in north east south west; do
    for wl in false true; do
        ctl setblock 20 87 $((10 + idx)) "bibliocraft:oak_wall_fancy_clock[facing=$facing,powered=false,waterlogged=$wl]" >/dev/null \
            || fail "setblock wall clock $facing/$wl failed"
        ctl wait 3 >/dev/null
        assert_prop "$(full_state 20 87 $((10 + idx)))" facing "$facing"
        assert_prop "$(full_state 20 87 $((10 + idx)))" waterlogged "$wl"
        idx=$((idx + 1))
    done
done
echo "8 wall clock states bound (facing x waterlogged)"
ctl setblock 18 87 22 "bibliocraft:oak_fancy_clock[facing=north,powered=true,waterlogged=false]" >/dev/null \
    || fail "cannot set a powered fancy clock"
ctl wait 5
assert_prop "$(full_state 18 87 22)" powered false
echo "a hand-set powered=true is cleared by the clock's tick (no pulse behind it)"
FANCY_TAG=$(unzip -p "$PORT/bibliocraft.hmod" data/bibliocraft/tags/block/fancy_clocks.json | jq '.values | length') \
    || fail "the delivered package has no fancy clock tag"
GRANDFATHER_TAG=$(unzip -p "$PORT/bibliocraft.hmod" data/bibliocraft/tags/block/grandfather_clocks.json | jq '.values | length') \
    || fail "the delivered package has no grandfather clock tag"
[ "$FANCY_TAG" = 24 ] || fail "the delivered fancy clock tag counts $FANCY_TAG, expected 24"
[ "$GRANDFATHER_TAG" = 12 ] || fail "the delivered grandfather clock tag counts $GRANDFATHER_TAG, expected 12"
echo "clock tags: $FANCY_TAG fancy blocks, $GRANDFATHER_TAG grandfather blocks"
ctl screenshot "${SHOT_DIR:-$SCRATCH}/clocks.png" >/dev/null 2>&1 \
    || echo "screenshot unavailable in this run (text assertions only)"

# --------------------------------------------------------------- the typewriter
say "the typewriter: paper in, a typed page out, the page clones, a lectern does not"
TWX=0
TWZ=18
typewriter_reply() { # pos-x pos-y pos-z [subcommand words...]
    local px=$1 py=$2 pz=$3
    shift 3
    local before got attempt
    before=$(ctl events --since 18446744073709551615 2>/dev/null | jq -r '.last // 0')
    ctl chat "/bibliocraft typewriter $px $py $pz $*" >/dev/null 2>&1 || true
    got=""
    for attempt in $(seq 1 20); do
        ctl wait 3 >/dev/null
        got=$(ctl events --since "$before" 2>/dev/null || true)
        case "$got" in *"BIBLIO_TYPEWRITER"*) break ;; esac
    done
    echo "$got" | jq -r '[.events[]? | select(.event == "chat") | .text] | join(" / ")' 2>/dev/null
}
typewriter_field() { echo "$1" | grep -o "\\b$2=[^ ,]*" | head -1 | cut -d= -f2; }

ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "tp @s $TWX.5 80 $((TWZ + 2)).5 180 20" >/dev/null
ctl wait 4
ctl give bibliocraft:typewriter 1 >/dev/null || fail "cannot give the typewriter"
ctl give minecraft:paper 5 >/dev/null || fail "cannot give paper"
ctl wait 3
reply=$(ctl place $TWX 80 $TWZ --item bibliocraft:typewriter 2>&1) \
    || { echo "place reply: $reply"; fail "cannot place the typewriter"; }
ctl wait 5
[ "$(block_state $TWX 80 $TWZ)" = "bibliocraft:typewriter" ] \
    || fail "the typewriter is not at $TWX,80,$TWZ: $(block_state $TWX 80 $TWZ)"
echo "typewriter placed: $(full_state $TWX 80 $TWZ)"
assert_num_prop "$(full_state $TWX 80 $TWZ)" paper 0
# Paper goes in by the paper click (`TypewriterBlock.useItemOn`).
ctl select minecraft:paper >/dev/null || fail "cannot select paper"
ctl wait 2
ctl interact $TWX 80 $TWZ up >/dev/null || fail "the paper click on the typewriter failed"
ctl wait 4
reply=$(typewriter_reply $TWX 80 $TWZ)
echo "typewriter readout after the paper: $reply"
[ "$(typewriter_field "$reply" input)" = "minecraft:paperx1" ] \
    || fail "the typewriter did not take the paper ('$reply')"
# Fourteen typed lines complete a page (`TypewriterPage.MAX_LINES`): the page
# item lands in the output slot, one paper is consumed and the page resets.
ctl command "clear @s" >/dev/null
ctl wait 2
for index in $(seq 0 13); do
    reply=$(typewriter_reply $TWX 80 $TWZ write LINE$index)
    case "$reply" in *"BIBLIO_TYPEWRITER"*) ;; *) fail "the write $index got no readout ('$reply')" ;; esac
done
reply=$(typewriter_reply $TWX 80 $TWZ)
echo "typewriter readout after fourteen lines: $reply"
[ "$(typewriter_field "$reply" output)" = "bibliocraft:typewriter_pagex1" ] \
    || fail "the completed page is not in the output slot ('$reply')"
[ "$(typewriter_field "$reply" line)" = "0" ] || fail "the page did not reset ('$reply')"
[ "$(typewriter_field "$reply" input)" = "none" ] || fail "the completion did not consume the paper ('$reply')"
assert_num_prop "$(full_state $TWX 80 $TWZ)" paper 0
# The empty hand takes the page (`takeOutput`).
ctl interact $TWX 80 $TWZ up >/dev/null || fail "the take click on the typewriter failed"
ctl wait 4
[ "$(count_item bibliocraft:typewriter_page)" = 1 ] \
    || fail "the taken page is not in the inventory ($(count_item bibliocraft:typewriter_page))"
echo "the taken page is in the inventory"
# The page clones: one written page plus three paper stacks copies it three
# times, carrying its text (`TypewriterPageCloningRecipe`).
CTX=$((TWX + 3))
ctl command "tp @s $CTX.5 80 $((TWZ + 2)).5 180 20" >/dev/null
ctl setblock $CTX 80 $TWZ minecraft:crafting_table >/dev/null || fail "cannot set the crafting table"
ctl give minecraft:paper 3 >/dev/null || fail "cannot give the cloning paper"
ctl wait 4
ctl interact $CTX 80 $TWZ up >/dev/null || fail "cannot open the crafting table"
ctl wait 5
ctl screen | jq -e '.slots' >/dev/null || fail "the crafting table did not open"
put_one bibliocraft:typewriter_page 100
put_one minecraft:paper 101
put_one minecraft:paper 102
put_one minecraft:paper 103
result=$(ctl screen | jq -c '[.slots[] | select(.slot == 200)][0] // {}')
echo "typewriter page cloning result: $result"
[ "$(echo "$result" | jq -r '.item // ""')" = "bibliocraft:typewriter_page" ] \
    || fail "the cloning recipe produced no page: $result"
[ "$(echo "$result" | jq -r '.count // 0')" = 3 ] \
    || fail "the cloning recipe produced $(echo "$result" | jq -r '.count // 0') copies, expected 3: $result"
echo "$result" | jq -r '.components // ""' | grep -q LINE0 \
    || fail "the cloned page does not carry the typed lines: $result"
ctl click-slot 200 >/dev/null || fail "cannot take the cloning result"
ctl wait 2
# A page stacks to one, so the three-copy result deposits one per slot.
for attempt in 1 2 3 4; do
    free=$(ctl screen | jq -r '[.slots[] | select(.slot >= 9 and .slot < 36) | select(.item == null)][0].slot // ""')
    if [ -n "$free" ]; then ctl click-slot "$free" >/dev/null; fi
    ctl wait 2
done
[ "$(count_item bibliocraft:typewriter_page)" -ge 3 ] \
    || fail "the cloned pages are not in the inventory ($(count_item bibliocraft:typewriter_page))"
echo "the cloning recipe copied the page three times with its typed lines"
ctl close >/dev/null 2>&1 || true
ctl wait 3
# The differential: a vanilla lectern holds a written book but copies nothing.
LTX=$((TWX + 6))
ctl command "clear @s" >/dev/null
ctl command "tp @s $LTX.5 80 $((TWZ + 2)).5 180 20" >/dev/null
ctl setblock $LTX 80 $TWZ minecraft:lectern >/dev/null || fail "cannot set the lectern"
ctl give minecraft:written_book 1 >/dev/null || fail "cannot give the written book"
ctl wait 4
pages_before=$(count_item bibliocraft:typewriter_page)
ctl select minecraft:written_book >/dev/null || fail "cannot select the written book"
ctl interact $LTX 80 $TWZ up >/dev/null || fail "the lectern click failed"
ctl wait 6
assert_prop "$(full_state $LTX 80 $TWZ)" has_book true
[ "$(count_item bibliocraft:typewriter_page)" = "$pages_before" ] \
    || fail "the vanilla lectern produced a typewriter page"
echo "the vanilla lectern holds the book but copies nothing ($pages_before pages before and after)"
# 8 paper stages bind (the facing and waterlogged spaces are bound above for
# other facing families; one facing cycle is read back too).
say "the typewriter's declared states bind"
for index in $(seq 0 7); do
    ctl setblock 18 88 $((10 + index)) "bibliocraft:typewriter[facing=north,paper=$index,waterlogged=false]" >/dev/null \
        || fail "setblock typewriter paper=$index failed"
    ctl wait 3 >/dev/null
    assert_num_prop "$(full_state 18 88 $((10 + index)))" paper "$index"
done
echo "8 paper stages bound"
idx=0
for facing in north east south west; do
    ctl setblock 19 88 $((10 + idx)) "bibliocraft:typewriter[facing=$facing,paper=0,waterlogged=true]" >/dev/null \
        || fail "setblock typewriter facing=$facing failed"
    ctl wait 3 >/dev/null
    assert_prop "$(full_state 19 88 $((10 + idx)))" facing "$facing"
    assert_prop "$(full_state 19 88 $((10 + idx)))" waterlogged true
    idx=$((idx + 1))
done
echo "4 facing x waterlogged states bound"
TYPEWRITER_TAG=$(unzip -p "$PORT/bibliocraft.hmod" data/bibliocraft/tags/block/typewriters.json | jq '.values | length') \
    || fail "the delivered package has no typewriter tag"
[ "$TYPEWRITER_TAG" = 17 ] || fail "the delivered typewriter tag counts $TYPEWRITER_TAG, expected 17"
echo "typewriter tag: $TYPEWRITER_TAG blocks"
ctl screenshot "${SHOT_DIR:-$SCRATCH}/typewriters.png" >/dev/null 2>&1 \
    || echo "screenshot unavailable in this run (text assertions only)"

# ---------------------------------------------------------- the printing table
# `BCBlocks.PRINTING_TABLE`/`IRON_PRINTING_TABLE` share one block entity
# (`PrintingTableBlockEntity`), an 11-slot menu (`PrintingTableMenu`) and the
# page-binding recipe (`#c:leathers` + written typewriter pages -> a written
# book over 200 ticks, `PrintingTableBindingTypewriterPagesRecipe`).
say "the printing table binds written pages and leather into a written book"
PBX=2
PBZ=22
printing_reply() { # pos-x pos-y pos-z
    local px=$1 py=$2 pz=$3 before got attempt
    before=$(ctl events --since 18446744073709551615 2>/dev/null | jq -r '.last // 0')
    ctl chat "/bibliocraft printing_table $px $py $pz" >/dev/null 2>&1 || true
    got=""
    for attempt in $(seq 1 20); do
        ctl wait 3 >/dev/null
        got=$(ctl events --since "$before" 2>/dev/null || true)
        case "$got" in *"BIBLIO_PRINTING"*) break ;; esac
    done
    echo "$got" | jq -r '[.events[]? | select(.event == "chat") | .text] | join(" / ")' 2>/dev/null
}
ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s" >/dev/null
end "fill $PBX 80 $PBZ $PBX 81 $PBZ minecraft:air"
ctl command "tp @s $PBX.5 80 $((PBZ + 2)).5 180 20" >/dev/null
ctl wait 4
ctl give bibliocraft:printing_table 1 >/dev/null || fail "cannot give the printing table"
ctl wait 4
reply=$(ctl place $PBX 80 $PBZ --item bibliocraft:printing_table 2>&1) \
    || { echo "place reply: $reply"; fail "cannot place the printing table"; }
ctl wait 5
assert_prop "$(full_state $PBX 80 $PBZ)" facing south
echo "printing table placed: $(full_state $PBX 80 $PBZ)"
# A written page: paper into the typewriter, fourteen lines, take it.
ctl command "tp @s $TWX.5 80 $((TWZ + 2)).5 180 20" >/dev/null
ctl wait 4
ctl command "clear @s" >/dev/null
ctl give minecraft:paper 1 >/dev/null || fail "cannot give paper for the page"
ctl wait 4
ctl select minecraft:paper >/dev/null || fail "cannot select the paper"
ctl wait 3
ctl interact $TWX 80 $TWZ up >/dev/null || fail "the paper click on the typewriter failed"
ctl wait 4
for index in $(seq 0 13); do
    reply=$(typewriter_reply $TWX 80 $TWZ write BIND$index)
    case "$reply" in
        *"BIBLIO_TYPEWRITER"*) ;;
        *) fail "the binding page write $index got no readout ('$reply')" ;;
    esac
done
ctl interact $TWX 80 $TWZ up >/dev/null || fail "the take click on the typewriter failed"
ctl wait 4
[ "$(count_item bibliocraft:typewriter_page)" -ge 1 ] || fail "no written page in the inventory"
echo "written pages in the inventory: $(count_item bibliocraft:typewriter_page)"
# Bind: a page in the grid, leather on the right input, 200 ticks.
ctl command "tp @s $PBX.5 80 $((PBZ + 2)).5 180 20" >/dev/null
ctl wait 4
open_menu $PBX 80 $PBZ south
slots=$(container_slots)
echo "printing table menu slots: $slots"
[ "$slots" = 11 ] || fail "the printing table menu shows $slots slots, expected 11"
ctl give minecraft:leather 2 >/dev/null || fail "cannot give leather"
ctl wait 3
put_one bibliocraft:typewriter_page 300
put_one minecraft:leather 309
ctl wait 230
# The block entity is the truth the tick writes: the readout parses the
# binding's own state (the carried recipe under the mod's own type, the two
# inputs consumed into the result).
reply=$(printing_reply $PBX 80 $PBZ)
echo "printing table readout: $reply"
case "$reply" in
    *"result=minecraft:written_book"*) ;;
    *) fail "the printing table produced no written book ($reply)" ;;
esac
case "$reply" in
    *"inputs=0 pages=0 right=none"*) ;;
    *) fail "the printing table did not consume both inputs ($reply)" ;;
esac
case "$reply" in
    *"recipes=bibliocraft:typewriter_pages_binding"*) ;;
    *) fail "the carried binding recipe is not loaded under the mod's own type ($reply)" ;;
esac
echo "the written book is in the result slot and both inputs are consumed (readout)"
# The screen is the player's route: reopen the menu and read the result slot
# there (the open menu's client view lags a tick-written slot, so the reopen
# is what a player would see).
ctl close >/dev/null 2>&1 || true
ctl wait 3
open_menu $PBX 80 $PBZ south
result=$(ctl screen | jq -c '[.slots[] | select(.slot == 310)][0] // {}')
echo "printing table result after reopen: $result"
[ "$(echo "$result" | jq -r '.item // ""')" = "minecraft:written_book" ] \
    || fail "the reopened printing table menu shows no written book: $result"
take_one 310
[ "$(count_item minecraft:written_book)" -ge 1 ] || fail "the taken book is not in the inventory"
echo "the taken book is in the inventory"
# A plain paper in the page input matches nothing.
ctl give minecraft:paper 1 >/dev/null || fail "cannot give the negative paper"
ctl wait 3
put_one minecraft:paper 300
put_one minecraft:leather 309
ctl wait 230
reply=$(printing_reply $PBX 80 $PBZ)
echo "printing table readout with plain paper: $reply"
case "$reply" in
    *"result=none"*) ;;
    *) fail "plain paper matched the binding recipe ($reply)" ;;
esac
[ "$(container_item 310)" = "" ] || fail "plain paper matched the binding recipe ('$(container_item 310)')"
echo "plain paper in the page input matches nothing"
ctl close >/dev/null 2>&1 || true
ctl wait 3
# The differential: a vanilla lectern refuses the same page.
LTX=$((PBX + 3))
ctl command "tp @s $LTX.5 80 $((PBZ + 2)).5 180 20" >/dev/null
ctl setblock $LTX 80 $PBZ minecraft:lectern >/dev/null || fail "cannot set the lectern"
ctl wait 4
ctl command "clear @s" >/dev/null
ctl give bibliocraft:typewriter_page 1 >/dev/null
ctl wait 4
ctl select bibliocraft:typewriter_page >/dev/null || fail "cannot select the page"
ctl wait 3
ctl interact $LTX 80 $PBZ up >/dev/null || true
ctl wait 4
assert_prop "$(full_state $LTX 80 $PBZ)" has_book false
echo "the vanilla lectern refuses the page the printing table binds"
# The declared states bind: facing x waterlogged on both blocks.
say "the printing tables' declared states bind"
SB=0
for tableblock in printing_table iron_printing_table; do
    for facing in north east south west; do
        for wl in false true; do
            SX=$((22 + SB / 8))
            SZ=$((10 + SB % 8))
            ctl setblock $SX 86 $SZ "bibliocraft:$tableblock[facing=$facing,waterlogged=$wl]" >/dev/null \
                || fail "setblock $tableblock $facing/$wl failed"
            ctl wait 3 >/dev/null
            assert_prop "$(full_state $SX 86 $SZ)" facing "$facing"
            assert_prop "$(full_state $SX 86 $SZ)" waterlogged "$wl"
            SB=$((SB + 1))
        done
    done
done
echo "$SB/16 printing table states bound (2 blocks x facing x waterlogged)"
PRINTING_TAG=$(unzip -p "$PORT/bibliocraft.hmod" data/bibliocraft/tags/block/printing_tables.json | jq '.values | length') \
    || fail "the delivered package has no printing table tag"
[ "$PRINTING_TAG" = 2 ] || fail "the printing table tag counts $PRINTING_TAG, expected 2"
echo "printing table tag: $PRINTING_TAG blocks"
ctl screenshot "${SHOT_DIR:-$SCRATCH}/printing-tables.png" >/dev/null 2>&1 \
    || echo "screenshot unavailable in this run (text assertions only)"

# ---------------------------------------------------------------- the labels
# `BCBlocks.LABEL` is a GroupedHolder over the 12 wood types:
# `LabelBlock extends BCFacingEntityBlock` with a 3-slot `LabelBlockEntity`
# (capacity one), a `LabelMenu`, and a use that forwards a plain click to the
# block behind it while sneak opens the label's own menu
# (`LabelBlock.useWithoutItem`).
say "the labels store items, open their menu on sneak and forward the click"
LBX=30
LBZ=7
ctl command "gamemode creative @s" >/dev/null
ctl wait 4
ctl command "clear @s" >/dev/null
ctl command "tp @s $LBX.5 80 $((LBZ + 2)).5 180 20" >/dev/null
ctl wait 4
# The support the label hangs on, placed as stone first so the placement has a
# plain neighbour to click, then swapped for a chest (a menu block to forward to).
ctl setblock $LBX 80 $((LBZ - 1)) minecraft:stone >/dev/null \
    || fail "cannot set the label's support"
ctl wait 3
ctl give bibliocraft:oak_label 1 >/dev/null || fail "cannot give the oak label"
ctl wait 4
reply=$(ctl place $LBX 80 $LBZ --item bibliocraft:oak_label 2>&1) \
    || { echo "place reply: $reply"; fail "cannot place the oak label"; }
ctl wait 5
[ "$(block_state $LBX 80 $LBZ)" = "bibliocraft:oak_label" ] \
    || fail "the oak label is not placed: $(block_state $LBX 80 $LBZ)"
assert_prop "$(full_state $LBX 80 $LBZ)" facing south
echo "label placed: $(full_state $LBX 80 $LBZ)"
ctl setblock $LBX 80 $((LBZ - 1)) minecraft:chest >/dev/null \
    || fail "cannot set the chest behind the label"
ctl wait 3
# A sneak click opens the label's own 3-slot menu.
sneak_click() { # x y z face
    ctl close >/dev/null 2>&1 || true
    ctl wait 2
    ctl interact "$1" "$2" "$3" "$4" --sneak >/dev/null \
        || fail "the sneak click on $1,$2,$3 failed"
    ctl wait 4
}
sneak_click $LBX 80 $LBZ south
ctl wait-for screen container --timeout 10 >/dev/null 2>&1 \
    || fail "no label menu opened on the sneak click (screen=$(ctl state | jq -r '.screen // ""'))"
slots=$(container_slots)
echo "label menu slots: $slots"
[ "$slots" = 3 ] || fail "the label menu shows $slots slots, expected 3"
ctl command "clear @s" >/dev/null
ctl give minecraft:written_book 1 >/dev/null || fail "cannot give a written book"
ctl wait 4
put_one minecraft:written_book 300
[ "$(container_item 300)" = "minecraft:written_book" ] \
    || fail "slot 300 holds '$(container_item 300)', expected a written book"
echo "a written book went into label slot 0"
ctl close >/dev/null 2>&1 || true
ctl wait 3
# A plain click is forwarded to the chest behind the label: its 27 slots open.
ctl command "clear @s" >/dev/null
ctl wait 2
ctl interact $LBX 80 $LBZ south >/dev/null || fail "the plain click on the label failed"
ctl wait-for screen container --timeout 10 >/dev/null 2>&1 \
    || fail "the forwarded click opened no chest menu (screen=$(ctl state | jq -r '.screen // ""'))"
slots=$(container_slots)
echo "forwarded chest menu slots: $slots"
[ "$slots" = 27 ] || fail "the forwarded menu shows $slots slots, expected the chest's 27"
ctl close >/dev/null 2>&1 || true
ctl wait-for screen playing --timeout 10 >/dev/null 2>&1 || true
ctl wait 3
# Behind a stone, the same click opens nothing. Assert the previous chest menu
# is gone first so a slow close cannot be mistaken for a newly opened menu.
[ "$(ctl state | jq -r '.screen // ""')" = "playing" ] \
    || fail "the forwarded chest menu was still open before the stone click"
ctl setblock $LBX 80 $((LBZ - 1)) minecraft:stone >/dev/null \
    || fail "cannot replace the chest with stone"
ctl wait 3
ctl interact $LBX 80 $LBZ south >/dev/null 2>&1 || true
ctl wait 6
screen=$(ctl state | jq -r '.screen // ""')
[ "$screen" != "container" ] || fail "the click on a label over stone opened a menu"
echo "behind stone the same click opens nothing (screen=$screen)"
# The light the stored blocks emit: a glowstone in slot 1 lights the label's
# cell to 15, and taking it out darkens it (`LabelBlock.getLightEmission`).
label_light_at() { # x y z
    local hex
    hex=$(ctl light "$1" "$2" "$3" "$1" "$2" "$3" | jq -r '.block // "none"')
    printf '%d\n' "0x$hex" 2>/dev/null || printf '%s\n' "$hex"
}
# The port's own label readout: its three slots and the light answers its Part
# cached, with the key each is stored under.
label_reply() { # x y z
    local before got attempt
    before=$(ctl events --since 18446744073709551615 2>/dev/null | jq -r '.last // 0')
    ctl chat "/bibliocraft label $1 $2 $3" >/dev/null 2>&1 || true
    got=""
    for attempt in $(seq 1 20); do
        ctl wait 3 >/dev/null
        got=$(ctl events --since "$before" 2>/dev/null || true)
        case "$got" in *"BIBLIO_LABEL"*) break ;; esac
    done
    echo "$got" | jq -r '[.events[]? | select(.event == "chat") | .text] | join(" / ")' 2>/dev/null
}
baseline_light=$(label_light_at $LBX 80 $LBZ)
echo "label readout before storing anything: $(label_reply $LBX 80 $LBZ)"
echo "block light of the empty label: $baseline_light"
sneak_click $LBX 80 $LBZ south
ctl wait-for screen container --timeout 10 >/dev/null 2>&1 \
    || fail "the label menu did not reopen for the light test"
ctl command "clear @s" >/dev/null
ctl give minecraft:glowstone 1 >/dev/null || fail "cannot give a glowstone"
ctl wait 4
put_one minecraft:glowstone 301
[ "$(container_item 301)" = "minecraft:glowstone" ] \
    || fail "slot 301 holds '$(container_item 301)', expected the glowstone"
ctl close >/dev/null 2>&1 || true
ctl wait 5
echo "label readout with the glowstone stored: $(label_reply $LBX 80 $LBZ)"
ctl wait 40
lit_light=$(label_light_at $LBX 80 $LBZ)
echo "block light with a glowstone stored: $lit_light"
echo "light volume around the label: $(ctl light $((LBX - 1)) 79 $((LBZ - 1)) $((LBX + 1)) 81 $((LBZ + 1)) | jq -c '{sky, block}')"
# The light engine keeps a cell's answer until the cell's state changes or the
# chunk unloads (the light_emission contract), and a check queued from a server
# hook does not relight it here. A chunk reload is therefore the honest probe of
# what the stored answer is worth: unload the column, come back, read again.
reload_column() {
    ctl command "execute in minecraft:the_end run forceload remove -2 -2 32 24" >/dev/null
    ctl command "tp @s 500 80 500" >/dev/null
    ctl wait 20
    ctl command "execute in minecraft:the_end run forceload add -2 -2 32 24" >/dev/null
    ctl command "tp @s $LBX.5 80 $((LBZ + 2)).5 180 20" >/dev/null
    ctl wait 60
}
if [ "$lit_light" != 15 ]; then
    reload_column
    reload_light=$(label_light_at $LBX 80 $LBZ)
    echo "block light after a chunk reload: $reload_light"
    lit_light=$reload_light
fi
[ "$lit_light" = 15 ] || fail "the label with a glowstone stored emits '$lit_light', expected 15"
sneak_click $LBX 80 $LBZ south
ctl wait-for screen container --timeout 10 >/dev/null 2>&1 \
    || fail "the label menu did not reopen for the take"
take_one 301
ctl close >/dev/null 2>&1 || true
ctl wait 40
dark_light=$(label_light_at $LBX 80 $LBZ)
if [ "$dark_light" != "$baseline_light" ]; then
    reload_column
    dark_light=$(label_light_at $LBX 80 $LBZ)
fi
echo "block light after taking it out: $dark_light (the empty label read $baseline_light)"
[ "$dark_light" = "$baseline_light" ] \
    || fail "the emptied label emits '$dark_light', expected the empty cell's $baseline_light"
# The delivered tags are the exact census, and live in game.
say "the labels' tags are the exact census"
ctl command "execute in minecraft:the_end if block $LBX 80 $LBZ #bibliocraft:labels run say TAG_LABEL" >/dev/null
ctl command "execute in minecraft:the_end if block $LBX 80 $LBZ #minecraft:mineable/axe run say TAG_LABEL_AXE" >/dev/null
ctl wait 3
messages=$(ctl messages 40 | jq -r '.chat[]')
for tag in TAG_LABEL TAG_LABEL_AXE; do
    grep -q "$tag" <<< "$messages" || fail "missing tag message $tag"
done
label_blocks=$(unzip -p "$PORT/bibliocraft.hmod" data/bibliocraft/tags/block/labels.json | jq '.values | length') \
    || fail "the delivered package has no label block tag"
label_items=$(unzip -p "$PORT/bibliocraft.hmod" data/bibliocraft/tags/item/labels.json | jq '.values | length') \
    || fail "the delivered package has no label item tag"
echo "label tag entries in the delivered package: $label_blocks blocks + $label_items items"
[ "$label_blocks" = 12 ] || fail "the label block tag has $label_blocks entries, expected 12"
[ "$label_items" = 12 ] || fail "the label item tag has $label_items entries, expected 12"
# Every declared state binds: facing x waterlogged.
say "the labels' declared states bind"
ctl command "tp @s 0.5 80 20.5" >/dev/null
ctl wait 20
SB=0
for facing in north east south west; do
    for wl in false true; do
        ctl setblock $SB 88 21 "bibliocraft:oak_label[facing=$facing,waterlogged=$wl]" >/dev/null \
            || fail "setblock label $facing/$wl failed"
        ctl wait 3
        assert_prop "$(full_state $SB 88 21)" facing "$facing"
        assert_prop "$(full_state $SB 88 21)" waterlogged "$wl"
        SB=$((SB + 1))
    done
done
echo "$SB/8 label states bound (facing x waterlogged)"
# The support rule (`LabelBlock.canSurvive`/`updateShape`): a label hangs on
# the block opposite its facing and is removed with it.
say "a label whose support is removed goes with it"
LB2X=10
LB2Z=2
ctl command "tp @s $LB2X.5 80 $((LB2Z + 2)).5 180 20" >/dev/null
ctl wait 4
end "fill $((LB2X - 1)) 80 $((LB2Z - 1)) $((LB2X + 1)) 81 $((LB2Z + 1)) minecraft:air"
ctl setblock $LB2X 80 $((LB2Z - 1)) minecraft:stone >/dev/null || fail "cannot set the label support"
ctl wait 3
ctl give bibliocraft:oak_label 1 >/dev/null || fail "cannot give the second oak label"
ctl wait 4
reply=$(ctl place $LB2X 80 $LB2Z --item bibliocraft:oak_label 2>&1) \
    || { echo "place reply: $reply"; fail "cannot place the supported label"; }
ctl wait 5
[ "$(block_state $LB2X 80 $LB2Z)" = "bibliocraft:oak_label" ] \
    || fail "the supported label is not placed: $(block_state $LB2X 80 $LB2Z)"
end "setblock $LB2X 80 $((LB2Z - 1)) minecraft:air" >/dev/null
ctl wait 5
[ "$(block_state $LB2X 80 $LB2Z)" = "minecraft:air" ] \
    || fail "the label survived its support: $(block_state $LB2X 80 $LB2Z)"
echo "the label was removed with its support"
ctl command "tp @s $((LBX + 1)).5 80 $((LBZ + 2)).5 135 25" >/dev/null
ctl wait 6
ctl screenshot "${SHOT_DIR:-$SCRATCH}/labels.png" >/dev/null 2>&1 \
    || echo "screenshot unavailable in this run (text assertions only)"

# ---------------------------------------------------- the fancy armour stands
# `BCBlocks.FANCY_ARMOR_STAND` is a GroupedHolder over the 12 wood types plus
# `IRON_FANCY_ARMOR_STAND`: `FancyArmorStandBlock extends BCFacingInteractibleBlock`
# with a two-block `half`, a `FancyArmorStandBlockEntity` (four equipment slots,
# capacity one, filtered by the slot's equipment type) and a
# `FancyArmorStandMenu`.
say "the fancy armour stands: two halves, four equipment slots, a menu and one drop"
ASX=10
ASZ=12
stand_item() { # slot
    ctl container "$ASX" 80 "$ASZ" | jq -r --argjson s "$1" '.slots[$s].item // ""'
}
ctl command "gamemode creative @s" >/dev/null
ctl wait 4
ctl command "clear @s" >/dev/null
ctl command "tp @s $ASX.5 80 $((ASZ + 2)).5 180 20" >/dev/null
ctl wait 4
end "fill $ASX 80 $ASZ $((ASX + 2)) 81 $ASZ minecraft:air"
ctl give bibliocraft:oak_fancy_armor_stand 2 >/dev/null || fail "cannot give the oak armour stand"
ctl wait 4
place_wood $ASX $ASZ bibliocraft:oak_fancy_armor_stand
assert_prop "$(full_state $ASX 80 $ASZ)" half lower
assert_prop "$(full_state $ASX 81 $ASZ)" half upper
assert_prop "$(full_state $ASX 80 $ASZ)" facing north
[ "$(block_state $ASX 81 $ASZ)" = "bibliocraft:oak_fancy_armor_stand" ] \
    || fail "the stand's upper half is '$(block_state $ASX 81 $ASZ)'"
echo "stand placed: lower $(full_state $ASX 80 $ASZ), upper $(full_state $ASX 81 $ASZ)"
# The menu opens from the lower half and shows the four equipment slots.
ctl command "clear @s" >/dev/null
ctl wait 3
open_menu $ASX 80 $ASZ south
slots=$(container_slots)
echo "armour stand menu slots: $slots"
[ "$slots" = 4 ] || fail "the armour stand menu shows $slots slots, expected 4"
ctl close >/dev/null 2>&1 || true
ctl wait 3
# A diamond helmet goes into the head slot (menu slot 0) and reads back. The
# item is given after the menu is open: a click with an item in hand is the
# slot swap, not the menu (`FancyArmorStandBlock.useWithoutItem`).
open_menu $ASX 80 $ASZ south
ctl give minecraft:diamond_helmet 1 >/dev/null || fail "cannot give the diamond helmet"
ctl wait 4
put_one minecraft:diamond_helmet 300
[ "$(container_item 300)" = "minecraft:diamond_helmet" ] \
    || fail "slot 300 holds '$(container_item 300)', expected the diamond helmet"
ctl close >/dev/null 2>&1 || true
ctl wait 3
[ "$(stand_item 0)" = "minecraft:diamond_helmet" ] \
    || fail "the head slot holds '$(stand_item 0)' after the menu put"
echo "a diamond helmet went into the head slot through the menu"
# The helmet is taken back out.
open_menu $ASX 80 $ASZ south
take_one 300
ctl close >/dev/null 2>&1 || true
ctl wait 3
[ -z "$(stand_item 0)" ] || fail "the head slot still holds '$(stand_item 0)' after the take"
[ "$(count_item minecraft:diamond_helmet)" = 1 ] || fail "the helmet did not come back to the inventory"
echo "the helmet came back out and the head slot is empty"
# The slot filter: a chestplate in the head slot is handed back by the tick.
open_menu $ASX 80 $ASZ south
ctl give minecraft:diamond_chestplate 1 >/dev/null || fail "cannot give the chestplate"
ctl wait 4
put_one minecraft:diamond_chestplate 300
ctl close >/dev/null 2>&1 || true
ctl wait 10
[ -z "$(stand_item 0)" ] || fail "the head slot kept '$(stand_item 0)', expected the chestplate to be handed back"
ground=$(ctl entities 8 item | jq '[.entities[]? | select(.kind == "item" and .item.item == "minecraft:diamond_chestplate") | .item.count] | add // 0')
carried=$(count_item minecraft:diamond_chestplate)
echo "chestplates after the hand-back: on the ground $ground, carried $carried"
[ $((ground + carried)) -ge 1 ] || fail "the chestplate was not handed back as an item"
echo "a chestplate put in the head slot is handed back (the slot takes only helmets)"
# A click carrying a chestplate swaps it into the chest slot of the upper half
# (the aim point of a face click is its centre, which is below the upper half's
# 0.5 split, so the chest slot is the deterministic one).
ctl command "clear @s" >/dev/null
ctl give minecraft:diamond_chestplate 1 >/dev/null || fail "cannot give the chestplate for the swap"
ctl wait 4
ctl select minecraft:diamond_chestplate >/dev/null || fail "cannot select the chestplate"
ctl wait 3
ctl interact $ASX 81 $ASZ south >/dev/null || fail "cannot click the stand with the chestplate"
ctl wait 5
[ "$(stand_item 1)" = "minecraft:diamond_chestplate" ] \
    || fail "the chest slot holds '$(stand_item 1)' after the chestplate click"
echo "a hand click put the chestplate into the chest slot"
# The iron stand is a separate block with the same shape.
ctl give bibliocraft:iron_fancy_armor_stand 1 >/dev/null || fail "cannot give the iron armour stand"
ctl wait 4
place_wood $((ASX + 2)) $ASZ bibliocraft:iron_fancy_armor_stand
[ "$(block_state $((ASX + 2)) 81 $ASZ)" = "bibliocraft:iron_fancy_armor_stand" ] \
    || fail "the iron stand's upper half is '$(block_state $((ASX + 2)) 81 $ASZ)'"
assert_prop "$(full_state $((ASX + 2)) 81 $ASZ)" half upper
echo "the iron stand placed its own id in both halves: $(full_state $((ASX + 2)) 80 $ASZ)"
# Breaking the lower half removes both and drops the stand exactly once.
say "a broken lower half removes both halves and drops the stand once"
ctl command "gamemode survival @s" >/dev/null
ctl wait 20
ctl command "kill @e[type=minecraft:item]" >/dev/null
ctl command "clear @s" >/dev/null
ctl give minecraft:iron_axe 1 >/dev/null
ctl wait 4
ctl select minecraft:iron_axe >/dev/null || fail "cannot select the axe"
ctl wait 3
ctl look-at-block $ASX 80 $ASZ >/dev/null || true
broken=$(ctl break $ASX 80 $ASZ) || { echo "break reply: $broken"; fail "cannot break the armour stand"; }
echo "$broken" | jq -c '{block,block_before,drops}'
[ "$(block_state $ASX 80 $ASZ)" = "minecraft:air" ] || fail "the stand's lower half survived"
[ "$(block_state $ASX 81 $ASZ)" = "minecraft:air" ] || fail "the stand's upper half survived the lower break"
stand_drops=$(echo "$broken" | jq -r '.drops["bibliocraft:oak_fancy_armor_stand"] // 0')
[ "$stand_drops" = 1 ] || fail "the broken stand dropped $stand_drops of itself, expected exactly 1 (the loot's lower-half condition)"
spilled=$(echo "$broken" | jq -r '.drops["minecraft:diamond_chestplate"] // 0')
[ "$spilled" -ge 1 ] || fail "the broken stand did not spill its chestplate (drops: $broken)"
echo "the broken stand dropped exactly one of itself and spilled its chestplate"
ctl command "gamemode creative @s" >/dev/null
ctl wait 10
# Every declared state binds: facing x half x waterlogged (the clock's pattern:
# a lone half survives a setblock until a shape update touches it).
say "the armour stands' declared states bind"
ctl command "tp @s 0.5 80 2.5" >/dev/null
ctl wait 20
SB=0
for facing in north east south west; do
    for half in lower upper; do
        for wl in false true; do
            ctl setblock $SB 87 25 "bibliocraft:oak_fancy_armor_stand[facing=$facing,half=$half,waterlogged=$wl]" >/dev/null \
                || fail "setblock armour stand $facing/$half/$wl failed"
            ctl wait 3
            assert_prop "$(full_state $SB 87 25)" facing "$facing"
            assert_prop "$(full_state $SB 87 25)" half "$half"
            assert_prop "$(full_state $SB 87 25)" waterlogged "$wl"
            SB=$((SB + 1))
        done
    done
done
echo "$SB/16 armour stand states bound (facing x half x waterlogged)"
ctl command "tp @s $((ASX + 1)).5 80 $((ASZ + 2)).5 135 25" >/dev/null
ctl wait 6
ctl screenshot "${SHOT_DIR:-$SCRATCH}/armor-stands.png" >/dev/null 2>&1 \
    || echo "screenshot unavailable in this run (text assertions only)"

# ----------------------------------------------------------- the tool racks
# `BCBlocks.TOOL_RACK` is a GroupedHolder over the 12 wood types: a
# wall-mounted 4-slot container (`ToolRackBlockEntity`, capacity 1,
# `#bibliocraft:tool_rack_tools`) whose 2 x 2 menu opens by a click, and a
# click on its facing side and one cell swaps the hand with THAT cell's slot
# (`ToolRackBlock.lookingAtSlot`).
say "the tool rack stores tools per cell"
TRX=24
TRZ=18
ctl command "gamemode creative @s" >/dev/null
ctl wait 4
ctl command "clear @s" >/dev/null
ctl command "tp @s $TRX.5 80 $((TRZ + 2)).5 180 20" >/dev/null
ctl wait 4
# The wall it is mounted on (the rack itself has no support rule at the pin).
ctl setblock $TRX 80 $((TRZ - 1)) minecraft:stone_bricks >/dev/null
ctl give bibliocraft:oak_tool_rack 1 >/dev/null || fail "cannot give the oak tool rack"
ctl wait 4
place_wood $TRX $TRZ bibliocraft:oak_tool_rack
assert_prop "$(full_state $TRX 80 $TRZ)" facing south
echo "tool rack placed: $(full_state $TRX 80 $TRZ)"
click_rack() { # x y z
    ctl look-at "$1" "$2" "$3" >/dev/null || fail "cannot look at $1,$2,$3"
    ctl wait 2
    ctl mouse right click >/dev/null || fail "cannot right-click at $1,$2,$3"
    ctl wait 6
}
# An empty hand on an empty cell falls back to the menu.
click_rack $TRX.3 80.8 $TRZ.4375
ctl wait-for screen container --timeout 10 >/dev/null 2>&1 \
    || fail "no tool rack menu opened (screen=$(ctl state | jq -r '.screen // ""'))"
slots=$(container_slots)
echo "tool rack menu slots: $slots"
[ "$slots" = 4 ] || fail "the tool rack menu shows $slots slots, expected 4"
# An iron axe goes into slot 0 through the menu.
ctl command "clear @s" >/dev/null
ctl give minecraft:iron_axe 1 >/dev/null || fail "cannot give an iron axe"
ctl wait 4
put_one minecraft:iron_axe 300
[ "$(container_item 300)" = "minecraft:iron_axe" ] \
    || fail "slot 300 holds '$(container_item 300)', expected an iron axe"
echo "slot 0 (300) holds an iron axe"
ctl close >/dev/null 2>&1 || true
ctl wait 3
# A cell click with a sword lands in THAT cell's slot, not the first one.
ctl give minecraft:iron_sword 1 >/dev/null || fail "cannot give an iron sword"
ctl wait 4
ctl select minecraft:iron_sword >/dev/null || fail "cannot select the iron sword"
ctl wait 4
click_rack $TRX.7 80.2 $TRZ.4375
# Reopen on an empty cell with the (now empty) hand and read the cells.
click_rack $TRX.7 80.8 $TRZ.4375
ctl wait-for screen container --timeout 10 >/dev/null 2>&1 \
    || fail "the reopen click did not open the tool rack menu"
[ "$(container_item 303)" = "minecraft:iron_sword" ] \
    || fail "the click on cell 3 landed in slot 303 as '$(container_item 303)', expected the iron sword"
[ "$(container_item 300)" = "minecraft:iron_axe" ] \
    || fail "the first tool left slot 0 ('$(container_item 300)')"
echo "the second tool landed in its clicked cell: slot 3 holds $(container_item 303), slot 0 still $(container_item 300)"
ctl close >/dev/null 2>&1 || true
ctl wait 3
# A refused item in a cell click opens the menu instead of filling a slot.
ctl command "clear @s" >/dev/null
ctl give minecraft:stone 1 >/dev/null
ctl wait 4
ctl select minecraft:stone >/dev/null || fail "cannot select the stone"
ctl wait 4
click_rack $TRX.3 80.8 $TRZ.4375
ctl wait-for screen container --timeout 10 >/dev/null 2>&1 \
    || fail "the stone cell click did not open the menu"
[ "$(container_item 301)" = "" ] || fail "the stone landed in slot 301 ('$(container_item 301)')"
echo "a stone cell click opens the menu instead of filling the cell"
ctl close >/dev/null 2>&1 || true
ctl wait 3
# The rack is reached only from its facing side: the same click from behind
# opens the menu and stores nothing.
ctl setblock $TRX 80 $((TRZ - 1)) minecraft:air >/dev/null
ctl command "clear @s" >/dev/null
ctl give minecraft:iron_pickaxe 1 >/dev/null || fail "cannot give an iron pickaxe"
ctl wait 4
ctl select minecraft:iron_pickaxe >/dev/null || fail "cannot select the iron pickaxe"
ctl command "tp @s $TRX.5 80 $((TRZ - 2)).5 0 20" >/dev/null
ctl wait 6
ctl look-at $TRX.5 80.8 $TRZ.0 >/dev/null || fail "cannot look at the rack's back"
ctl wait 2
ctl mouse right click >/dev/null || fail "cannot right-click the rack's back"
ctl wait-for screen container --timeout 10 >/dev/null 2>&1 \
    || fail "the back click did not open the menu"
[ "$(container_item 302)" = "" ] || fail "the back click stored the pickaxe in slot 302 ('$(container_item 302)')"
[ "$(count_item minecraft:iron_pickaxe)" = 1 ] || fail "the back click consumed the pickaxe"
echo "a back click opens the menu and stores nothing (access is the facing side only)"
ctl close >/dev/null 2>&1 || true
ctl wait 3
# The differential: a vanilla barrel opens its 27-slot menu from the same
# click and takes nothing out of the hand.
BX=$((TRX + 3))
BZ=$TRZ
ctl setblock $BX 80 $BZ minecraft:barrel >/dev/null || fail "cannot set the barrel"
ctl wait 3
ctl command "tp @s $BX.5 80 $((BZ + 2)).5 180 20" >/dev/null
ctl wait 4
ctl command "clear @s" >/dev/null
ctl give minecraft:honey_bottle 1 >/dev/null
ctl wait 4
open_menu $BX 80 $BZ south
slots=$(container_slots)
echo "vanilla barrel menu slots from the same click: $slots"
[ "$slots" = 27 ] || fail "the barrel menu shows $slots slots, expected 27"
ctl close >/dev/null 2>&1 || true
ctl wait 3
[ "$(count_item minecraft:honey_bottle)" = 1 ] || fail "the barrel took the honey bottle"
echo "the barrel differential: a 27-slot menu, no cell swap"
# The delivered tags are the exact census, and live in game.
say "the tool rack's tags are the exact census"
ctl command "execute in minecraft:the_end if block $TRX 80 $TRZ #bibliocraft:tool_racks run say TAG_TOOL_RACK" >/dev/null
ctl command "execute in minecraft:the_end if block $TRX 80 $TRZ #minecraft:mineable/axe run say TAG_TOOL_RACK_AXE" >/dev/null
ctl wait 3
messages=$(ctl messages 40 | jq -r '.chat[]')
for tag in TAG_TOOL_RACK TAG_TOOL_RACK_AXE; do
    grep -q "$tag" <<< "$messages" || fail "missing tag message $tag"
done
rack_blocks=$(unzip -p "$PORT/bibliocraft.hmod" data/bibliocraft/tags/block/tool_racks.json | jq '.values | length') \
    || fail "the delivered package has no tool rack block tag"
rack_items=$(unzip -p "$PORT/bibliocraft.hmod" data/bibliocraft/tags/item/tool_racks.json | jq '.values | length') \
    || fail "the delivered package has no tool rack item tag"
rack_tools=$(unzip -p "$PORT/bibliocraft.hmod" data/bibliocraft/tags/item/tool_rack_tools.json | jq -r '.values[0]') \
    || fail "the delivered package has no tool kind tag"
tool_kinds=$(unzip -p "$PORT/bibliocraft.hmod" data/c/tags/item/tools.json | jq '.values | length') \
    || fail "the delivered package has no c:tools tag"
echo "tool rack tag entries in the delivered package: $rack_blocks blocks + $rack_items items; filter $rack_tools ($tool_kinds entries)"
[ "$rack_blocks" = 12 ] || fail "the tool rack block tag has $rack_blocks entries, expected 12"
[ "$rack_items" = 12 ] || fail "the tool rack item tag has $rack_items entries, expected 12"
[ "$rack_tools" = "#c:tools" ] || fail "the tool filter names '$rack_tools', expected #c:tools"
# Every declared state binds: facing x waterlogged.
say "the tool rack's declared states bind"
ctl command "tp @s 0.5 80 20.5" >/dev/null
ctl wait 20
SB=0
for facing in north east south west; do
    for wl in false true; do
        ctl setblock $SB 86 23 "bibliocraft:oak_tool_rack[facing=$facing,waterlogged=$wl]" >/dev/null \
            || fail "setblock tool rack $facing/$wl failed"
        ctl wait 3
        assert_prop "$(full_state $SB 86 23)" facing "$facing"
        assert_prop "$(full_state $SB 86 23)" waterlogged "$wl"
        SB=$((SB + 1))
    done
done
echo "$SB/8 tool rack states bound (facing x waterlogged)"
ctl command "tp @s $((TRX + 2)).5 80 $((TRZ + 2)).5 135 25" >/dev/null
ctl wait 6
ctl screenshot "${SHOT_DIR:-$SCRATCH}/tool-rack.png" >/dev/null 2>&1 \
    || echo "screenshot unavailable in this run (text assertions only)"

# ----------------------------------------------------------- the fancy signs
# `BCBlocks.FANCY_SIGN`/`WALL_FANCY_SIGN` is a GroupedHolder over the 12 wood
# types: the floor block (facing x hanging x upside_down x waxed x waterlogged)
# with its wall form (no item of its own), whose block entity holds sixteen
# lines a face, edited by /bibliocraft sign (the client screen is not ported).
# Its own stone floor at y=83 keeps it clear of every other phase.
say "the fancy signs store a line per face"
FSX=12
FSZ=18
SIGNY=84
end "fill 10 83 16 22 83 22 minecraft:stone"
end "fill 10 84 16 22 85 22 minecraft:air"
ctl command "gamemode creative @s" >/dev/null
ctl wait 4
ctl command "clear @s" >/dev/null
ctl command "tp @s $FSX.5 $SIGNY $((FSZ + 2)).5 180 20" >/dev/null
ctl wait 4
ctl give bibliocraft:oak_fancy_sign 1 >/dev/null || fail "cannot give the oak fancy sign"
ctl wait 4
reply=$(ctl place $FSX $SIGNY $FSZ --item bibliocraft:oak_fancy_sign 2>&1) \
    || { echo "place reply: $reply"; fail "cannot place the oak fancy sign at $FSX,$SIGNY,$FSZ"; }
ctl wait 30
[ "$(block_state $FSX $SIGNY $FSZ)" = "bibliocraft:oak_fancy_sign" ] || fail "the oak fancy sign was not placed"
assert_prop "$(full_state $FSX $SIGNY $FSZ)" facing south
assert_prop "$(full_state $FSX $SIGNY $FSZ)" hanging false
echo "fancy sign placed: $(full_state $FSX $SIGNY $FSZ)"
sign_reply() { # x y z
    ctl chat "/bibliocraft sign $1 $2 $3" >/dev/null
    ctl wait 4
    # `ctl messages` is newest first: the reply to this command is the first.
    ctl messages 40 | jq -r '.chat[]' | grep -o "BIBLIO_SIGN .*" | head -1
}
sign_field() { echo "$1" | grep -o " $2=[^ ]*" | head -1 | cut -d= -f2; }
click_block() { # x y z face
    ctl look-at-block "$1" "$2" "$3" "$4" >/dev/null || fail "cannot look at $1,$2,$3 $4"
    ctl wait 2
    ctl mouse right click >/dev/null || fail "cannot right-click $1,$2,$3 $4"
    ctl wait 6
}
reply=$(sign_reply $FSX $SIGNY $FSZ)
echo "sign readout: $reply"
[ -n "$reply" ] || fail "the sign readout answered nothing"
[ "$(sign_field "$reply" front)" = none ] || fail "a fresh sign's front reads '$(sign_field "$reply" front)': $reply"
[ "$(sign_field "$reply" back)" = none ] || fail "a fresh sign's back reads '$(sign_field "$reply" back)': $reply"
# Write a line through the command (the screen's text area) and read it back.
ctl chat "/bibliocraft sign $FSX $SIGNY $FSZ set front 0 HELLO" >/dev/null
ctl wait 4
reply=$(sign_reply $FSX $SIGNY $FSZ)
[ "$(sign_field "$reply" front)" = "HELLO" ] || fail "the written front line reads '$(sign_field "$reply" front)': $reply"
echo "a line written through the command reads back: front=$(sign_field "$reply" front)"
# The saved compound carries it (`FancySignBlockEntity.FRONT_CONTENT_KEY`).
stored=$(end "data get block $FSX $SIGNY $FSZ front_content.lines" | jq -r '.chat[]?' | head -1)
echo "stored: $stored"
case "$stored" in *HELLO*) ;; *) fail "the block entity does not store the written line: $stored" ;; esac
# The faces are separate, and the back face holds its own line.
ctl chat "/bibliocraft sign $FSX $SIGNY $FSZ set back 2 WORLD" >/dev/null
ctl wait 4
reply=$(sign_reply $FSX $SIGNY $FSZ)
[ "$(sign_field "$reply" front)" = "HELLO" ] || fail "the back write changed the front: $reply"
[ "$(sign_field "$reply" back)" = "WORLD" ] || fail "the back line reads '$(sign_field "$reply" back)': $reply"
echo "the faces are separate: front=$(sign_field "$reply" front) back=$(sign_field "$reply" back)"
# An index outside the sixteen is refused and changes nothing.
ctl chat "/bibliocraft sign $FSX $SIGNY $FSZ set front 16 NOPE" >/dev/null
ctl wait 4
msgs=$(ctl messages 40 | jq -r '.chat[]')
grep -q "line-out-of-range" <<< "$msgs" || fail "writing line 16 was not refused: $msgs"
reply=$(sign_reply $FSX $SIGNY $FSZ)
[ "$(sign_field "$reply" front)" = "HELLO" ] || fail "the refused write changed the front: $reply"
echo "line 16 is refused and the front still reads $(sign_field "$reply" front)"
# Honeycomb waxes the sign and is spent; an axe unwaxes it.
ctl give minecraft:honeycomb 1 >/dev/null || fail "cannot give the honeycomb"
ctl wait 4
ctl select minecraft:honeycomb >/dev/null || fail "cannot select the honeycomb"
ctl wait 3
click_block $FSX $SIGNY $FSZ south
ctl wait 4
assert_prop "$(full_state $FSX $SIGNY $FSZ)" waxed true
[ "$(count_item minecraft:honeycomb)" = 0 ] || fail "the honeycomb was not spent ($(count_item minecraft:honeycomb) left)"
echo "honeycomb waxed the sign and was spent: $(full_state $FSX $SIGNY $FSZ)"
ctl give minecraft:iron_axe 1 >/dev/null || fail "cannot give the iron axe"
ctl wait 4
ctl select minecraft:iron_axe >/dev/null || fail "cannot select the iron axe"
ctl wait 3
click_block $FSX $SIGNY $FSZ south
ctl wait 4
assert_prop "$(full_state $FSX $SIGNY $FSZ)" waxed false
echo "the axe unwaxed it: $(full_state $FSX $SIGNY $FSZ)"
# A "Dinnerbone"-named item flips the sign (`AbstractFancySignBlock.useItemOn`).
ctl command "clear @s" >/dev/null
ctl command "give @s minecraft:stick[minecraft:custom_name=Dinnerbone]" >/dev/null
ctl wait 4
ctl select minecraft:stick >/dev/null || fail "cannot select the named stick"
ctl wait 3
held=$(ctl command "data get entity @s SelectedItem" | jq -r '.chat[]' | head -1)
echo "held before the flip click: $held"
click_block $FSX $SIGNY $FSZ south
ctl wait 4
assert_prop "$(full_state $FSX $SIGNY $FSZ)" upside_down true
echo "a Dinnerbone-named item flipped the sign: $(full_state $FSX $SIGNY $FSZ)"
click_block $FSX $SIGNY $FSZ south
ctl wait 4
assert_prop "$(full_state $FSX $SIGNY $FSZ)" upside_down false
# The wall form: the same item, a side click on a support.
FWX=$((FSX + 2))
FWZ=$FSZ
ctl command "clear @s" >/dev/null
ctl setblock $FWX $SIGNY $((FWZ - 1)) minecraft:stone_bricks >/dev/null
ctl command "tp @s $FWX.5 $SIGNY $((FWZ + 2)).5 180 20" >/dev/null
ctl wait 4
ctl give bibliocraft:oak_fancy_sign 1 >/dev/null || fail "cannot give the second oak fancy sign"
ctl wait 4
ctl select bibliocraft:oak_fancy_sign >/dev/null || fail "cannot select the sign"
ctl wait 3
click_block $FWX $SIGNY $((FWZ - 1)) south
ctl wait 5
[ "$(block_state $FWX $SIGNY $FWZ)" = "bibliocraft:oak_wall_fancy_sign" ] \
    || fail "the side click placed '$(block_state $FWX $SIGNY $FWZ)', expected the wall form"
assert_prop "$(full_state $FWX $SIGNY $FWZ)" facing south
echo "a side click placed the wall form: $(full_state $FWX $SIGNY $FWZ)"
# The wall form's own line: the same command edits it.
ctl chat "/bibliocraft sign $FWX $SIGNY $FWZ set front 1 WALL" >/dev/null
ctl wait 4
reply=$(sign_reply $FWX $SIGNY $FWZ)
[ "$(sign_field "$reply" front)" = "WALL" ] || fail "the wall sign's front reads '$(sign_field "$reply" front)': $reply"
echo "the wall sign stores its own line: $(sign_field "$reply" front)"
# The hanging form: a ceiling click hangs the floor sign. This one is at
# y=81 under a ceiling at 82, with the player standing on the End platform
# (feet 80, eye 81.62 below the ceiling's bottom face at 82): at the sign
# floor's own height the eye sits above that face and the harness cannot
# aim at it (measured in run 50637528361).
FHX=$((FSX + 4))
FHY=$((SIGNY - 3))
ctl command "clear @s" >/dev/null
ctl setblock $FHX $((FHY + 1)) $FSZ minecraft:stone >/dev/null
ctl command "tp @s $FHX.5 80 $((FSZ + 1)).5 180 20" >/dev/null
ctl wait 4
ctl give bibliocraft:oak_fancy_sign 1 >/dev/null || fail "cannot give the hanging sign"
ctl wait 4
ctl select bibliocraft:oak_fancy_sign >/dev/null || fail "cannot select the hanging sign"
ctl wait 3
click_block $FHX $((FHY + 1)) $FSZ down
ctl wait 5
[ "$(block_state $FHX $FHY $FSZ)" = "bibliocraft:oak_fancy_sign" ] \
    || fail "the ceiling click placed '$(block_state $FHX $FHY $FSZ)'"
assert_prop "$(full_state $FHX $FHY $FSZ)" hanging true
echo "a ceiling click hangs the sign: $(full_state $FHX $FHY $FSZ)"
# The delivered tags are the exact census, and live in game.
say "the fancy sign's tags are the exact census"
ctl command "execute in minecraft:the_end if block $FSX $SIGNY $FSZ #bibliocraft:fancy_signs run say TAG_FANCY_SIGN" >/dev/null
ctl command "execute in minecraft:the_end if block $FSX $SIGNY $FSZ #minecraft:mineable/axe run say TAG_FANCY_SIGN_AXE" >/dev/null
ctl wait 3
messages=$(ctl messages 40 | jq -r '.chat[]')
for tag in TAG_FANCY_SIGN TAG_FANCY_SIGN_AXE; do
    grep -q "$tag" <<< "$messages" || fail "missing tag message $tag"
done
sign_blocks=$(unzip -p "$PORT/bibliocraft.hmod" data/bibliocraft/tags/block/fancy_signs.json | jq '.values | length') \
    || fail "the delivered package has no fancy sign block tag"
sign_items=$(unzip -p "$PORT/bibliocraft.hmod" data/bibliocraft/tags/item/fancy_signs.json | jq '.values | length') \
    || fail "the delivered package has no fancy sign item tag"
sign_wax=$(unzip -p "$PORT/bibliocraft.hmod" data/bibliocraft/tags/item/fancy_sign_wax.json | jq -r '.values[0]') \
    || fail "the delivered package has no fancy sign wax tag"
echo "fancy sign tag entries in the delivered package: $sign_blocks blocks + $sign_items items; wax $sign_wax"
[ "$sign_blocks" = 24 ] || fail "the fancy sign block tag has $sign_blocks entries, expected 24"
[ "$sign_items" = 12 ] || fail "the fancy sign item tag has $sign_items entries, expected 12"
[ "$sign_wax" = "minecraft:honeycomb" ] || fail "the wax tag names '$sign_wax', expected minecraft:honeycomb"
# Every declared state binds: facing x hanging x upside_down (floor) and
# facing x waxed (wall).
say "the fancy signs' declared states bind"
ctl command "tp @s 0.5 80 2.5" >/dev/null
ctl wait 20
SB=0
for facing in north east south west; do
    for hanging in false true; do
        for upside in false true; do
            ctl setblock $SB 88 23 "bibliocraft:oak_fancy_sign[facing=$facing,hanging=$hanging,upside_down=$upside,waterlogged=false,waxed=false]" >/dev/null \
                || fail "setblock fancy sign $facing/$hanging/$upside failed"
            ctl wait 3
            assert_prop "$(full_state $SB 88 23)" facing "$facing"
            assert_prop "$(full_state $SB 88 23)" hanging "$hanging"
            assert_prop "$(full_state $SB 88 23)" upside_down "$upside"
            SB=$((SB + 1))
        done
    done
done
floor_states=$SB
for facing in north east south west; do
    for waxed in false true; do
        ctl setblock $SB 88 23 "bibliocraft:oak_wall_fancy_sign[facing=$facing,waxed=$waxed,waterlogged=false,upside_down=false]" >/dev/null \
            || fail "setblock wall fancy sign $facing/$waxed failed"
        ctl wait 3
        assert_prop "$(full_state $SB 88 23)" facing "$facing"
        assert_prop "$(full_state $SB 88 23)" waxed "$waxed"
        SB=$((SB + 1))
    done
done
echo "$floor_states floor + $((SB - floor_states)) wall fancy sign states bound (facing x hanging x upside_down; facing x waxed)"
# A broken wall sign drops the floor item (its loot table names it). A real
# player break reports the drops; `setblock ... destroy` removed the block but
# spawned nothing for a mod block (measured in run 50647998782), so it is not
# the oracle.
before_break=$(block_state $FWX $SIGNY $FWZ)
echo "block before the break: $before_break"
[ "$before_break" = "bibliocraft:oak_wall_fancy_sign" ] || fail "the wall sign is '$before_break' before the break"
ctl command "tp @s $FWX.5 $SIGNY $((FWZ + 2)).5 180 20" >/dev/null
ctl wait 6
ctl command "gamemode survival @s" >/dev/null
ctl wait 10
ctl command "clear @s" >/dev/null
ctl give minecraft:iron_axe 1 >/dev/null || fail "cannot give the breaking axe"
ctl wait 4
ctl select minecraft:iron_axe >/dev/null || fail "cannot select the breaking axe"
ctl wait 3
broken=$(ctl break $FWX $SIGNY $FWZ) || { echo "break reply: $broken"; fail "cannot break the wall fancy sign: $broken"; }
echo "$broken" | jq -c '{block,block_before,drops}'
[ "$(block_state $FWX $SIGNY $FWZ)" = "minecraft:air" ] || fail "the wall fancy sign survived the break"
sign_drops=$(echo "$broken" | jq -r '.drops["bibliocraft:oak_fancy_sign"] // 0')
[ "$sign_drops" = 1 ] || fail "the broken wall sign dropped $sign_drops of the floor item, expected exactly 1"
echo "the broken wall sign dropped the floor item exactly once"
ctl command "gamemode creative @s" >/dev/null
ctl wait 10
# A wood type that does not exist is refused.
if ctl give bibliocraft:willow_fancy_sign 1 >/dev/null 2>&1; then
    fail "give bibliocraft:willow_fancy_sign succeeded"
fi
ctl setblock 40 80 20 bibliocraft:willow_fancy_sign >/dev/null 2>&1 || true
[ "$(block_state 40 80 20)" = "minecraft:air" ] || fail "bibliocraft:willow_fancy_sign became a block"
echo "the uncarried fancy sign wood is refused by give and setblock"
ctl command "tp @s $((FSX + 1)).5 $SIGNY $((FSZ + 3)).5 170 20" >/dev/null
ctl wait 6
ctl screenshot "${SHOT_DIR:-$SCRATCH}/fancy-signs.png" >/dev/null 2>&1 \
    || echo "screenshot unavailable in this run (text assertions only)"

# --------------------------------------------------------- the fancy crafter
# `BCBlocks.FANCY_CRAFTER` is a GroupedHolder over the 12 wood types: a 3 x 3
# grid with a result (the pin's crafting content menu crafts it as a crafting
# table's), the `powered` state a neighbour binds, a comparator answer of the
# filled cells, and an auto-craft that pushes the result into the container it
# faces while powered (`FancyCrafterBlockEntity.tick`). It gets its own floor
# at y=90, above every other phase's box.
say "the fancy crafter: a 3 x 3 grid, a result, its menu and its front output"
FCX=2
FCY=90
FCZ=4
end "fill 0 89 0 16 89 12 minecraft:stone"
end "fill 0 90 0 16 92 12 minecraft:air"
ctl command "gamemode creative @s" >/dev/null
ctl wait 4
ctl command "clear @s" >/dev/null
ctl command "tp @s $FCX.5 $FCY $((FCZ + 2)).5 180 20" >/dev/null
ctl wait 4
ctl give bibliocraft:oak_fancy_crafter 1 >/dev/null || fail "cannot give the oak fancy crafter"
ctl wait 4
reply=$(ctl place $FCX $FCY $FCZ --item bibliocraft:oak_fancy_crafter 2>&1) \
    || { echo "place reply: $reply"; fail "cannot place the oak fancy crafter at $FCX,$FCY,$FCZ"; }
ctl wait 30
[ "$(block_state $FCX $FCY $FCZ)" = "bibliocraft:oak_fancy_crafter" ] \
    || fail "the oak fancy crafter was not placed"
assert_prop "$(full_state $FCX $FCY $FCZ)" facing south
echo "fancy crafter placed: $(full_state $FCX $FCY $FCZ)"
open_menu $FCX $FCY $FCZ south
slots=$(container_slots)
echo "fancy crafter menu slots: $slots"
[ "$slots" = 18 ] || fail "the fancy crafter menu shows $slots slots, expected 18 (9 grid + result + 8 storage)"
[ "$(container_item 309)" = "" ] || fail "a fresh crafter's result slot holds '$(container_item 309)'"
# The chest recipe is eight planks around an empty centre: put the ring.
# (The brief said nine planks; a full 3 x 3 of planks is no vanilla recipe, so
# the ring is the recipe that yields a chest and a stone in the ninth cell is
# the differential below.)
ctl command "clear @s" >/dev/null
ctl give minecraft:oak_planks 8 >/dev/null || fail "cannot give the planks"
ctl wait 4
for cell in 300 301 302 303 305 306 307 308; do
    put_one minecraft:oak_planks $cell
done
ctl wait 5
result=$(container_item 309)
echo "the 8-plank ring's result slot reads: $result"
[ "$result" = "minecraft:chest" ] || fail "the 8-plank ring's result is '$result', expected minecraft:chest"
# A stone in the centre changes the result to none.
ctl give minecraft:stone 1 >/dev/null || fail "cannot give the stone"
ctl wait 4
put_one minecraft:stone 304
ctl wait 5
[ "$(container_item 309)" = "" ] \
    || fail "the result with a stone in the grid reads '$(container_item 309)', expected none"
echo "a stone in the centre cell changes the result to none"
take_one 304
ctl wait 5
[ "$(container_item 309)" = "minecraft:chest" ] \
    || fail "the result did not come back after the stone was removed ('$(container_item 309)')"
# Take the result: the grid is consumed and the player carries one chest.
take_one 309
carried=$(count_item minecraft:chest)
[ "$carried" = 1 ] || fail "the player carries $carried chests, expected 1"
grid_left=0
for cell in 300 301 302 303 304 305 306 307 308; do
    [ -z "$(container_item $cell)" ] || grid_left=$((grid_left + 1))
done
[ "$grid_left" = 0 ] || fail "$grid_left grid cells still hold something after the take"
echo "the take consumed the grid and the player carries one chest"
ctl close >/dev/null 2>&1 || true
ctl wait 3
# `powered` binds from a redstone block beside it (`FancyCrafterBlock.neighborChanged`).
ctl setblock $((FCX - 1)) $FCY $FCZ minecraft:redstone_block >/dev/null \
    || fail "cannot set the redstone block"
ctl wait 6
assert_prop "$(full_state $FCX $FCY $FCZ)" powered true
echo "powered binds from a redstone block: $(full_state $FCX $FCY $FCZ)"
ctl setblock $((FCX - 1)) $FCY $FCZ minecraft:air >/dev/null
ctl wait 6
assert_prop "$(full_state $FCX $FCY $FCZ)" powered false
echo "and clears when it goes: $(full_state $FCX $FCY $FCZ)"
# A comparator answers the filled grid cells (`getRedstoneSignal`).
ctl setblock $((FCX + 1)) $FCY $FCZ "minecraft:comparator[facing=west]" >/dev/null \
    || fail "cannot place the comparator"
ctl setblock $((FCX + 2)) $FCY $FCZ minecraft:redstone_wire >/dev/null \
    || fail "cannot place the wire"
ctl command "clear @s" >/dev/null
ctl give minecraft:oak_planks 8 >/dev/null || fail "cannot give the second planks"
ctl wait 4
open_menu $FCX $FCY $FCZ south
for cell in 300 301 302 303 305 306 307 308; do
    put_one minecraft:oak_planks $cell
done
ctl close >/dev/null 2>&1 || true
ctl wait 20
power=$(wire_power $((FCX + 2)) $FCY $FCZ)
echo "comparator wire power with 8 filled grid cells: ${power:-none}"
[ "$power" = 8 ] || fail "the comparator answered ${power:-none}, expected 8"
# While powered the crafter crafts on its own and pushes the result into the
# container it faces (`FancyCrafterBlockEntity.tick`).
say "a powered fancy crafter crafts and pushes its result into the chest it faces"
ctl setblock $FCX $FCY $((FCZ + 1)) minecraft:chest >/dev/null || fail "cannot set the front chest"
ctl setblock $((FCX - 1)) $FCY $FCZ minecraft:redstone_block >/dev/null \
    || fail "cannot power the crafter"
ctl wait 20
ctl command "tp @s $FCX.5 $FCY $((FCZ + 2)).5 180 20" >/dev/null
ctl wait 4
open_menu $FCX $FCY $((FCZ + 1)) south
in_chest=$(container_item 300)
echo "the front chest's first slot: $in_chest"
[ "$in_chest" = "minecraft:chest" ] \
    || fail "the auto-craft put '$in_chest' into the front chest, expected minecraft:chest"
ctl close >/dev/null 2>&1 || true
ctl wait 3
open_menu $FCX $FCY $FCZ south
left=$(ctl screen | jq '[.slots[] | select(.slot >= 300 and .slot <= 308) | select(.item != null)] | length')
echo "grid cells left after the auto-craft: $left"
[ "$left" = 0 ] || fail "$left grid cells survived the auto-craft"
ctl close >/dev/null 2>&1 || true
ctl wait 3
ctl setblock $((FCX - 1)) $FCY $FCZ minecraft:air >/dev/null
ctl command "tp @s $((FCX + 2)).5 $FCY $((FCZ + 2)).5 135 25" >/dev/null
ctl wait 6
ctl screenshot "${SHOT_DIR:-$SCRATCH}/fancy-crafter.png" >/dev/null 2>&1 \
    || echo "screenshot unavailable in this run (text assertions only)"

# ------------------------------------------------------------- the clipboard
# `BCBlocks.CLIPBOARD` is a facing block entity (`ClipboardBlockEntity`) holding
# `ClipboardContent`: a title, an active page and up to fifty pages of nine
# lines and nine checkboxes. The editor is a client screen, replaced here by
# /bibliocraft clipboard; the item carries the content in its custom data, the
# block gets it on placement and gives it back on the drop. Its own stone floor
# at y=83 keeps it clear of every other phase.
say "the clipboard stores pages on its block entity and its item"
CBX=28
CBZ=2
CBY=84
end "fill 26 83 0 30 83 4 minecraft:stone"
end "fill 26 84 0 30 85 4 minecraft:air"
ctl command "gamemode creative @s" >/dev/null
ctl wait 4
ctl command "clear @s" >/dev/null
ctl command "tp @s $CBX.5 $CBY $((CBZ + 2)).5 180 20" >/dev/null
ctl wait 4
ctl give bibliocraft:clipboard 1 >/dev/null || fail "cannot give the clipboard"
ctl wait 4
ctl select bibliocraft:clipboard >/dev/null || fail "cannot select the clipboard"
ctl wait 2
clip_reply() { # args...
    ctl chat "/bibliocraft clipboard $*" >/dev/null
    ctl wait 4
    # `ctl messages` is newest first: the reply to this command is the first.
    ctl messages 40 | jq -r '.chat[]' | grep -o "BIBLIO_CLIPBOARD .*" | head -1
}
clip_field() { echo "$1" | grep -o " $2=[^ ]*" | head -1 | cut -d= -f2; }
reply=$(clip_reply held)
echo "fresh clipboard readout: $reply"
[ -n "$reply" ] || fail "the clipboard readout answered nothing"
[ "$(clip_field "$reply" title)" = "-" ] || fail "a fresh clipboard's title reads '$(clip_field "$reply" title)': $reply"
[ "$(clip_field "$reply" active)" = 0 ] || fail "a fresh clipboard is on page $(clip_field "$reply" active)"
[ "$(clip_field "$reply" pages)" = 1 ] || fail "a fresh clipboard has $(clip_field "$reply" pages) pages"
[ "$(clip_field "$reply" box0)" = empty ] || fail "a fresh clipboard's first checkbox reads '$(clip_field "$reply" box0)'"
# The screen's edits through the command: title, line, checkbox and the two
# page buttons.
clip_reply held title Notes >/dev/null
clip_reply held line 0 HELLO >/dev/null
clip_reply held box 0 >/dev/null
clip_reply held next >/dev/null
clip_reply held line 1 SECOND >/dev/null
clip_reply held prev >/dev/null
reply=$(clip_reply held)
echo "edited clipboard readout: $reply"
[ "$(clip_field "$reply" title)" = Notes ] || fail "the title reads '$(clip_field "$reply" title)': $reply"
[ "$(clip_field "$reply" active)" = 0 ] || fail "prev did not return to page 0: $reply"
[ "$(clip_field "$reply" pages)" = 2 ] || fail "next did not make a second page: $reply"
[ "$(clip_field "$reply" filled)" = 1 ] || fail "page 0 has $(clip_field "$reply" filled) filled lines, expected 1: $reply"
[ "$(clip_field "$reply" line0)" = HELLO ] || fail "line 0 reads '$(clip_field "$reply" line0)': $reply"
[ "$(clip_field "$reply" box0)" = check ] || fail "the first checkbox reads '$(clip_field "$reply" box0)': $reply"
# Line 9 is outside the nine: refused and nothing changes.
clip_reply held line 9 NOPE >/dev/null
msgs=$(ctl messages 40 | jq -r '.chat[]')
grep -q "line-out-of-range" <<< "$msgs" || fail "writing line 9 was not refused: $msgs"
[ "$(clip_field "$(clip_reply held)" line0)" = HELLO ] || fail "the refused write changed line 0"
echo "line 9 is refused and line 0 still reads HELLO"
# Placing copies the item's content into the block entity.
reply=$(ctl place $CBX $CBY $CBZ --item bibliocraft:clipboard 2>&1) \
    || { echo "place reply: $reply"; fail "cannot place the clipboard at $CBX,$CBY,$CBZ"; }
ctl wait 20
[ "$(block_state $CBX $CBY $CBZ)" = "bibliocraft:clipboard" ] || fail "the clipboard was not placed"
assert_prop "$(full_state $CBX $CBY $CBZ)" facing south
echo "clipboard placed: $(full_state $CBX $CBY $CBZ)"
reply=$(clip_reply $CBX $CBY $CBZ)
echo "placed clipboard readout: $reply"
[ "$(clip_field "$reply" title)" = Notes ] || fail "the placed block's title reads '$(clip_field "$reply" title)': $reply"
[ "$(clip_field "$reply" pages)" = 2 ] || fail "the placed block has $(clip_field "$reply" pages) pages: $reply"
[ "$(clip_field "$reply" line0)" = HELLO ] || fail "the placed block's line 0 reads '$(clip_field "$reply" line0)': $reply"
[ "$(clip_field "$reply" box0)" = check ] || fail "the placed block's first checkbox reads '$(clip_field "$reply" box0)': $reply"
stored=$(end "data get block $CBX $CBY $CBZ clipboard_content.title" | jq -r '.chat[]?' | head -1)
echo "stored title: $stored"
case "$stored" in *Notes*) ;; *) fail "the block entity does not store the title: $stored" ;; esac
# The click: `ClipboardBlockEntity` extends BlockEntity and is no container
# (`slots(CLIPBOARD)`/`menu(CLIPBOARD)` are None in runtime.rs), so a click opens
# no menu - the measured answer to a brief that expected a slot menu. A vanilla
# barrel clicked the same way is the differential: it opens its 27-slot menu,
# so the click itself works and the clipboard's silence is its own.
ctl command "clear @s" >/dev/null
ctl wait 3
ctl interact $CBX $CBY $CBZ south >/dev/null || fail "the click on the clipboard failed"
ctl wait 6
screen=$(ctl state | jq -r '.screen // ""')
echo "clipboard click screen: $screen"
[ "$screen" = "playing" ] || fail "clicking the clipboard opened '$screen': ClipboardBlockEntity is no container"
ctl command "setblock 28 84 3 minecraft:barrel" >/dev/null || fail "cannot set the click differential barrel"
open_menu 28 84 3 south
[ "$(container_slots)" = 27 ] || fail "the barrel differential opened $(container_slots) slots, not 27"
echo "a barrel click opens 27 slots (the differential), the clipboard click opens none"
ctl close >/dev/null 2>&1 || true
ctl command "setblock 28 84 3 minecraft:air" >/dev/null
ctl wait 2
# No survival rule: `ClipboardBlock` overrides no `canSurvive`, so removing the
# block below it leaves it (the label, which declares one, goes with its support).
ctl command "setblock 28 83 2 minecraft:air" >/dev/null
ctl wait 3
[ "$(block_state $CBX $CBY $CBZ)" = "bibliocraft:clipboard" ] \
    || fail "the clipboard went with its support: it declares no survival rule"
echo "the clipboard stays when its support is removed (it declares no survival rule)"
ctl command "setblock 28 83 2 minecraft:stone" >/dev/null
ctl wait 2
ctl screenshot "${SHOT_DIR:-$SCRATCH}/clipboard.png" >/dev/null 2>&1 \
    || echo "screenshot unavailable in this run (text assertions only)"
# The block's loot table resolves on the real block state (the route the seat
# back's type-conditioned loot proved). This separates a broken table from a
# break that simply reports no drops.
ctl command "clear @s" >/dev/null
ctl command "loot give @s mine $CBX $CBY $CBZ" >/dev/null || fail "the loot command was refused"
ctl wait 3
ctl select bibliocraft:clipboard >/dev/null 2>&1 \
    || fail "the clipboard loot table gave nothing through /loot give @s mine"
echo "the clipboard loot table resolves: /loot gave one"
ctl command "clear @s" >/dev/null
ctl wait 2
# Breaking gives the content back on the dropped item; picked up it reads the
# same. The hand is emptied first: a creative placement keeps its stack, and a
# still-held clipboard would make the read-back vacuous. The 20-tick wait after
# the game mode change and the held tool are the recorded survival-break
# pattern (slice 1's trap: a break before the client settles mines as creative,
# which drops nothing).
ctl command "clear @s" >/dev/null
ctl command "gamemode survival @s" >/dev/null
ctl wait 20
ctl command "clear @s" >/dev/null
ctl command "kill @e[type=minecraft:item]" >/dev/null
ctl give minecraft:iron_axe 1 >/dev/null
ctl wait 4
ctl select minecraft:iron_axe >/dev/null || fail "cannot select the axe"
ctl wait 4
[ "$(ctl state | jq -r '.gamemode')" = "survival" ] || fail "the client is not in survival"
ctl look-at-block $CBX $CBY $CBZ >/dev/null || true
broken=$(ctl break $CBX $CBY $CBZ) || { echo "break reply: $broken"; fail "cannot break the clipboard"; }
echo "break reply: $broken"
[ "$(echo "$broken" | jq -r '.block')" = "minecraft:air" ] || fail "the clipboard did not break"
# The ctl's drops field is a client-side observation; the pickup below is the
# hard proof that the block gave its item (and the content) back.
echo "break report: drops=$(echo "$broken" | jq -r '.drops["bibliocraft:clipboard"] // 0') picked_up=$(echo "$broken" | jq -r '.picked_up["bibliocraft:clipboard"] // 0') left=$(echo "$broken" | jq -r '.items_left_on_ground // 0')"
ctl command "tp @s $CBX.5 $CBY $CBZ.5" >/dev/null
ctl wait 20
ctl command "clear @s minecraft:iron_axe" >/dev/null
ctl wait 3
ctl select bibliocraft:clipboard >/dev/null || fail "the broken clipboard left no clipboard to pick up"
ctl wait 3
reply=$(clip_reply held)
echo "picked-up clipboard readout: $reply"
[ "$(clip_field "$reply" title)" = Notes ] || fail "the picked-up item's title reads '$(clip_field "$reply" title)': $reply"
[ "$(clip_field "$reply" pages)" = 2 ] || fail "the picked-up item has $(clip_field "$reply" pages) pages: $reply"
[ "$(clip_field "$reply" line0)" = HELLO ] || fail "the picked-up item's line 0 reads '$(clip_field "$reply" line0)': $reply"
echo "the content survived the break and the pickup"
# Every declared state binds: facing x waterlogged.
say "the clipboard's 8 declared states bind"
CB=0
for facing in north east south west; do
    for wl in false true; do
        ctl setblock 30 84 4 "bibliocraft:clipboard[facing=$facing,waterlogged=$wl]" >/dev/null \
            || fail "setblock clipboard $facing/$wl failed"
        ctl wait 1
        got=$(full_state 30 84 4)
        assert_prop "$got" facing "$facing"
        assert_prop "$got" waterlogged "$wl"
        CB=$((CB + 1))
    done
done
echo "$CB declared states bind (facing x waterlogged)"
# An empty hand is refused by the held readout.
ctl command "clear @s" >/dev/null
ctl command "gamemode creative @s" >/dev/null
ctl wait 4
reply=$(clip_reply held)
echo "empty-hand readout: $reply"
case "$reply" in *error=empty-hand*) ;; *) fail "the empty-hand readout is not an error: $reply" ;; esac

# ------------------------------------------------------ slotted book (slice 27)
# `SlottedBookItem.use` opens `SlottedBookMenu` from the held stack: one
# container slot backed by that stack's `minecraft:container` component, so its
# contents survive closing and reopening the menu. `SlottedBookSlot.mayPlace`
# refuses another slotted book (`can_fit_inside_container_items`).
say "the slotted book's one-slot item container and menu"
ctl close >/dev/null 2>&1 || true
ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4
ctl give bibliocraft:slotted_book 1 >/dev/null || fail "cannot give the slotted book"
ctl give minecraft:diamond 1 >/dev/null || fail "cannot give the diamond for the slotted book"
ctl wait 4
ctl select bibliocraft:slotted_book >/dev/null || fail "cannot select the slotted book"
ctl wait 2
ctl use-item >/dev/null || fail "using the slotted book failed"
ctl wait-for screen container --timeout 10 >/dev/null \
    || fail "using the slotted book opened no menu (screen=$(ctl state | jq -r '.screen // ""'))"
ctl wait 3
[ "$(container_slots)" = 1 ] \
    || fail "the slotted book menu shows $(container_slots) container slots, expected 1"
echo "slotted book menu opened with 1 container slot"
from=$(slot_with minecraft:diamond)
[ -n "$from" ] || fail "no diamond in the inventory to put in the slotted book"
ctl click-slot "$from" >/dev/null || fail "cannot pick up the diamond"
ctl wait 2
ctl click-slot 300 >/dev/null || fail "cannot put the diamond in the slotted book's slot"
ctl wait 4
[ "$(container_item 300)" = "minecraft:diamond" ] \
    || fail "the slotted book slot 300 holds '$(container_item 300)', expected minecraft:diamond"
comps=$(ctl command 'data get entity @s SelectedItem.components."minecraft:container"' \
    | jq -r '.chat[]?' | head -3)
echo "held slotted book container component: $comps"
case "$comps" in *minecraft:diamond*) ;; *) fail "the held stack's minecraft:container does not hold the diamond: $comps" ;; esac
echo "container_item 300 reads minecraft:diamond and the held stack's minecraft:container carries it"
ctl screenshot "${SHOT_DIR:-$SCRATCH}/slotted-book.png" >/dev/null 2>&1 \
    || echo "screenshot unavailable in this run (text assertions only)"
# Closing and reopening the menu reads the same stack, so the diamond stays.
ctl close >/dev/null
ctl wait-for screen playing --timeout 10 >/dev/null 2>&1 || true
ctl wait 4
ctl use-item >/dev/null || fail "reusing the slotted book failed"
ctl wait-for screen container --timeout 10 >/dev/null || fail "the slotted book did not reopen its menu"
ctl wait 3
[ "$(container_slots)" = 1 ] || fail "the reopened slotted book menu has $(container_slots) slots"
[ "$(container_item 300)" = "minecraft:diamond" ] \
    || fail "the diamond did not survive close and reopen: slot 300 reads '$(container_item 300)'"
echo "the diamond survives close and reopen on the held stack"
# `ViewSlot`: another slotted book in the inventory is view-only (no pickup,
# no placement), and `SlottedBookSlot.mayPlace` refuses a slotted book in the
# book's own container slot (proven by the unit rule and the loop-context part).
ctl give bibliocraft:slotted_book 1 >/dev/null
ctl wait 4
selected=$(ctl state | jq -r '.selected // 0')
second=$(ctl screen | jq -r --argjson sel "$selected" '[.slots[] | select(.item == "bibliocraft:slotted_book" and .slot < 100 and .slot != $sel)][0].slot // ""')
[ -n "$second" ] || fail "no second slotted book in the inventory for the view-slot check"
ctl click-slot "$second" >/dev/null || true
ctl wait 3
still=$(ctl screen | jq -r --arg s "$second" '[.slots[] | select(.slot == ($s | tonumber))][0].item // ""')
[ "$still" = "bibliocraft:slotted_book" ] || fail "the second slotted book was picked up (view slot mayPickup failed)"
ctl give minecraft:stone 1 >/dev/null
ctl wait 3
stone=$(slot_with minecraft:stone)
[ -n "$stone" ] || fail "no stone in the inventory for the view-slot placement check"
ctl click-slot "$stone" >/dev/null || fail "cannot pick up the stone"
ctl wait 2
ctl click-slot "$second" >/dev/null || true
ctl wait 3
still=$(ctl screen | jq -r --arg s "$second" '[.slots[] | select(.slot == ($s | tonumber))][0].item // ""')
[ "$still" = "bibliocraft:slotted_book" ] || fail "a stone replaced the second slotted book (view slot mayPlace failed)"
ctl click-slot "$stone" >/dev/null || true
ctl wait 2
echo "the second slotted book's inventory slot is view-only: no pickup and no placement"
# Taking the diamond back out empties the slot.
ctl close >/dev/null
ctl wait-for screen playing --timeout 10 >/dev/null 2>&1 || true
ctl wait 4
ctl use-item >/dev/null || fail "reopening the slotted book failed"
ctl wait-for screen container --timeout 10 >/dev/null || fail "no menu on the third use"
ctl wait 3
ctl click-slot 300 >/dev/null || fail "cannot take the diamond out of the slotted book"
ctl wait 4
[ -z "$(container_item 300)" ] \
    || fail "the slotted book slot 300 still holds '$(container_item 300)' after taking the diamond"
echo "the diamond was taken back out and slot 300 is empty"
ctl close >/dev/null
ctl wait-for screen playing --timeout 10 >/dev/null 2>&1 || true
ctl wait 2

# ------------------------------------------------------------- unknown ids
say "unknown ids are refused"
if ctl give bibliocraft:not_a_block 1 >/dev/null 2>&1; then
    fail "give bibliocraft:not_a_block succeeded"
fi
for id in bogus_bookcase bogus_shelf bogus_seat bogus_desk_bell; do
    ctl setblock 40 80 20 "bibliocraft:$id" >/dev/null 2>&1 || true
    [ "$(block_state 40 80 20)" = "minecraft:air" ] || fail "bibliocraft:$id became a block"
done
echo "unknown block/item ids are refused"

if [ "$COUNTERFACTUAL" = 1 ]; then
    say "counterfactual: the vanilla template has no waterlogged state"
    if ctl setblock 29 80 20 "minecraft:white_glazed_terracotta[waterlogged=true]" >/dev/null 2>&1; then
        fail "minecraft:white_glazed_terracotta accepted waterlogged=true"
    fi
    [ "$(block_state 29 80 20)" = "minecraft:air" ] || fail "the refused vanilla state left a block"
    echo "vanilla white_glazed_terracotta refuses waterlogged=true"

    say "counterfactual: break the vanilla template and assert no Bibliocraft drop"
    ctl command "setblock 28 80 20 minecraft:white_glazed_terracotta" >/dev/null || fail "cannot set the counterfactual white glazed terracotta"
    ctl command "tp @s 28.5 80 22.5" >/dev/null
    ctl wait 3
    ctl command "gamemode survival @s" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl give minecraft:diamond_pickaxe 1 >/dev/null
    ctl select minecraft:diamond_pickaxe >/dev/null 2>&1 || ctl select 1 >/dev/null
    ctl wait 3
    ctl look-at-block 28 80 20 >/dev/null || true
    broken=$(ctl break 28 80 20) || { echo "break reply: $broken"; fail "cannot break the counterfactual white glazed terracotta"; }
    echo "$broken" | jq -c '{block,block_before,drops}'
    [ "$(echo "$broken" | jq -r '.block')" = "minecraft:air" ] || fail "counterfactual white glazed terracotta did not break"
    vanilla=$(echo "$broken" | jq -r '.drops["minecraft:white_glazed_terracotta"] // 0')
    [ "$vanilla" -ge 1 ] || fail "counterfactual white glazed terracotta dropped $vanilla of itself"
    for item in oak_bookcase oak_shelf black_oak_seat desk_bell; do
        got=$(echo "$broken" | jq -r --arg i "bibliocraft:$item" '.drops[$i] // 0')
        [ "$got" -eq 0 ] || fail "counterfactual white glazed terracotta dropped $got bibliocraft:$item"
    done
    echo "COUNTERFACTUAL PASS: the vanilla template has no waterlogged state and drops no Bibliocraft item"
fi

if [ "$SELFTEST" = 1 ]; then
    # The slotted book's own fail-capable assertion (this slice): expect two
    # container slots where the menu has one (must fail naming the observed 1).
    ctl command "gamemode creative @s" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl wait 3
    ctl close >/dev/null 2>&1 || true
    ctl give bibliocraft:slotted_book 1 >/dev/null || fail "cannot give the selftest slotted book"
    ctl wait 4
    ctl select bibliocraft:slotted_book >/dev/null || fail "cannot select the selftest slotted book"
    ctl wait 2
    ctl use-item >/dev/null || fail "cannot use the selftest slotted book"
    ctl wait-for screen container --timeout 10 >/dev/null \
        || fail "SELFTEST: the slotted book opened no menu (must fail only on the slot count)"
    ctl wait 3
    got=$(container_slots)
    [ "$got" = 2 ] \
        || fail "SELFTEST: expected the slotted book menu to show 2 container slots, found '$got' (selftest, must fail) - the slotted-book assertion can fail (this exit 1 is the proof)"
    ctl close >/dev/null 2>&1 || true
    # The clipboard's own fail-capable assertion: a fresh clipboard reads one
    # page, never 99 (this must fail naming the observed count).
    ctl command "gamemode creative @s" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl wait 3
    ctl give bibliocraft:clipboard 1 >/dev/null || fail "cannot give the selftest clipboard"
    ctl wait 4
    ctl select bibliocraft:clipboard >/dev/null || fail "cannot select the selftest clipboard"
    ctl wait 2
    reply=$(clip_reply held)
    got=$(clip_field "$reply" pages)
    [ "$got" = 99 ] \
        || fail "SELFTEST: expected the clipboard to read 99 pages, found '$got' ($reply) (selftest, must fail) - the clipboard assertion can fail (this exit 1 is the proof)"
    # The seat back's own fail-capable assertion first (this slice): re-place
    # the seat and a tall red spruce back, then expect raised - the block reads
    # tall (this must fail naming the observed type).
    ctl command "gamemode creative @s" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl setblock $SBX 80 $SBZ minecraft:air >/dev/null || true
    ctl setblock $SBX 81 $SBZ minecraft:air >/dev/null || true
    ctl command "tp @s $SBX.5 80 $((SBZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    ctl give bibliocraft:black_oak_seat 1 >/dev/null || fail "cannot give the selftest seat"
    ctl wait 4
    place_wood $SBX $SBZ bibliocraft:black_oak_seat
    ctl command "clear @s" >/dev/null
    ctl give bibliocraft:red_spruce_tall_seat_back 1 >/dev/null \
        || fail "cannot give the selftest seat back"
    ctl wait 4
    ctl command "tp @s $SBX.5 80 $((SBZ + 1)).5 180 45" >/dev/null
    ctl wait 4
    ctl place $SBX 81 $SBZ --item bibliocraft:red_spruce_tall_seat_back >/dev/null \
        || fail "cannot place the selftest seat back"
    ctl wait 10
    got=$(prop "$(full_state $SBX 81 $SBZ)" type)
    [ "$got" = "raised" ] \
        || fail "SELFTEST: expected the seat back to read type=raised, found '$got' (selftest, must fail) - the seat-back assertion can fail (this exit 1 is the proof)"
    # The fancy crafter's own fail-capable assertion first (this slice): after
    # the auto-craft its grid is empty, so its result slot never reads a stone
    # (this must fail naming it).
    ctl command "gamemode creative @s" >/dev/null
    ctl command "tp @s $FCX.5 $FCY $((FCZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    open_menu $FCX $FCY $FCZ south
    got=$(container_item 309)
    [ "$got" = "minecraft:stone" ] \
        || fail "SELFTEST: expected the fancy crafter result slot to hold minecraft:stone, found '$got' (selftest, must fail) - the fancy-crafter assertion can fail (this exit 1 is the proof)"
    ctl close >/dev/null 2>&1 || true
    # The fancy sign's own fail-capable assertion first (this slice): its front
    # holds the line written above, never SIGN (this must fail naming it).
    got=$(sign_field "$(sign_reply $FSX $SIGNY $FSZ)" front)
    [ "$got" = "SIGN" ] \
        || fail "SELFTEST: expected the fancy sign front to read SIGN, found '$got' (selftest, must fail) - the fancy-sign assertion can fail (this exit 1 is the proof)"
    # The tool rack's own fail-capable assertion first (this slice): slot 0
    # holds the iron axe placed above, never a stone (this must fail naming it).
    ctl command "gamemode creative @s" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl command "tp @s $TRX.5 80 $((TRZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    click_rack $TRX.3 80.2 $TRZ.4375
    ctl wait-for screen container --timeout 10 >/dev/null 2>&1 \
        || fail "the selftest click did not open the tool rack menu"
    got=$(container_item 300)
    [ "$got" = "minecraft:stone" ] \
        || fail "SELFTEST: expected the tool rack slot 0 to hold minecraft:stone, found '$got' (selftest, must fail) - the tool-rack assertion can fail (this exit 1 is the proof)"
    ctl close >/dev/null 2>&1 || true
    # The armour stand's own fail-capable assertion first (this slice): its head
    # slot reads empty here, never a stone (this must fail naming it).
    ctl command "gamemode creative @s" >/dev/null
    ctl command "tp @s $ASX.5 80 $((ASZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    ctl command "clear @s" >/dev/null
    ctl give bibliocraft:oak_fancy_armor_stand 1 >/dev/null || fail "cannot give the selftest armour stand"
    ctl wait 4
    place_wood $ASX $ASZ bibliocraft:oak_fancy_armor_stand
    ctl command "clear @s" >/dev/null
    ctl wait 3
    open_menu $ASX 80 $ASZ south
    got=$(container_item 300)
    [ "$got" = "minecraft:stone" ] \
        || fail "SELFTEST: expected the armour stand head slot to hold minecraft:stone, found '$got' (selftest, must fail) - the armour-stand assertion can fail (this exit 1 is the proof)"
    ctl close >/dev/null 2>&1 || true
    # The label's own fail-capable assertion first (this slice): its slot 0
    # holds the written book placed above, never a stone (this must fail
    # naming it).
    ctl command "gamemode creative @s" >/dev/null
    ctl command "tp @s $LBX.5 80 $((LBZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    ctl interact $LBX 80 $LBZ south --sneak >/dev/null 2>&1 || true
    ctl wait-for screen container --timeout 10 >/dev/null 2>&1 \
        || fail "the selftest sneak click did not open the label menu"
    got=$(container_item 300)
    [ "$got" = "minecraft:stone" ] \
        || fail "SELFTEST: expected the label slot 0 to hold minecraft:stone, found '$got' (selftest, must fail) - the label assertion can fail (this exit 1 is the proof)"
    ctl close >/dev/null 2>&1 || true
    ctl wait 3
    # The printing table's own fail-capable assertion first (this slice): its
    # result slot is empty after the take, never a stone (this must fail).
    ctl command "tp @s $PBX.5 80 $((PBZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    open_menu $PBX 80 $PBZ south
    got=$(container_item 310)
    [ "$got" = "minecraft:stone" ] \
        || fail "SELFTEST: expected the printing table result slot to hold minecraft:stone, found '$got' (selftest, must fail) - the printing-table assertion can fail (this exit 1 is the proof)"
    ctl close >/dev/null 2>&1 || true
    ctl wait 3
    # The typewriter's own fail-capable assertion first (this slice): its output
    # slot is empty after the take, never a stone (this must fail naming it).
    got=$(typewriter_field "$(typewriter_reply $TWX 80 $TWZ)" output)
    [ "$got" = "minecraft:stone" ] \
        || fail "SELFTEST: expected the typewriter output slot to hold minecraft:stone, found '$got' (selftest, must fail) - the typewriter assertion can fail (this exit 1 is the proof)"
    # The clock's own fail-capable assertion first (this slice): the clock at
    # noon reads hands 0, never 90 (this must fail naming it).
    ctl command "time set 6000" >/dev/null
    ctl wait 4
    reply=$(clock_reply $CLX 80 $CLZ)
    got=$(clock_field "$reply" hands)
    [ "$got" = "90.00" ] \
        || fail "SELFTEST: expected the noon clock hands to read 90.00, found '$got' (selftest, must fail) - the clock assertion can fail (this exit 1 is the proof)"
    # The sword pedestal's own fail-capable assertion first (this slice): the
    # pedestal re-placed here reads empty, never a stone (this must fail
    # naming it).
    ctl command "gamemode creative @s" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl command "tp @s $SWX.5 80 $((SWZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    ctl give bibliocraft:sword_pedestal 1 >/dev/null || fail "cannot give the selftest sword pedestal"
    ctl wait 4
    place_wood $SWX $SWZ bibliocraft:sword_pedestal
    got=$(pedestal_item $SWX $SWZ)
    [ "$got" = "minecraft:stone" ] \
        || fail "SELFTEST: expected the sword pedestal slot 0 to hold minecraft:stone, found '$got' (selftest, must fail) - the sword-pedestal assertion can fail (this exit 1 is the proof)"
    # The dinner plate's own fail-capable assertion first (this slice): a
    # freshly filled plate reads progress=0, never 3 (this must fail naming it).
    ctl command "gamemode creative @s" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl command "tp @s $PLX.5 80 $((PLZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    ctl give bibliocraft:dinner_plate 1 >/dev/null || fail "cannot give the selftest dinner plate"
    ctl give minecraft:cooked_beef 1 >/dev/null || fail "cannot give the selftest beef"
    ctl wait 4
    place_wood $PLX $PLZ bibliocraft:dinner_plate
    ctl select minecraft:cooked_beef >/dev/null || fail "cannot select the selftest beef"
    ctl wait 3
    ctl interact $PLX 80 $PLZ up >/dev/null || fail "cannot click the selftest plate"
    ctl wait 5
    got=$(full_state $PLX 80 $PLZ)
    case "$got" in *"progress=3"*) ;; *) fail "SELFTEST: expected the dinner plate to read progress=3, found '$got' (selftest, must fail) - the dinner-plate assertion can fail (this exit 1 is the proof)" ;; esac
    # The disc rack's own fail-capable assertion first (this slice): the rack
    # re-placed here holds a disc in slot 0, never a stone (this must fail
    # naming it).
    ctl command "gamemode creative @s" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl command "tp @s $DX.5 80 $((DZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    ctl give bibliocraft:disc_rack 1 >/dev/null || fail "cannot give the selftest disc rack"
    ctl give minecraft:music_disc_cat 1 >/dev/null || fail "cannot give the selftest disc"
    ctl wait 4
    place_wood $DX $DZ bibliocraft:disc_rack
    open_menu $DX 80 $DZ up
    put_one minecraft:music_disc_cat 300
    got=$(container_item 300)
    [ "$got" = "minecraft:stone" ] \
        || fail "SELFTEST: expected the disc rack slot 0 to hold minecraft:stone, found '$got' (selftest, must fail) - the disc-rack assertion can fail (this exit 1 is the proof)"
    ctl close >/dev/null 2>&1 || true
    # The cookie jar's own fail-capable assertion (slice 13): the jar
    # re-placed here holds a cookie in slot 0, never a stone (this must fail
    # naming it).
    ctl command "gamemode creative @s" >/dev/null
    ctl command "clear @s" >/dev/null
    ctl command "tp @s $JX.5 80 $((JZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    ctl give bibliocraft:cookie_jar 1 >/dev/null || fail "cannot give the selftest cookie jar"
    ctl give minecraft:cookie 1 >/dev/null || fail "cannot give the selftest cookie"
    ctl wait 4
    place_wood $JX $JZ bibliocraft:cookie_jar
    open_menu $JX 80 $JZ south
    put_one minecraft:cookie 300
    got=$(container_item 300)
    [ "$got" = "minecraft:stone" ] \
        || fail "SELFTEST: expected the cookie jar slot 0 to hold minecraft:stone, found '$got' (selftest, must fail) - the cookie-jar assertion can fail (this exit 1 is the proof)"
    ctl close >/dev/null 2>&1 || true
    # The potion shelf's own fail-capable assertion (slice 12): slot 0
    # holds the glass bottle placed above, never a stone (this must fail
    # naming it).
    ctl command "clear @s" >/dev/null
    ctl command "tp @s $PX.5 80 $((PZ + 2)).5 180 20" >/dev/null
    ctl wait 4
    click_shelf $PX.5 80.5 $PZ.25
    ctl wait-for screen container --timeout 10 >/dev/null 2>&1 \
        || fail "the selftest click did not open the potion shelf menu"
    got=$(container_item 300)
    [ "$got" = "minecraft:stone" ] \
        || fail "SELFTEST: expected the potion shelf slot 0 to hold minecraft:stone, found '$got' (selftest, must fail) - the potion-shelf assertion can fail (this exit 1 is the proof)"
    # The display case's own fail-capable assertion (slice 11): the
    # phase left the floor case closed, so it never reads open=true here
    # (this must fail naming it).
    got=$(full_state $DCX 80 $DCZ)
    case "$got" in *"open=true"*) ;; *) fail "SELFTEST: expected the display case to read open=true, found '$got' (selftest, must fail) - the display-case assertion can fail (this exit 1 is the proof)" ;; esac
    # The lanterns phase's own fail-capable assertion first (this slice): the
    # lantern stayed lit under a redstone block and was relit by the
    # firestarter, so it never reads lit=false here (this must fail naming it).
    got=$(full_state $MX 80 $MZ)
    case "$got" in *"lit=false"*) ;; *) fail "SELFTEST: expected the lantern to read lit=false, found '$got' (selftest, must fail) - the lantern assertion can fail (this exit 1 is the proof)" ;; esac
    # The lamps phase's own fail-capable assertion: the
    # standing lamp read type=standing above, never wall (this must fail naming it).
    got=$(full_state $LX 80 $LZ)
    case "$got" in *"type=wall"*) ;; *) fail "SELFTEST: expected the standing lamp to read type=wall, found '$got' (selftest, must fail) — the lamp assertion can fail (this exit 1 is the proof)" ;; esac
    # The colours phase's own fail-capable assertion first (this slice): the red
    # spruce seat read occupied=false above, never true (this must fail naming it).
    got=$(full_state $CX 80 $CZ)
    case "$got" in *"occupied=true"*) ;; *) fail "SELFTEST: expected the red spruce seat to read occupied=true, found '$got' (selftest, must fail) — the seat-colour assertion can fail (this exit 1 is the proof)" ;; esac
    # The woods phase's own fail-capable assertion first (this slice): the
    # crimson table connected to the oak one read type=one, never type=three
    # (this must fail naming it).
    got=$(full_state $((WX + 6)) 80 $WZ)
    case "$got" in *"type=three"*) ;; *) fail "SELFTEST: expected the crimson table to read type=three, found '$got' (selftest, must fail) — the wood-type assertion can fail (this exit 1 is the proof)" ;; esac
    # The table's own fail-capable assertion: the corner
    # table read curve/east in the default leg and is broken by its spill
    # leg, so it never reads type=three here (this must fail naming it).
    got=$(full_state $TX 80 $TZ)
    case "$got" in *"type=three"*) ;; *) fail "SELFTEST: expected the corner table to read type=three, found '$got' (selftest, must fail) — the table-state assertion can fail (this exit 1 is the proof)" ;; esac
    # The desk bell's own fail-capable assertion: the bell
    # rang a handful of times above, never 99, so this must fail on the real
    # package naming the observed count.
    if declare -F bell_reply >/dev/null; then
        reply=$(bell_reply)
        gotn=$(bell_rings "$reply")
        [ "$gotn" = 99 ] \
            || fail "SELFTEST: expected the desk bell to have rung 99 times, found '$gotn' ($reply) (selftest, must fail) — the desk-bell assertion can fail (this exit 1 is the proof)"
    fi
    # The enchanting bonus's own fail-capable assertion: the table counts 1 behind
    # the filled bookcase, never 99, so this must fail on the real package.
    if declare -F table_bookcases >/dev/null; then
        got=$(table_bookcases)
        [ "$got" = 99 ] \
            || fail "SELFTEST: expected the enchanting table to count 99 bookcases, found '$got' (selftest, must fail) — the enchanting-bonus assertion can fail (this exit 1 is the proof)"
    fi
    # Slice 2's own fail-capable assertion first: the bookcase's menu is 16 slots,
    # never a vanilla barrel's 27, so this must fail on the real package.
    ctl command "tp @s 8.5 80 18.5 180 20" >/dev/null
    ctl wait 6
    open_menu 8 80 16 south
    got=$(container_slots)
    [ "$got" = 27 ] \
        || fail "SELFTEST: expected the bookcase menu to show 27 slots, found '$got' (selftest, must fail) — the 16-slot assertion can fail (this exit 1 is the proof)"
    # And slice 1's, a real assertion on a real read, deliberately false: the
    # vanilla control cell holds plain air after its break, never a Bibliocraft block.
    got=$(block_state 28 80 20)
    [ "$got" = "bibliocraft:oak_bookcase" ] \
        || fail "SELFTEST: expected the vanilla control cell to be bibliocraft:oak_bookcase, found '$got' (selftest, must fail) — the differential assertion can fail (this exit 1 is the proof)"
fi

if [ "$COUNTERFACTUAL" = 1 ]; then
    echo "PASS (counterfactual): the slice-1 differentials hold and the storage phase ran against a vanilla barrel (27 slots, takes stone)"
else
    echo "PASS: 30 states bind, the bookcase faces the player from all four sides, all four blocks place and drop themselves, the vanilla white glazed terracotta control drops only itself, the five recipes craft while the wrong-ingredient controls are empty, the tags contain the blocks, the tab lists five and every item gives, the bookcase opens a 16-slot books-only menu whose redstone book answers its slot index on a comparator wire (and a plain book answers 0), a hopper fills it and another empties it into a chest, the shelf opens 4 slots and keeps a stone, the bookcase's enchanting bonus counts 0 empty (the filled count is blocked engine-side at this pin, see notes), the desk bell rings once on an empty-hand click and again on a powered support's neighbour change (a stone click rings nothing, counted at PlayLevelSoundEvent and read back through the bell readout), a broken bookcase spills its books and drops itself (a plain item placed again is empty), the table crafts, connects none/one/curve/straight in game, rests an item on its lone post but not in a straight run, and spills its display and cloth slots when broken, the other wood types carry the same families (a spruce bookcase opens 16 slots and answers a slot-3 redstone book with power 3, a spruce seat binds, crimson and oak tables connect to each other) while a wood type that does not exist is refused, the seat colour matrix places a red spruce seat (occupied=false, in the seat tag, which counts 192 entries) and refuses a seat in a wood type that does not exist, the fancy lamps place standing/hanging/wall by face (light 15 lit, 0 under a redstone block, relit when it is removed; 26 states bind; the delivered tag counts 17 gold + 17 iron) with the uncarried copper lamp refused, the fancy lanterns place standing/hanging/wall by face (light 15 lit; a redstone block changes nothing; an empty-hand click extinguishes to 0 and a firestarter relights to 15; 26 states bind; the delivered tag counts 17 gold + 17 iron) with the uncarried copper lantern refused, the potion shelf opens 12 slots and stores potions per clicked cell (a second potion in another cell, a stone refused by the tick and by a cell click that opens the menu instead, a shift-clicked stack clamped to one), a vanilla barrel is its menu differential, its 8 states bind and its delivered tags count 12 blocks + 12 items and 8 potion kinds, the cookie jar opens 8 slots and stores a cookie (a stack clamped to one, a stone refused), reads open=true with a comparator answer of 15 while its menu is open and open=false with 0 after it, its 4 states bind, its delivered cookie tag counts 1, a broken jar spills its cookies and drops itself, and a vanilla barrel is its differential, the disc racks open 9 slots and store discs per hit slot (a stack clamped to one, a stone refused), the wall form places from a side click and drops the floor item, a jukebox is their differential, a broken rack spills its discs, the dinner plate fills from a food click and bites to progress 1, 2, then 0 when the third bite eats it (the player fed, the slot empty), refuses a non-food item, binds its 8 states, drops itself and its stored food when broken (a composter is its differential), the sword pedestal stores a diamond sword by click (the empty hand takes it back, its comparator answers 15 full and 0 empty, a stone refused while a barrel keeps it) and drops itself and its sword when broken, the clocks read the day time on their hands (midnight and noon repeat on a 12-hour face), a 12:00 trigger chimes and drives a comparator 15 while it holds, the wall form places from a side click, and the two-high grandfather clock places both halves and drops itself from the lower one, the printing table binds a written page and leather into a written book (plain paper matches nothing, a lectern refuses the page), a label opens its 3-slot menu on a sneak click and stores a written book, forwards a plain click to the chest behind it (27 slots) while a stone behind opens nothing, lights its cell 15 from a stored glowstone and 0 when it is taken out, binds 8 states and its delivered tags count 12 + 12 (a label whose support is removed goes with it), the fancy armour stands place both halves (half=lower/upper, facing the look), open their 4-slot equipment menu, store a diamond helmet in the head slot and take it back, hand a chestplate back out of the head slot, take a chestplate into the chest slot from a hand click, the iron stand is its own block, a broken lower half removes both halves and drops the stand exactly once, 16 states bind, the tool rack opens its 4-slot menu and stores tools per clicked cell from its facing side (a stone refused, the back side stores nothing), a vanilla barrel is its differential, its 8 states bind and its delivered tags count 12 blocks + 12 items with the #c:tools filter, the fancy signs store a line per face (written through /bibliocraft sign, read back from the block entity and the command, the faces separate, line 16 refused), the honeycomb waxes and is spent while the axe unwaxes, the Dinnerbone-named item flips it, a side click places the wall form (which stores its own line and drops the floor item when broken), a ceiling click hangs the floor form, 16 floor + 8 wall states bind, its delivered tags count 24 blocks + 12 items with honeycomb wax, the fancy crafter opens its 18-slot crafting menu where an eight-plank ring yields a chest in the result slot, the take consumes the grid and leaves the player one chest, a stone in the grid yields no result, its powered state binds from and clears with a redstone block, a comparator answers its eight filled cells on a wire, a powered crafter pushes its crafted chest into the chest it faces and consumes its grid, the seat backs sit on a seat only (a tall red spruce back placed on the black oak seat reads type=tall facing south, the same item above stone is refused and kept, all 40 states bind, the delivered tags count 192 blocks and five type tags of 192 items, breaking the seat removes the back above it, and a broken back drops the item its type names), the clipboard's item content is edited through /bibliocraft clipboard held (a line outside the nine is refused), placing copies it into the block entity (read back from the block and its saved data), the break gives it back on the dropped item and the pickup reads it again, its 8 states bind and an empty hand is refused, the slotted book's shapeless recipe crafts and consumes both ingredients, using the book opens a one-slot menu backed by the stack's minecraft:container (a diamond in slot 300 persists across close and reopen and is taken back out; another slotted book's inventory slot is view-only), and unknown ids are refused"
fi
