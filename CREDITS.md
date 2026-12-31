# Ashbound credits

## Painted skill and boss icons

The PNG files in `godot/art/skills/` and `godot/art/bosses/` come from
**ParkEusung** on itch.io. They are released under **CC0 1.0 Universal
(public domain)**:
https://creativecommons.org/publicdomain/zero/1.0/

- Skill icons: https://parkeusung.itch.io/dark-fantasy-rpg-free-starter
  (Dark Fantasy RPG Icons & UI - Free Starter Pack, v1.0, `icons_128/`)
- Boss icons: https://parkeusung.itch.io/dark-fantasy-rpg-free-starter
  (Dark Fantasy Monsters & Bosses - Free Bonus Starter, v1.0, `icons_128/`)
- Item icons: https://parkeusung.itch.io/dark-fantasy-gear-free-starter
  (Dark Fantasy Weapons, Armor & Gear - Free Starter Pack, v1.0, `icons_128/`)

Changes: none. The 128 px PNG files are used as they are. The author
notes that the artwork was made with AI assistance and then processed
with scripts (cropping, background removal, resizing).

Used by `godot/main.gd`: `SKILL_ART` maps each skill id to a file in
`art/skills/`, `BOSS_ART` maps each boss id to a file in `art/bosses/`, and
`item_art_name()` maps each item (by slot, and by base type for weapons and
armor) to a file in `art/items/`.
The files are imported by Godot, so they are packed into
exported builds.

`godot/art/items/ember_bow.png` is from **Fantasy RPG Icons 3** by **Drummyfish**
on OpenGameArt (CC0 1.0, no credit needed):
https://opengameart.org/content/fantasy-rpg-icons-3 (file `icon_bow.png`)
Changes: the dark background was removed, and the bow was darkened and
slightly desaturated to match the other item icons.


## Pixel character sprites

The PNG atlases in `godot/art/sprites/` come from **16x16 DungeonTileset II
v1.7** by **0x72 (Robert)**, released under **CC0 1.0 Universal (public
domain)**:
- Source: https://0x72.itch.io/dungeontileset-ii
- Frames used from the mirror:
  https://github.com/ernestwwchin/myworld/tree/main/public/assets/vendor/0x72_dungeon/0x72_DungeonTilesetII_v1.7/frames

Changes: individual 16 px and 32 px frames were packed into nine-frame
horizontal atlases (idle frames 0-3, run frames 4-7, hit frame 8).
`chest_mimic` loops its three open frames, and `necromancer` repeats its four
animation frames. Used by `godot/arena.gd` for the animated fight scene and
by `godot/main.gd` for the Inventory portrait.


## Icons

The icons in `godot/art/icons/` are PNG files made from the SVG icons on
**game-icons.net**. They are used under the **Creative Commons Attribution 3.0
Unported (CC BY 3.0)** license:
https://creativecommons.org/licenses/by/3.0/

Source: https://game-icons.net (repository: https://github.com/game-icons/icons)

Changes: each SVG was turned into a 64 px PNG with a transparent background,
the black background square was removed, and the icons are tinted in the UI
(`godot/ui_kit.gd`). Godot imports the PNG files, so they are packed into
exported builds.

| File in `godot/art/icons/` | Author | Original icon |
|---|---|---|
| embers.png | Lorc | https://game-icons.net/1x1/lorc/burning-embers.html |
| heart.png | Lorc | https://game-icons.net/1x1/lorc/heart-inside.html |
| laurels.png | Lorc | https://game-icons.net/1x1/lorc/laurels.html |
| crystal.png | Lorc | https://game-icons.net/1x1/lorc/crystal-shine.html |
| scroll.png | Lorc | https://game-icons.net/1x1/lorc/scroll-unfurled.html |
| expand.png | Delapouite | https://game-icons.net/1x1/delapouite/expand.html |
| cursor.png | Delapouite | https://game-icons.net/1x1/delapouite/arrow-cursor.html |
| bag.png | Lorc | https://game-icons.net/1x1/lorc/knapsack.html |
| tree.png | Lorc | https://game-icons.net/1x1/lorc/burning-tree.html |
| book.png | Lorc | https://game-icons.net/1x1/lorc/burning-book.html |
| portal.png | Lorc | https://game-icons.net/1x1/lorc/magic-portal.html |
| cancel.png | Sbed | https://game-icons.net/1x1/sbed/cancel.html |
| check.png | Delapouite | https://game-icons.net/1x1/delapouite/check-mark.html |
| anvil.png | Lorc | https://game-icons.net/1x1/lorc/anvil.html |
| recycle.png | Lorc | https://game-icons.net/1x1/lorc/recycle.html |
| shield_check.png | Lorc | https://game-icons.net/1x1/lorc/checked-shield.html |
| sword.png | Lorc | https://game-icons.net/1x1/lorc/crossed-swords.html |
| axe.png | Lorc | https://game-icons.net/1x1/lorc/axe-swing.html |
| bow.png | Lorc | https://game-icons.net/1x1/lorc/bowman.html |
| daggers.png | Lorc | https://game-icons.net/1x1/lorc/daggers.html |
| staff.png | Delapouite | https://game-icons.net/1x1/delapouite/crescent-staff.html |
| warhammer.png | Delapouite | https://game-icons.net/1x1/delapouite/warhammer.html |
| helm.png | Delapouite | https://game-icons.net/1x1/delapouite/black-knight-helm.html |
| breastplate.png | Lorc | https://game-icons.net/1x1/lorc/breastplate.html |
| gauntlet.png | Delapouite | https://game-icons.net/1x1/delapouite/gauntlet.html |
| boots.png | Lorc | https://game-icons.net/1x1/lorc/boots.html |
| ring.png | Delapouite | https://game-icons.net/1x1/delapouite/ring.html |
| fire_small.png | Lorc | https://game-icons.net/1x1/lorc/fire-silhouette.html |
| rune.png | Lorc | https://game-icons.net/1x1/lorc/rune-stone.html |
| sigil.png | Lorc | https://game-icons.net/1x1/lorc/pentagram-rose.html |
| flask.png | Lorc | https://game-icons.net/1x1/lorc/round-bottom-flask.html |
| orb.png | Lorc | https://game-icons.net/1x1/lorc/crystal-ball.html |
| lightning_arc.png | Lorc | https://game-icons.net/1x1/lorc/lightning-arc.html |
| cleaver.png | Delapouite | https://game-icons.net/1x1/delapouite/cleaver.html |
| fire_wave.png | Lorc | https://game-icons.net/1x1/lorc/fire-wave.html |
| fireball.png | Lorc | https://game-icons.net/1x1/lorc/fireball.html |
| crossed_slashes.png | Lorc | https://game-icons.net/1x1/lorc/crossed-slashes.html |
| snowflake.png | Lorc | https://game-icons.net/1x1/lorc/snowflake-1.html |
| ice_spear.png | Lorc | https://game-icons.net/1x1/lorc/ice-spear.html |
| hammer_drop.png | Lorc | https://game-icons.net/1x1/lorc/hammer-drop.html |
| arrowhead.png | Lorc | https://game-icons.net/1x1/lorc/arrowhead.html |
| shieldcomb.png | Lorc | https://game-icons.net/1x1/lorc/shieldcomb.html |
| poison_gas.png | Lorc | https://game-icons.net/1x1/lorc/poison-gas.html |
| orb_direction.png | Lorc | https://game-icons.net/1x1/lorc/orb-direction.html |
| ice_bolt.png | Lorc | https://game-icons.net/1x1/lorc/ice-bolt.html |
| fire_zone.png | Lorc | https://game-icons.net/1x1/lorc/fire-zone.html |
| lightning_branches.png | Lorc | https://game-icons.net/1x1/lorc/lightning-branches.html |
| thor_hammer.png | Delapouite | https://game-icons.net/1x1/delapouite/thor-hammer.html |
| bleeding_wound.png | Lorc | https://game-icons.net/1x1/lorc/bleeding-wound.html |
| bleeding_heart.png | Lorc | https://game-icons.net/1x1/lorc/bleeding-heart.html |
| burning_meteor.png | Lorc | https://game-icons.net/1x1/lorc/burning-meteor.html |
| burning_eye.png | Lorc | https://game-icons.net/1x1/lorc/burning-eye.html |
| arrow_cluster.png | Lorc | https://game-icons.net/1x1/lorc/arrow-cluster.html |
| ice_shield.png | Lorc | https://game-icons.net/1x1/lorc/ice-shield.html |
| hourglass.png | Lorc | https://game-icons.net/1x1/lorc/hourglass.html |
| sprint.png | Lorc | https://game-icons.net/1x1/lorc/sprint.html |
| eyeball.png | Lorc | https://game-icons.net/1x1/lorc/eyeball.html |
| lightning_helix.png | Lorc | https://game-icons.net/1x1/lorc/lightning-helix.html |
| crossed_air_flows.png | Lorc | https://game-icons.net/1x1/lorc/crossed-air-flows.html |
| magic_shield.png | Lorc | https://game-icons.net/1x1/lorc/magic-shield.html |
| orbital.png | Lorc | https://game-icons.net/1x1/lorc/orbital.html |
| branch_arrow.png | Lorc | https://game-icons.net/1x1/lorc/branch-arrow.html |
| star_skull.png | Lorc | https://game-icons.net/1x1/lorc/star-skull.html |
| jewel_crown.png | Delapouite | https://game-icons.net/1x1/delapouite/jewel-crown.html |
| padlock.png | Lorc | https://game-icons.net/1x1/lorc/padlock.html |

## Textures

The panel and strip background textures are generated at runtime from noise
(`godot/ui_kit.gd`). They are original to this project and use no external
image files.

## Font

**Cinzel** (variable weight) from the Google Fonts repository:
https://github.com/google/fonts/tree/main/ofl/cinzel

Copyright 2020 The Cinzel Project Authors (https://github.com/NDISCOVER/Cinzel).
Licensed under the **SIL Open Font License, Version 1.1** (OFL-1.1):
https://openfontlicense.org

The file `godot/fonts/Cinzel.ttf` is the unmodified font. The full license
text is in `godot/fonts/OFL-Cinzel.txt`. Godot imports the font, so it is
packed into exported builds. All UI text uses it (`godot/ui_kit.gd`).
