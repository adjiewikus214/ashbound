// 16 main regions of the Shattered Atlas, in tier order. One per line.
// Included by data.rs. Each region has a lore text, an element, a unique
// boss, a guaranteed boss unique (see tables/boss_uniques.rs), and an
// unlock rule. Side dungeons live in tables/side_dungeons.rs.
&[
    DungeonDef {
        id: "dun_ashfall_kiln", name: "Ashfall Kiln", tier: 1, side: false, element: DamageType::Fire,
        map_image: "dun_ashfall_kiln", lore: "The first furnace of the old watch. Its fires were never put out; they were only buried. Ash on the floor still holds the shape of the hands that fed it.",
        boss_id: "boss_kiln_tyrant", drop_id: "bu_kiln_tyrant_grip", drop_chance: 40,
        unlock: UnlockReq::Start, xp: 30, shards: 1,
    },
    DungeonDef {
        id: "dun_cinder_gallows", name: "Cinder Gallows", tier: 2, side: false, element: DamageType::Fire,
        map_image: "dun_cinder_gallows", lore: "A road lined with iron gibbets. Those who broke the first oath were hung here with coal in their mouths, so the crows would not want them.",
        boss_id: "boss_gallows_warden", drop_id: "bu_wardens_noose", drop_chance: 40,
        unlock: UnlockReq::Clear("dun_ashfall_kiln"), xp: 55, shards: 1,
    },
    DungeonDef {
        id: "dun_flooded_marrow", name: "Flooded Marrow", tier: 3, side: false, element: DamageType::Cold,
        map_image: "dun_flooded_marrow", lore: "The quarry tunnels filled with meltwater when the north wall cracked. The workers are still down there, white and slow, turning under the ice like sleeping fish.",
        boss_id: "boss_flood_warden", drop_id: "bu_effigy_chain", drop_chance: 40,
        unlock: UnlockReq::Clear("dun_cinder_gallows"), xp: 85, shards: 2,
    },
    DungeonDef {
        id: "dun_glass_labyrinth", name: "The Glass Labyrinth", tier: 4, side: false, element: DamageType::Cold,
        map_image: "dun_glass_labyrinth", lore: "A sunken mirror court under the drowned floor. Every turn shows a road you did not walk, and something walking it toward you, holding your face.",
        boss_id: "boss_split_reflection", drop_id: "bu_mirror_edge", drop_chance: 40,
        unlock: UnlockReq::Clear("dun_flooded_marrow"), xp: 120, shards: 2,
    },
    DungeonDef {
        id: "dun_storm_reliquary", name: "Storm Reliquary", tier: 5, side: false, element: DamageType::Lightning,
        map_image: "dun_storm_reliquary", lore: "The vault where the order kept its lightning rods, one for each founder. They still sing when the sky calls. The monks who tended them have not aged; they have only glowed.",
        boss_id: "boss_reliquary_bell", drop_id: "bu_bell_clapper", drop_chance: 40,
        unlock: UnlockReq::Clear("dun_glass_labyrinth"), xp: 160, shards: 3,
    },
    DungeonDef {
        id: "dun_rotwood_hollow", name: "Rotwood Hollow", tier: 6, side: false, element: DamageType::Chaos,
        map_image: "dun_rotwood_hollow", lore: "A forest that forgot the seasons. Its roots drink something other than water. Where the rot touches the ground, the ground stops remembering it was ever solid.",
        boss_id: "boss_rotroot_mother", drop_id: "bu_root_of_decay", drop_chance: 40,
        unlock: UnlockReq::Clear("dun_storm_reliquary"), xp: 205, shards: 3,
    },
    DungeonDef {
        id: "dun_iron_barracks", name: "The Iron Barracks", tier: 7, side: false, element: DamageType::Physical,
        map_image: "dun_iron_barracks", lore: "The muster hall of the last garrison. The doors were barred from the inside for forty winters. The locks are on the inside still, and nothing has come out but the sound of a whetstone.",
        boss_id: "boss_oathbreaker_captain", drop_id: "bu_oathbreaker_blade", drop_chance: 40,
        unlock: UnlockReq::Clear("dun_rotwood_hollow"), xp: 255, shards: 4,
    },
    DungeonDef {
        id: "dun_emberwood", name: "The Emberwood", tier: 8, side: false, element: DamageType::Fire,
        map_image: "dun_emberwood", lore: "A dead forest that burns without being consumed. It lights the valley at night, and the villagers below leave bread at its edge so it does not walk.",
        boss_id: "boss_emberwood_stag", drop_id: "bu_cinder_antler", drop_chance: 40,
        unlock: UnlockReq::Clear("dun_iron_barracks"), xp: 310, shards: 5,
    },
    DungeonDef {
        id: "dun_rimewater_abbey", name: "Rimewater Abbey", tier: 9, side: false, element: DamageType::Cold,
        map_image: "dun_rimewater_abbey", lore: "The cloister where the sisters kept the names of the dead under ice, so the dead could not be stolen. The library drowned first. The Abbottess drank the water to keep the names safe.",
        boss_id: "boss_frozen_abbess", drop_id: "bu_abbess_veil", drop_chance: 40,
        unlock: UnlockReq::Clear("dun_emberwood"), xp: 370, shards: 6,
    },
    DungeonDef {
        id: "dun_slag_pits", name: "The Slag Pits", tier: 10, side: false, element: DamageType::Physical,
        map_image: "dun_slag_pits", lore: "Where the watch poured its first castings. The pit is a hundred feet deep, and the thing at the bottom has had a long time to learn the shape of the men thrown after the metal.",
        boss_id: "boss_slag_golem", drop_id: "bu_slag_heart", drop_chance: 40,
        unlock: UnlockReq::Clear("dun_rimewater_abbey"), xp: 435, shards: 8,
    },
    DungeonDef {
        id: "dun_thunder_quarry", name: "Thunder Quarry", tier: 11, side: false, element: DamageType::Lightning,
        map_image: "dun_thunder_quarry", lore: "Lightning was cut out of this mountain in slabs and hauled away for the watch's engines. What was left of the vein still arcs between the empty saw cuts.",
        boss_id: "boss_quarry_drake", drop_id: "bu_storm_scales", drop_chance: 40,
        unlock: UnlockReq::Clear("dun_slag_pits"), xp: 505, shards: 10,
    },
    DungeonDef {
        id: "dun_drowned_catacomb", name: "Drowned Catacomb", tier: 12, side: false, element: DamageType::Chaos,
        map_image: "dun_drowned_catacomb", lore: "The lowest ossuary under the marsh. Water rises and falls here with a tide that the sky does not know. The bones shift with it. So do the shadows they throw.",
        boss_id: "boss_catacomb_choir", drop_id: "bu_drowned_litany", drop_chance: 40,
        unlock: UnlockReq::Clear("dun_thunder_quarry"), xp: 580, shards: 12,
    },
    DungeonDef {
        id: "dun_ashen_rampart", name: "The Ashen Rampart", tier: 13, side: false, element: DamageType::Physical,
        map_image: "dun_ashen_rampart", lore: "The wall that the first watch built against the dark. It held for a thousand years. It holds now because the watch still walks its top, and will not lie down.",
        boss_id: "boss_rampart_colossus", drop_id: "bu_colossus_bulwark", drop_chance: 40,
        unlock: UnlockReq::Clear("dun_drowned_catacomb"), xp: 660, shards: 15,
    },
    DungeonDef {
        id: "dun_frostbound_citadel", name: "The Frostbound Citadel", tier: 14, side: false, element: DamageType::Cold,
        map_image: "dun_frostbound_citadel", lore: "The court of the Glass Regent, half sealed in glacier. The panes are the faces of its courtiers, each one frozen mid-sentence. The Regent still expects an answer.",
        boss_id: "boss_glass_regent", drop_id: "bu_crown_of_panes", drop_chance: 40,
        unlock: UnlockReq::Clear("dun_ashen_rampart"), xp: 745, shards: 18,
    },
    DungeonDef {
        id: "dun_thunder_spire", name: "The Thunder Spire", tier: 15, side: false, element: DamageType::Lightning,
        map_image: "dun_thunder_spire", lore: "A tower of black iron over a dry sea. The watch built it to catch the sky and pour it into the ground. The sky has been catching the tower ever since.",
        boss_id: "boss_spire_archon", drop_id: "bu_archon_circlet", drop_chance: 40,
        unlock: UnlockReq::Clear("dun_frostbound_citadel"), xp: 835, shards: 22,
    },
    DungeonDef {
        id: "dun_void_sanctum", name: "The Void Sanctum", tier: 16, side: false, element: DamageType::Chaos,
        map_image: "dun_void_sanctum", lore: "The last door of the old watch. Behind it the Choir sings the name that the first fire was lit to keep shut. The floor is thin here. So is the air.",
        boss_id: "boss_void_choir", drop_id: "bu_choir_mantle", drop_chance: 40,
        unlock: UnlockReq::Clear("dun_thunder_spire"), xp: 950, shards: 26,
    },
]
