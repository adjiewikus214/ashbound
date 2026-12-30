// 18 support gems. A support links when one of its tags is on the skill, or
// when its tag list is empty (any skill).
&[
    SupportDef { id: "sup_added_fire", name: "Added Fire", tags: &["attack", "spell"], damage_mult: 1150, speed_mult: 1000, stats: Stats::ZERO, text: "Adds fire to any hit.", crit_chance: 0.0, crit_mult: 0.0, flags: &[] },
    SupportDef { id: "sup_added_cold", name: "Added Cold", tags: &["attack", "spell"], damage_mult: 1150, speed_mult: 1000, stats: Stats::ZERO, text: "Adds cold to any hit.", crit_chance: 0.0, crit_mult: 0.0, flags: &[] },
    SupportDef { id: "sup_added_lightning", name: "Added Lightning", tags: &["attack", "spell"], damage_mult: 1150, speed_mult: 1000, stats: Stats::ZERO, text: "Adds lightning to any hit.", crit_chance: 0.0, crit_mult: 0.0, flags: &[] },
    SupportDef { id: "sup_melee_phys", name: "Brutal Blows", tags: &["melee"], damage_mult: 1200, speed_mult: 1000, stats: Stats::ZERO, text: "Heavier hits from melee skills.", crit_chance: 0.0, crit_mult: 0.0, flags: &[] },
    SupportDef { id: "sup_ranged_dmg", name: "Far Shot", tags: &["ranged", "projectile"], damage_mult: 1200, speed_mult: 1000, stats: Stats::ZERO, text: "More damage from ranged skills.", crit_chance: 0.0, crit_mult: 0.0, flags: &[] },
    SupportDef { id: "sup_area_dmg", name: "Wide Sweep", tags: &["area"], damage_mult: 1180, speed_mult: 1000, stats: Stats::ZERO, text: "More damage from area skills.", crit_chance: 0.0, crit_mult: 0.0, flags: &[] },
    SupportDef { id: "sup_faster_cast", name: "Quick Cast", tags: &["spell"], damage_mult: 1000, speed_mult: 1150, stats: Stats::ZERO, text: "Spells resolve 15% faster.", crit_chance: 0.0, crit_mult: 0.0, flags: &[] },
    SupportDef { id: "sup_faster_attack", name: "Swift Strikes", tags: &["attack"], damage_mult: 1000, speed_mult: 1150, stats: Stats::ZERO, text: "Attacks land 15% faster.", crit_chance: 0.0, crit_mult: 0.0, flags: &[] },
    SupportDef { id: "sup_crit_chance", name: "Sharp Eye", tags: &["attack", "spell"], damage_mult: 1000, speed_mult: 1000, stats: Stats::ZERO, text: "Raises critical strike chance.", crit_chance: 40.0, crit_mult: 0.0, flags: &[] },
    SupportDef { id: "sup_crit_mult", name: "Deep Cuts", tags: &["attack", "spell"], damage_mult: 1000, speed_mult: 1000, stats: Stats::ZERO, text: "Raises critical strike multiplier.", crit_chance: 0.0, crit_mult: 250.0, flags: &[] },
    SupportDef { id: "sup_life_leech", name: "Drinking Strikes", tags: &["attack"], damage_mult: 1000, speed_mult: 1000, stats: Stats { life_leech: 6.0, ..Stats::ZERO }, text: "Attacks leech a little life.", crit_chance: 0.0, crit_mult: 0.0, flags: &[] },
    SupportDef { id: "sup_fire_pen", name: "Ember Focus", tags: &["fire"], damage_mult: 1250, speed_mult: 1000, stats: Stats { fire_res: 6.0, ..Stats::ZERO }, text: "More fire damage.", crit_chance: 0.0, crit_mult: 0.0, flags: &[] },
    SupportDef { id: "sup_cold_pen", name: "Ice Focus", tags: &["cold"], damage_mult: 1250, speed_mult: 1000, stats: Stats { cold_res: 6.0, ..Stats::ZERO }, text: "More cold damage.", crit_chance: 0.0, crit_mult: 0.0, flags: &[] },
    SupportDef { id: "sup_lightning_pen", name: "Storm Focus", tags: &["lightning"], damage_mult: 1250, speed_mult: 1000, stats: Stats { lightning_res: 6.0, ..Stats::ZERO }, text: "More lightning damage.", crit_chance: 0.0, crit_mult: 0.0, flags: &[] },
    SupportDef { id: "sup_chaos_pen", name: "Void Focus", tags: &["chaos"], damage_mult: 1250, speed_mult: 1000, stats: Stats { chaos_res: 6.0, ..Stats::ZERO }, text: "More chaos damage.", crit_chance: 0.0, crit_mult: 0.0, flags: &[] },
    SupportDef { id: "sup_elemental", name: "Elemental Surge", tags: &["fire", "cold", "lightning"], damage_mult: 1300, speed_mult: 950, stats: Stats::ZERO, text: "More elemental damage, slower casts.", crit_chance: 0.0, crit_mult: 0.0, flags: &[] },
    SupportDef { id: "sup_duration", name: "Lasting Hold", tags: &["spell"], damage_mult: 1000, speed_mult: 1000, stats: Stats { inc_xp: 6.0, ..Stats::ZERO }, text: "Spells last longer and teach more.", crit_chance: 0.0, crit_mult: 0.0, flags: &[] },
    SupportDef { id: "sup_fortify", name: "Tempered Guard", tags: &[], damage_mult: 900, speed_mult: 1000, stats: Stats { inc_defence: 12.0, ..Stats::ZERO }, text: "Less damage, more defence. Fits any skill.", crit_chance: 0.0, crit_mult: 0.0, flags: &[] },
]
