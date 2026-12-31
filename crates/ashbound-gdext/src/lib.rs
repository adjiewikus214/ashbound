//! Ashbound GDExtension bridge. It converts values between Godot and
//! `ashbound-core`; all game rules live in the core.

mod convert;
mod parse;
mod session;

use ashbound_core::crafting::CraftError;
use ashbound_core::data;
use ashbound_core::items::Item;
use ashbound_core::model::*;
use ashbound_core::saves::SaveFile;
use ashbound_core::tree::TreeBuild;
use convert::{array, b, dict, f, n, s};
use godot::prelude::*;
use parse::{parse_class, parse_material};
use session::Session;

fn element_name(t: DamageType) -> &'static str {
    match t {
        DamageType::Physical => "Physical",
        DamageType::Fire => "Fire",
        DamageType::Cold => "Cold",
        DamageType::Lightning => "Lightning",
        DamageType::Chaos => "Chaos",
    }
}

fn kind_name(kind: data::NodeKind) -> &'static str {
    match kind {
        data::NodeKind::Normal => "normal",
        data::NodeKind::Keystone => "keystone",
        data::NodeKind::Ascendancy => "ascendancy",
    }
}

fn item_dict(item: &Item, equipped: bool) -> VarDictionary {
    let lines: Vec<Variant> = item.lines().iter().map(|l| s(l)).collect();
    dict(vec![
        ("uid", n(item.uid as i64)),
        ("name", s(&item.name)),
        ("base", s(data::base_by_id(&item.base).map(|b| b.name).unwrap_or(""))),
        ("slot", s(item.slot.as_str())),
        ("rarity", s(item.rarity.as_str())),
        ("equipped", b(equipped)),
        ("lines", Variant::from(array(lines))),
    ])
}

fn string_list(items: &[String]) -> Variant {
    let list: Vec<Variant> = items.iter().map(|x| s(x)).collect();
    Variant::from(array(list))
}

#[derive(GodotClass)]
#[class(init, base=RefCounted)]
struct AshboundBridge {
    base: Base<RefCounted>,
    #[init(val = None)]
    session: Option<Session>,
}

#[godot_api]
impl AshboundBridge {
    #[func]
    fn version(&self) -> GString {
        GString::from("0.1.0")
    }

    /// Start a new game for a class ("Ironbound", "Shade" or "Emberwright").
    #[func]
    fn new_game(&mut self, class_name: GString, seed: i64) -> bool {
        let Some(class) = parse_class(&class_name.to_string()) else {
            return false;
        };
        let mut session = Session::new(seed.max(1) as u64);
        session.new_game(class);
        self.session = Some(session);
        true
    }

    /// Current state summary for the strip and the panel header.
    #[func]
    fn state(&self) -> VarDictionary {
        let Some(sess) = &self.session else {
            return dict(vec![("ok", b(false))]);
        };
        let st = &sess.state;
        let hero = sess.hero();
        let earned = st.level.saturating_sub(1);
        let allocated = st.tree.allocated() as u32;
        dict(vec![
            ("ok", b(true)),
            ("class", s(st.class.as_str())),
            ("level", n(st.level as i64)),
            ("xp", n(st.xp as i64)),
            ("xp_next", n(xp_to_next(st.level) as i64)),
            ("max_life", n(hero.max_life() as i64)),
            ("raw_damage", n(hero.raw_damage() as i64)),
            ("crit_chance", f(hero.crit_chance())),
            ("skill", s(&st.skill.skill)),
            ("supports", string_list(&st.skill.supports)),
            ("tree_allocated", n(allocated as i64)),
            ("tree_points", n(earned as i64)),
            ("tree_free", n(earned.saturating_sub(allocated) as i64)),
            ("bag_count", n(st.inventory.bag.len() as i64)),
            ("bag_size", n(st.inventory.bag_size as i64)),
            ("stash_count", n(st.inventory.stash.len() as i64)),
            ("stash_size", n(st.inventory.stash_size as i64)),
            ("shard", n(st.wallet.shard as i64)),
            ("ember", n(st.wallet.ember as i64)),
            ("rune", n(st.wallet.rune as i64)),
            ("sigil", n(st.wallet.sigil as i64)),
            ("essence", n(st.wallet.essence as i64)),
            ("core", n(st.wallet.core as i64)),
            ("last_played_unix", n(st.last_played_unix as i64)),
        ])
    }

    /// Equipped items first, then bag items. Each item has `equipped`.
    #[func]
    fn inventory(&self) -> VarArray {
        let mut out = Vec::new();
        if let Some(sess) = &self.session {
            for item in sess.state.inventory.equipped_items() {
                out.push(Variant::from(item_dict(item, true)));
            }
            for item in &sess.state.inventory.bag {
                out.push(Variant::from(item_dict(item, false)));
            }
        }
        array(out)
    }

    /// Stash items, in storage order.
    #[func]
    fn stash(&self) -> VarArray {
        let mut out = Vec::new();
        if let Some(sess) = &self.session {
            for item in &sess.state.inventory.stash {
                out.push(Variant::from(item_dict(item, false)));
            }
        }
        array(out)
    }

    /// Move a bag item into the stash.
    #[func]
    fn deposit(&mut self, uid: i64) -> bool {
        self.session
            .as_mut()
            .map(|s| s.deposit(uid.max(0) as u64))
            .unwrap_or(false)
    }

    /// Move a stash item back to the bag.
    #[func]
    fn withdraw(&mut self, uid: i64) -> bool {
        self.session
            .as_mut()
            .map(|s| s.withdraw(uid.max(0) as u64))
            .unwrap_or(false)
    }

    #[func]
    fn equip(&mut self, uid: i64) -> bool {
        self.session
            .as_mut()
            .map(|s| s.equip(uid.max(0) as u64))
            .unwrap_or(false)
    }

    #[func]
    fn salvage(&mut self, uid: i64) -> bool {
        self.session
            .as_mut()
            .map(|s| s.salvage(uid.max(0) as u64))
            .unwrap_or(false)
    }

    /// True when the bag has room to move a stash item back.
    #[func]
    fn bag_space(&self) -> i64 {
        self.session
            .as_ref()
            .map(|s| (s.state.inventory.bag_size.saturating_sub(s.state.inventory.bag.len())) as i64)
            .unwrap_or(0)
    }

    /// Use one crafting material on a bag item. Returns "" on success,
    /// or a short reason on failure.
    #[func]
    fn craft(&mut self, uid: i64, material: GString) -> GString {
        let Some(mat) = parse_material(&material.to_string()) else {
            return GString::from("unknown material");
        };
        let Some(sess) = &mut self.session else {
            return GString::from("no game");
        };
        let reason = match sess.craft_item(uid.max(0) as u64, mat) {
            Ok(()) => "",
            Err(CraftError::NotFound) => "item not found",
            Err(CraftError::InsufficientMaterial) => "not enough material",
            Err(CraftError::WrongRarity) => "wrong rarity for this material",
            Err(CraftError::NoAffixSlot) => "no affix slot",
            Err(CraftError::Unique) => "unique items cannot be crafted",
        };
        GString::from(reason)
    }

    /// Every passive node with its position, links and state for the canvas.
    /// Fields: id, name, kind, text, x, y, links (neighbour ids), lines (stat
    /// lines), for_class, allocated, allocatable, start (class start flag).
    #[func]
    fn tree_nodes(&self) -> VarArray {
        let class = self.session.as_ref().map(|s| s.state.class);
        let tree = self.session.as_ref().map(|s| &s.state.tree);
        let allocated: Vec<&str> = tree
            .map(|t| t.points.iter().map(|p| p.as_str()).collect())
            .unwrap_or_default();
        let points_left = self.session.as_ref().map(|s| {
            let earned = s.state.level.saturating_sub(1);
            earned > s.state.tree.allocated() as u32
        }).unwrap_or(false);
        let mut out = Vec::new();
        for node in data::NODES {
            let links: Vec<Variant> = node.neighbours.iter().map(|nb| s(nb)).collect();
            let lines: Vec<Variant> = node.stats.lines().iter().map(|l| s(l)).collect();
            let for_class = class
                .map(|c| node.class_start == Some(c) || TreeBuild::belongs_to_class(node.id, c))
                .unwrap_or(false);
            let is_allocated = allocated.contains(&node.id);
            let can = points_left && tree.map(|t| t.can_allocate(node.id)).unwrap_or(false);
            let d = dict(vec![
                ("id", s(node.id)),
                ("name", s(node.name)),
                ("kind", s(kind_name(node.node_kind))),
                ("text", s(node.text)),
                ("x", f(node.x as f64)),
                ("y", f(node.y as f64)),
                ("links", Variant::from(array(links))),
                ("lines", Variant::from(array(lines))),
                ("for_class", b(for_class)),
                ("allocated", b(is_allocated)),
                ("allocatable", b(can)),
                ("start", b(node.class_start.is_some())),
            ]);
            out.push(Variant::from(d));
        }
        array(out)
    }

    /// Try to allocate one passive node for the current class.
    #[func]
    fn allocate(&mut self, node: GString) -> bool {
        let id = node.to_string();
        self.session
            .as_mut()
            .map(|s| s.allocate(&id))
            .unwrap_or(false)
    }

    /// All active skills, with a `selected` flag for the current skill.
    #[func]
    fn skills(&self) -> VarArray {
        let current = self
            .session
            .as_ref()
            .map(|s| s.state.skill.skill.clone())
            .unwrap_or_default();
        let class = self.session.as_ref().map(|s| s.state.class);
        let mut out = Vec::new();
        for sk in data::ACTIVE_SKILLS {
            let d = dict(vec![
                ("id", s(sk.id)),
                ("name", s(sk.name)),
                ("base_damage", n(sk.base_damage as i64)),
                ("cast_ms", n(sk.cast_ms as i64)),
                ("mult", n(sk.mult as i64)),
                ("selected", b(sk.id == current)),
                ("for_class", b(class == Some(sk.class))),
            ]);
            out.push(Variant::from(d));
        }
        array(out)
    }

    /// All 18 support gems.
    #[func]
    fn supports(&self) -> VarArray {
        let mut out = Vec::new();
        for sup in data::SUPPORTS {
            let d = dict(vec![
                ("id", s(sup.id)),
                ("name", s(sup.name)),
                ("text", s(sup.text)),
            ]);
            out.push(Variant::from(d));
        }
        array(out)
    }

    /// Set the active skill and up to 3 supports. The core validates it.
    #[func]
    fn set_skill(&mut self, skill: GString, supports: VarArray) -> bool {
        let list: Vec<String> = supports
            .iter_shared()
            .filter_map(|v| v.try_to::<String>().ok())
            .collect();
        self.session
            .as_mut()
            .map(|s| s.set_skill(&skill.to_string(), list))
            .unwrap_or(false)
    }

    /// Every dungeon with its lore, boss, boss drop, unlock state and art name.
    /// Main regions come first, then side dungeons.
    #[func]
    fn dungeons(&self) -> VarArray {
        let cleared: Vec<String> = self
            .session
            .as_ref()
            .map(|s| s.state.dungeons_cleared.clone())
            .unwrap_or_default();
        let mut out = Vec::new();
        for d in data::all_dungeons() {
            let unlocked = match &self.session {
                Some(s) => ashbound_core::dungeons::is_unlocked(&s.state, d),
                None => false,
            };
            let boss = data::boss_by_id(d.boss_id);
            let unique = data::unique_by_id(d.drop_id);
            let lines: Vec<Variant> = unique
                .map(|u| u.stats.lines())
                .unwrap_or_default()
                .iter()
                .map(|l| s(l))
                .collect();
            let row = dict(vec![
                ("id", s(d.id)),
                ("name", s(d.name)),
                ("tier", n(d.tier as i64)),
                ("side", b(d.side)),
                ("element", s(element_name(d.element))),
                ("map_image", s(d.map_image)),
                ("lore", s(d.lore)),
                ("unlocked", b(unlocked)),
                ("cleared", b(cleared.iter().any(|c| c == d.id))),
                ("unlock_text", s(&ashbound_core::dungeons::unlock_text(d))),
                ("xp", n(d.xp as i64)),
                ("shards", n(d.shards as i64)),
                ("boss_id", s(d.boss_id)),
                ("boss_name", s(boss.map(|b| b.name).unwrap_or(""))),
                ("boss_life", n(boss.map(|b| b.life).unwrap_or(0) as i64)),
                ("boss_damage", n(boss.map(|b| b.damage).unwrap_or(0) as i64)),
                ("boss_text", s(boss.map(|b| b.text).unwrap_or(""))),
                (
                    "boss_mods",
                    Variant::from(array(
                        boss.map(|b| b.mods)
                            .unwrap_or(&[])
                            .iter()
                            .map(|m| s(m))
                            .collect(),
                    )),
                ),
                ("drop_name", s(unique.map(|u| u.name).unwrap_or(""))),
                ("drop_slot", s(unique.map(|u| u.slot.as_str()).unwrap_or(""))),
                ("drop_text", s(unique.map(|u| u.text).unwrap_or(""))),
                ("drop_chance", n(d.drop_chance as i64)),
                ("drop_lines", Variant::from(array(lines))),
            ]);
            out.push(Variant::from(row));
        }
        array(out)
    }

    /// Run one unlocked dungeon. Returns the fight result and the drops.
    #[func]
    fn run_dungeon(&mut self, id: GString) -> VarDictionary {
        let id = id.to_string();
        let Some(sess) = &mut self.session else {
            return dict(vec![("ok", b(false)), ("error", s("no game"))]);
        };
        if data::dungeon_by_id(&id).is_none() {
            return dict(vec![("ok", b(false)), ("error", s("unknown dungeon"))]);
        }
        let Some(run) = sess.run_dungeon(&id) else {
            return dict(vec![("ok", b(false)), ("error", s("dungeon locked"))]);
        };
        let result = &run.fight;
        let unlocked: Vec<Variant> = run
            .unlocked
            .iter()
            .filter_map(|u| data::dungeon_by_id(u).map(|d| s(d.name)))
            .collect();
        let mut d = dict(vec![
            ("ok", b(true)),
            ("won", b(result.hero_won)),
            ("time_ms", n(result.time_ms as i64)),
            ("hero_hits", n(result.hero_hits as i64)),
            ("hero_crits", n(result.hero_crits as i64)),
            ("monster_hits", n(result.monster_hits as i64)),
            ("damage_dealt", n(result.damage_dealt as i64)),
            ("damage_taken", n(result.damage_taken as i64)),
            ("first_clear", b(run.first_clear)),
            ("bag_full", b(run.bag_full)),
            ("unlocked", Variant::from(array(unlocked))),
            ("unique_drop", match &run.unique_drop {
                Some(item) => Variant::from(item_dict(item, false)),
                None => Variant::nil(),
            }),
            ("bonus_drop", match &run.bonus_drop {
                Some(item) => Variant::from(item_dict(item, false)),
                None => Variant::nil(),
            }),
        ]);
        if let Some(r) = &result.recap {
            d.set("recap_killer", r.killer.as_str());
            d.set("recap_last_hit", r.last_hit as i64);
            d.set("recap_advice", r.advice.as_str());
        }
        d
    }

    /// Serialize the current state to a JSON save string.
    #[func]
    fn save_json(&self) -> GString {
        match &self.session {
            Some(sess) => GString::from(sess.save_json().as_str()),
            None => GString::from(""),
        }
    }

    /// True when the text is a save the core can load. The shell uses this
    /// before it copies the old main save into the backup file.
    #[func]
    fn save_valid(&self, json: GString) -> bool {
        SaveFile::from_json(&json.to_string()).is_ok()
    }

    /// Load a save, with a backup fallback. Returns `true` on success.
    /// It works before `new_game` too: a placeholder session is made first.
    #[func]
    fn load_json(&mut self, main: GString, backup: GString) -> bool {
        let main = main.to_string();
        let backup = backup.to_string();
        if self.session.is_none() {
            self.session = Some(Session::new(1));
        }
        match &mut self.session {
            Some(sess) => sess.load_json(&main, &backup).is_ok(),
            None => false,
        }
    }

    /// Apply the offline reward for the given seconds away and return it.
    #[func]
    fn claim_offline_reward(&mut self, seconds: i64) -> VarDictionary {
        let Some(sess) = &mut self.session else {
            return dict(vec![("ok", b(false))]);
        };
        let r = sess.claim_offline(seconds.max(0) as u64);
        dict(vec![
            ("ok", b(true)),
            ("seconds_credited", n(r.seconds_credited as i64)),
            ("xp", n(r.xp as i64)),
            ("kills", n(r.kills as i64)),
            ("shards", n(r.shards as i64)),
        ])
    }

    /// Add experience directly (prototype helper).
    #[func]
    fn gain_xp(&mut self, amount: i64) -> bool {
        match &mut self.session {
            Some(sess) => {
                sess.gain_xp(amount.max(0) as u64);
                true
            }
            None => false,
        }
    }
}

#[gdextension]
unsafe impl ExtensionLibrary for AshboundBridge {}
