// 10 side dungeons. Each one opens when a named main region is cleared, or
// when the hero reaches a given map tier. Included by data.rs.
&[
    DungeonDef {
        id: "side_ember_crypt", name: "The Ember Crypt", tier: 2, side: true, element: DamageType::Fire,
        map_image: "side_ember_crypt", lore: "A small vault under the kiln where the first watch buried its smiths with their hammers. It opens when the kiln boss falls, because the key is still in its hand.",
        boss_id: "boss_crypt_keepers", drop_id: "bu_crypt_hammer", drop_chance: 40,
        unlock: UnlockReq::Clear("dun_ashfall_kiln"), xp: 70, shards: 3,
    },
    DungeonDef {
        id: "side_glass_vault", name: "The Vault of Small Faces", tier: 4, side: true, element: DamageType::Cold,
        map_image: "side_glass_vault", lore: "A side hall of the Labyrinth. It opens when the Split Reflection is broken, because only then does the lock remember which side of the glass it is on.",
        boss_id: "boss_vault_mimic", drop_id: "bu_vault_mirror", drop_chance: 40,
        unlock: UnlockReq::Clear("dun_glass_labyrinth"), xp: 140, shards: 4,
    },
    DungeonDef {
        id: "side_bell_loft", name: "The Bell Loft", tier: 5, side: true, element: DamageType::Lightning,
        map_image: "side_bell_loft", lore: "The bell rope in the Reliquary is cut, but the loft above it still rings at dusk. Climb the rope and find out what is holding it.",
        boss_id: "boss_bell_ringer", drop_id: "bu_ringer_belt", drop_chance: 40,
        unlock: UnlockReq::Clear("dun_storm_reliquary"), xp: 190, shards: 5,
    },
    DungeonDef {
        id: "side_slag_foundry", name: "The Old Foundry", tier: 6, side: true, element: DamageType::Physical,
        map_image: "side_slag_foundry", lore: "The furnace that fed the Slag Pits. When the golem is broken, its heart goes out here, and the foundry relights for one more pour.",
        boss_id: "boss_foundry_bellows", drop_id: "bu_bellows_gloves", drop_chance: 40,
        unlock: UnlockReq::Clear("dun_slag_pits"), xp: 230, shards: 6,
    },
    DungeonDef {
        id: "side_rime_chapel", name: "The Frozen Chapel", tier: 7, side: true, element: DamageType::Cold,
        map_image: "side_rime_chapel", lore: "A chapel behind the Abbey where the Abbess said the first mass. The ice here is clear, and what it holds is not dead.",
        boss_id: "boss_chapel_cantor", drop_id: "bu_cantor_rings", drop_chance: 40,
        unlock: UnlockReq::Clear("dun_rimewater_abbey"), xp: 270, shards: 7,
    },
    DungeonDef {
        id: "side_barrow", name: "The Barrow Under the Wall", tier: 7, side: true, element: DamageType::Physical,
        map_image: "side_barrow", lore: "A grave mound under the Rampart, older than the wall. It opens when the Colossus falls, because the Colossus was its lid.",
        boss_id: "boss_barrow_king", drop_id: "bu_barrow_sword", drop_chance: 40,
        unlock: UnlockReq::Clear("dun_ashen_rampart"), xp: 300, shards: 8,
    },
    DungeonDef {
        id: "side_thunder_ark", name: "The Thunder Ark", tier: 8, side: true, element: DamageType::Lightning,
        map_image: "side_thunder_ark", lore: "The ship that carried the first rod across the dry sea. It opens when the Spire's Archon falls, and the rod on its deck is still pointed at the sky.",
        boss_id: "boss_ark_helmsman", drop_id: "bu_ark_amulet", drop_chance: 40,
        unlock: UnlockReq::Clear("dun_thunder_spire"), xp: 340, shards: 9,
    },
    DungeonDef {
        id: "side_rot_garden", name: "The Rot Garden", tier: 6, side: true, element: DamageType::Chaos,
        map_image: "side_rot_garden", lore: "A walled garden that the Rotroot Mother tended. It opens when she is cut down, and the beds are still wet with what she fed them.",
        boss_id: "boss_garden_tender", drop_id: "bu_garden_shears", drop_chance: 40,
        unlock: UnlockReq::Clear("dun_rotwood_hollow"), xp: 220, shards: 6,
    },
    DungeonDef {
        id: "side_crownless_hall", name: "The Crownless Hall", tier: 9, side: true, element: DamageType::Cold,
        map_image: "side_crownless_hall", lore: "The throne room where the Glass Regent once held court in the open air. It opens when the Regent falls, and the throne is empty and warm.",
        boss_id: "boss_crownless_king", drop_id: "bu_crownless_ring", drop_chance: 40,
        unlock: UnlockReq::Clear("dun_frostbound_citadel"), xp: 400, shards: 12,
    },
    DungeonDef {
        id: "side_chorus_room", name: "The Quiet Room", tier: 10, side: true, element: DamageType::Chaos,
        map_image: "side_chorus_room", lore: "The one room in the Sanctum where the Choir does not sing. It opens when the Choir is silenced, and the quiet has a shape in it.",
        boss_id: "boss_quiet_warden", drop_id: "bu_quiet_hood", drop_chance: 40,
        unlock: UnlockReq::Tier(10), xp: 460, shards: 15,
    },
]
