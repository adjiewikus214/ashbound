extends Control

# Ashbound strip window prototype.
# Borderless, transparent, always on top, docked just above the Windows taskbar.
# The window grows upward when the panel is open, so the bottom edge stays
# on the taskbar. All game data comes from the Rust bridge (AshboundBridge).

const Ui := preload("res://ui_kit.gd")
const TreeCanvas := preload("res://tree_canvas.gd")
const Arena := preload("res://arena.gd")
const PaperDoll := preload("res://paper_doll.gd")
const SCREEN_WIDTH := 1100
const STRIP_STEPS := [40, 48, 56]
const PANEL_HEIGHT := 450
const TAB_NAMES := ["Inventory", "Tree", "Skills", "Maps"]
const MATERIALS := ["shard", "ember", "rune", "sigil", "essence", "core"]
const SAVE_PATH := "user://ashbound_save.json"
const BACKUP_PATH := "user://ashbound_save.bak.json"
const MIN_OFFLINE_SECONDS := 60

var bridge: Object
var strip_height := 40
var panel_open := true
var click_through := false
var region_key := ""
var active_tab := 0
var last_result := ""
var last_screen := -1

var class_label: Label
var class_icon: TextureRect
var stats_label: Label
var life_bar
var life_text: Label
var xp_bar
var xp_text: Label
var shard_label: Label
var status_label: Label
var notice_label: Label
var panel: PanelContainer
var strip: PanelContainer
var tab_body: VBoxContainer
var tab_buttons: Array = []
var material_box: OptionButton
var through_btn: Button
var tree_view
var arena
var run_in_progress := false
var pending_run_result: Dictionary = {}
var pending_run_row: Dictionary = {}
var inv_view := 0
var inv_selected_uid := 0
var inv_selected_slot := ""
var craft_idx := 0
var locked_boss_art_cache := {}


func _ready() -> void:
	setup_window()
	bridge = ClassDB.instantiate("AshboundBridge")
	var loaded := load_game()
	if not loaded:
		bridge.new_game("Ironbound", 42)
	build_ui()
	apply_window()
	if loaded:
		claim_offline_reward()
	refresh_all()
	print("Ashbound strip ready: class=%s level=%d loaded=%s" % [bridge.state()["class"], bridge.state()["level"], loaded])


func _exit_tree() -> void:
	if bridge != null:
		save_game()


# --- save, load, offline -----------------------------------------------------

# Write the save to the main file. The old main file becomes the backup, so
# a damaged main file can fall back to the save before it. The old main is
# copied only when the core says it is a valid save, so a bad main file
# never overwrites a good backup.
func save_game() -> void:
	var json: String = bridge.save_json()
	if json == "":
		return
	if FileAccess.file_exists(SAVE_PATH):
		var old := FileAccess.get_file_as_string(SAVE_PATH)
		if old != "" and bridge.save_valid(old):
			write_text(BACKUP_PATH, old)
	write_text(SAVE_PATH, json)


func write_text(path: String, text: String) -> void:
	var f := FileAccess.open(path, FileAccess.WRITE)
	if f != null:
		f.store_string(text)


# Load the main save. The bridge uses the backup when the main text is bad.
func load_game() -> bool:
	if not FileAccess.file_exists(SAVE_PATH) and not FileAccess.file_exists(BACKUP_PATH):
		return false
	var main := ""
	var backup := ""
	if FileAccess.file_exists(SAVE_PATH):
		main = FileAccess.get_file_as_string(SAVE_PATH)
	if FileAccess.file_exists(BACKUP_PATH):
		backup = FileAccess.get_file_as_string(BACKUP_PATH)
	return bridge.load_json(main, backup)


# After a break, give the offline reward and show it in the panel.
func claim_offline_reward() -> void:
	var last: int = int(bridge.state().get("last_played_unix", 0))
	if last <= 0:
		return
	var away: int = int(Time.get_unix_time_from_system()) - last
	if away < MIN_OFFLINE_SECONDS:
		return
	var reward: Dictionary = bridge.claim_offline_reward(away)
	if not reward.get("ok", false):
		return
	notice_label.text = "Welcome back. Away %s: +%d XP, +%d Shards." % [
		format_duration(int(reward["seconds_credited"])), reward["xp"], reward["shards"]
	]
	notice_label.visible = true
	save_game()


func format_duration(seconds: int) -> String:
	var hours := seconds / 3600
	var minutes := (seconds % 3600) / 60
	if hours > 0:
		return "%dh %dm" % [hours, minutes]
	return "%dm" % minutes


# --- window -----------------------------------------------------------------

func setup_window() -> void:
	DisplayServer.window_set_flag(DisplayServer.WINDOW_FLAG_BORDERLESS, true)
	DisplayServer.window_set_flag(DisplayServer.WINDOW_FLAG_TRANSPARENT, true)
	DisplayServer.window_set_flag(DisplayServer.WINDOW_FLAG_ALWAYS_ON_TOP, true)
	DisplayServer.window_set_flag(DisplayServer.WINDOW_FLAG_RESIZE_DISABLED, true)
	get_viewport().transparent_bg = true


# Display scale of one screen: 96 DPI is 100%. On Windows, screen_get_scale()
# can still report 1.0 on a scaled display, so use the DPI value.
func screen_scale(screen: int) -> float:
	return maxf(float(DisplayServer.screen_get_dpi(screen)) / 96.0, 1.0)


# Where the window goes on a screen: centered horizontally, bottom edge on
# the bottom of the usable rect (just above the taskbar). UI sizes are
# logical pixels; the window size and position are physical pixels.
static func dock_rect(usable: Rect2i, logical_size: Vector2i, scale: float) -> Rect2i:
	var w := int(logical_size.x * scale)
	var h := int(logical_size.y * scale)
	var x := usable.position.x + (usable.size.x - w) / 2
	var y := usable.end.y - h
	return Rect2i(x, y, w, h)


func apply_window() -> void:
	var screen := DisplayServer.window_get_current_screen()
	last_screen = screen
	var usable := DisplayServer.screen_get_usable_rect(screen)
	var scale := screen_scale(screen)
	get_window().content_scale_factor = scale
	var logical_h := strip_height + (PANEL_HEIGHT if panel_open else 0)
	var rect := dock_rect(usable, Vector2i(SCREEN_WIDTH, logical_h), scale)
	DisplayServer.window_set_size(rect.size)
	DisplayServer.window_set_position(rect.position)


func set_click_through(on: bool) -> void:
	click_through = on
	apply_click_through()
	status("click-through: %s (F8)" % ("on" if on else "off"))


func _process(_delta: float) -> void:
	if click_through:
		apply_click_through()
	# Dock again when the window is moved to another screen.
	var screen := DisplayServer.window_get_current_screen()
	if screen != last_screen:
		apply_window()


# Click-through on: clicks pass to the apps below everywhere except on the
# Click-through button itself. The button stays usable, so the player can
# always turn click-through off again. On Windows, window_set_mouse_passthrough
# sets the window shape, so while click-through is on the window shrinks to
# just the button and returns to the full strip and panel when it is off.
func apply_click_through() -> void:
	if not click_through:
		if region_key != "":
			region_key = ""
			DisplayServer.window_set_mouse_passthrough(PackedVector2Array())
		return
	var scale := get_window().content_scale_factor
	var rect := through_btn.get_global_rect().grow(4.0)
	var x0 := rect.position.x * scale
	var y0 := rect.position.y * scale
	var x1 := rect.end.x * scale
	var y1 := rect.end.y * scale
	var key := "%d,%d,%d,%d" % [x0, y0, x1, y1]
	if key == region_key:
		return
	region_key = key
	DisplayServer.window_set_mouse_passthrough(PackedVector2Array([
		Vector2(x0, y0), Vector2(x1, y0), Vector2(x1, y1), Vector2(x0, y1),
	]))


func _unhandled_key_input(event: InputEvent) -> void:
	var key := event as InputEventKey
	if key == null or not key.pressed or key.echo:
		return
	if key.keycode == KEY_F8:
		set_click_through(not click_through)
	elif key.keycode == KEY_F9:
		toggle_panel()
	elif key.keycode == KEY_F10:
		cycle_height()


func cycle_height() -> void:
	var idx := STRIP_STEPS.find(strip_height)
	strip_height = STRIP_STEPS[(idx + 1) % STRIP_STEPS.size()]
	strip.custom_minimum_size.y = strip_height
	class_icon.custom_minimum_size = Vector2(strip_height - 16, strip_height - 16)
	apply_window()


# --- UI -----------------------------------------------------------------------

func build_ui() -> void:
	theme = Ui.make_theme()
	var root := VBoxContainer.new()
	root.add_theme_constant_override("separation", 4)
	add_child(root)
	root.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)

	panel = build_panel()
	root.add_child(panel)

	strip = build_strip()
	root.add_child(strip)

	arena = Arena.new()
	arena.position = Vector2.ZERO
	arena.size = Vector2(SCREEN_WIDTH, PANEL_HEIGHT)
	arena.z_index = 40
	add_child(arena)
	arena.finished.connect(_on_arena_finished)


func build_strip() -> PanelContainer:
	var bar := PanelContainer.new()
	bar.custom_minimum_size.y = strip_height
	var sb := Ui.flat(Color(0.080, 0.070, 0.076, 0.985), Ui.BORDER, 8, 10.0, 4.0)
	sb.corner_radius_bottom_left = 0
	sb.corner_radius_bottom_right = 0
	sb.border_width_bottom = 0
	bar.add_theme_stylebox_override("panel", sb)
	Ui.add_bg_texture(bar, Ui.stone_texture(192, 64, Color(0.115, 0.095, 0.092), 0.5), Color(1, 1, 1, 0.6))

	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 6)
	bar.add_child(row)

	var logo := HBoxContainer.new()
	logo.add_theme_constant_override("separation", 5)
	row.add_child(logo)
	logo.add_child(Ui.art_rect("skills", "fireball", 22.0, "embers", Ui.EMBER))
	var title := Ui.label("ASHBOUND", 17, Ui.GOLD)
	title.add_theme_font_override("font", Ui.font_weight(700))
	title.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	logo.add_child(title)

	var badge := PanelContainer.new()
	badge.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	badge.add_theme_stylebox_override("panel", Ui.flat(Color(0.04, 0.035, 0.045, 0.85), Color(0.36, 0.28, 0.20, 0.9), 5, 7.0, 3.0))
	var badge_row := HBoxContainer.new()
	badge_row.add_theme_constant_override("separation", 5)
	badge.add_child(badge_row)
	class_icon = Ui.glyph("embers", strip_height - 16.0, Ui.GOLD_SOFT)
	badge_row.add_child(class_icon)
	class_label = Ui.label("", 14, Color(1.0, 0.96, 0.88))
	class_label.add_theme_font_override("font", Ui.font_weight(700))
	badge_row.add_child(class_label)
	row.add_child(badge)

	stats_label = Ui.label("", 12, Ui.MUTED)
	stats_label.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	row.add_child(stats_label)

	row.add_child(Ui.glyph("heart", 16.0, Ui.LIFE.lightened(0.28)))
	life_bar = Ui.meter(1.0, Ui.LIFE, 70.0, 18.0)
	life_bar.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(life_bar)
	life_text = life_bar.get_node("Text")

	row.add_child(Ui.glyph("laurels", 16.0, Ui.XP))
	xp_bar = Ui.meter(0.0, Ui.XP, 70.0, 18.0)
	xp_bar.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(xp_bar)
	xp_text = xp_bar.get_node("Text")

	var shard_chip := PanelContainer.new()
	shard_chip.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	shard_chip.tooltip_text = "Shards"
	shard_chip.add_theme_stylebox_override("panel", Ui.flat(Color(0.04, 0.035, 0.045, 0.85), Color(0.30, 0.42, 0.55, 0.9), 5, 7.0, 3.0))
	var shard_row := HBoxContainer.new()
	shard_row.add_theme_constant_override("separation", 5)
	shard_chip.add_child(shard_row)
	shard_row.add_child(Ui.art_rect("skills", "ice_shard", 15.0, "crystal", Color(0.62, 0.86, 1.0)))
	shard_label = Ui.label("0", 13, Color(0.78, 0.92, 1.0))
	shard_row.add_child(shard_label)
	row.add_child(shard_chip)

	var panel_btn := Ui.button("Panel", "scroll")
	panel_btn.tooltip_text = "Show or hide the panel (F9)"
	panel_btn.pressed.connect(toggle_panel)
	row.add_child(panel_btn)

	var height_btn := Ui.button("Height", "expand")
	height_btn.tooltip_text = "Change the strip height (F10)"
	height_btn.pressed.connect(cycle_height)
	row.add_child(height_btn)

	through_btn = Ui.button("Click-through", "cursor")
	through_btn.tooltip_text = "Let clicks pass to the apps below (F8)"
	through_btn.pressed.connect(func(): set_click_through(not click_through))
	row.add_child(through_btn)

	return bar


func build_panel() -> PanelContainer:
	var p := PanelContainer.new()
	p.size_flags_vertical = Control.SIZE_EXPAND_FILL
	var sb := Ui.flat(Ui.BG, Ui.BORDER, 8, 12.0, 8.0)
	sb.shadow_color = Color(0, 0, 0, 0.45)
	sb.shadow_size = 8
	p.add_theme_stylebox_override("panel", sb)
	Ui.add_bg_texture(p, Ui.stone_texture(256, 256, Color(0.085, 0.072, 0.082), 0.42), Color(1, 1, 1, 0.55))

	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", 6)
	p.add_child(col)

	notice_label = Label.new()
	notice_label.add_theme_color_override("font_color", Color(1.0, 0.8, 0.45))
	notice_label.visible = false
	col.add_child(notice_label)

	var tabs := HBoxContainer.new()
	tabs.add_theme_constant_override("separation", 6)
	col.add_child(tabs)
	var tab_art := [["items", "plate_armor"], ["skills", "nature_heal"], ["skills", "crossed_slash"], ["bosses", "lich"]]
	for i in TAB_NAMES.size():
		var b := painted_button(TAB_NAMES[i], tab_art[i][0], tab_art[i][1])
		b.add_theme_font_override("font", Ui.font_weight(600))
		b.pressed.connect(select_tab.bind(i))
		tabs.add_child(b)
		tab_buttons.append(b)

	var spacer := Control.new()
	spacer.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	tabs.add_child(spacer)

	var close_btn := Ui.button("", "cancel")
	close_btn.tooltip_text = "Close the panel (F9)"
	close_btn.pressed.connect(toggle_panel)
	tabs.add_child(close_btn)

	var sep := ColorRect.new()
	sep.color = Color(0.45, 0.34, 0.20, 0.55)
	sep.custom_minimum_size = Vector2(0, 1)
	sep.mouse_filter = Control.MOUSE_FILTER_IGNORE
	col.add_child(sep)

	var scroll := ScrollContainer.new()
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	scroll.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	col.add_child(scroll)

	tab_body = VBoxContainer.new()
	tab_body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	tab_body.add_theme_constant_override("separation", 5)
	scroll.add_child(tab_body)

	status_label = Label.new()
	status_label.add_theme_color_override("font_color", Color(0.72, 0.70, 0.74))
	status_label.add_theme_font_size_override("font_size", 12)
	col.add_child(status_label)

	return p


func toggle_panel() -> void:
	if arena != null and arena.active:
		arena.finish_now()
	panel_open = not panel_open
	panel.visible = panel_open
	apply_window()


# Save after every action that changes the game state.
func commit() -> void:
	save_game()
	refresh_all()


func select_tab(index: int) -> void:
	active_tab = index
	last_result = ""
	refresh_all()


# A small uppercase section header in the panel body.
func section_header(text: String) -> Label:
	var l := Ui.label(text, 12, Ui.MUTED)
	l.add_theme_font_override("font", Ui.font_weight(700))
	l.add_theme_color_override("font_color", Ui.GOLD_SOFT)
	tab_body.add_child(l)
	return l


func clear_body() -> void:
	for child in tab_body.get_children():
		tab_body.remove_child(child)
		child.queue_free()


func status(text: String) -> void:
	status_label.text = text


func refresh_all() -> void:
	refresh_state()
	for i in tab_buttons.size():
		tab_buttons[i].disabled = i == active_tab
		style_tab_button(tab_buttons[i], i == active_tab)
	clear_body()
	match active_tab:
		0: tab_inventory()
		1: tab_tree()
		2: tab_skills()
		3: tab_maps()


func style_tab_button(b: Button, active: bool) -> void:
	if active:
		b.add_theme_stylebox_override("disabled", Ui.flat(Color(0.26, 0.19, 0.11, 0.98), Ui.GOLD, 5, 10.0, 4.0))
		b.add_theme_color_override("font_disabled_color", Ui.GOLD)
		b.add_theme_color_override("icon_disabled_color", Color(1, 1, 1, 1))
	else:
		b.remove_theme_stylebox_override("disabled")
		b.remove_theme_color_override("font_disabled_color")
		b.remove_theme_color_override("icon_disabled_color")


func class_icon_name(cls: String) -> String:
	match cls:
		"Ironbound": return "shield_check"
		"Shade": return "bow"
		"Emberwright": return "book"
	return "embers"


# Painted class badge icons (art/skills, ParkEusung CC0) by class name.
const CLASS_ART := {
	"Ironbound": "sacred_shield",
	"Shade": "poison_dagger",
	"Emberwright": "magic_missile",
}


# Pixel hero sprites (art/sprites, 0x72 DungeonTileset II, CC0) by class.
func class_sprite_name(cls: String) -> String:
	match cls:
		"Shade": return "elf_f"
		"Emberwright": return "wizzard_m"
	return "knight_m"


# The badge texture on the strip: painted art when it exists, else the glyph.
func class_art_texture(cls: String) -> Texture2D:
	if CLASS_ART.has(cls):
		return Ui.art("skills", CLASS_ART[cls])
	return Ui.icon(class_icon_name(cls))


# Painted item icon (ParkEusung CC0) by item slot and name. The art comes from
# art/items/ (Dark Fantasy Weapons, Armor & Gear - Free Starter Pack), which has
# four weapons, four pieces of armor and four accessories. Weapons are picked by
# type (sword, axe, dagger, staff), and the other slots use one fixed icon.
# Returns "folder/file", or "" when the glyph should be used instead.
const ITEM_ART := {
	"Weapon": "greatsword",
	"Helm": "knight_helm",
	"Armor": "plate_armor",
	"Gloves": "kite_shield",
	"Boots": "horned_helm",
	"Ring": "signet_ring",
}

func item_art_name(item_name: String, slot: String = "", base: String = "") -> String:
	# A unique is named after its own story. Its base type says what it looks like.
	var n := (base if base != "" else item_name).to_lower()
	if slot == "Weapon":
		if n.contains("bow"):
			return "items/ember_bow"
		if n.contains("axe") or n.contains("pick") or n.contains("shear") or n.contains("clapper"):
			return "items/battle_axe"
		if n.contains("dagger") or n.contains("knife") or n.contains("needle") or n.contains("thorn") or n.contains("shears"):
			return "items/twin_daggers"
		if n.contains("staff") or n.contains("rod") or n.contains("root") or n.contains("branch") or n.contains("light"):
			return "items/fire_staff"
		if n.contains("maul") or n.contains("hammer") or n.contains("edge") or n.contains("blade") or n.contains("sword") or n.contains("bulwark"):
			return "items/greatsword"
	if slot == "Ring":
		return "items/signet_ring"
	if slot == "Helm":
		return "items/knight_helm" if (n.contains("helm") or n.contains("casque") or n.contains("mask") or n.contains("crown")) else "items/horned_helm"
	if slot == "Armor":
		if n.contains("cloak") or n.contains("robe") or n.contains("coat") or n.contains("mantle"):
			return "items/shadow_cloak"
		return "items/plate_armor"
	if slot == "Gloves":
		return "items/kite_shield"
	if slot == "Boots":
		return "items/horned_helm"
	# No slot given: fall back to the name.
	if ITEM_ART.has(slot):
		return "items/" + str(ITEM_ART[slot])
	return ""


# A button with a painted icon in its own colors (white tint matches the theme).
func painted_button(text: String, folder: String, art_name: String) -> Button:
	var b := Ui.button(text)
	b.icon = Ui.art(folder, art_name)
	b.add_theme_color_override("icon_normal_color", Color(1, 1, 1, 1))
	b.add_theme_color_override("icon_hover_color", Color(1, 1, 1, 1))
	b.add_theme_color_override("icon_pressed_color", Color(1, 1, 1, 1))
	return b


# A painted item tile (painted art inside a colored frame), or the glyph tile.
func item_tile(item_name: String, px: float, color: Color, border: Color = Ui.BORDER, tile_size: float = 44.0, slot: String = "", base: String = "") -> PanelContainer:
	var art_key := item_art_name(item_name, slot, base)
	if art_key != "":
		var parts := art_key.split("/")
		return Ui.tile_with(Ui.art_rect(parts[0], parts[1], px, item_icon_name(item_name), color), color, border, tile_size)
	return Ui.tile(item_icon_name(item_name), px, color, border, tile_size)


func refresh_state() -> void:
	var st: Dictionary = bridge.state()
	if not st.get("ok", false):
		class_label.text = "no game"
		return
	class_label.text = "%s  Lv %d" % [st["class"], st["level"]]
	class_icon.texture = class_art_texture(str(st["class"]))
	class_icon.modulate = Color(1, 1, 1, 1)
	stats_label.text = "Dmg %d  Crit %.0f%%" % [st["raw_damage"], float(st["crit_chance"]) * 100.0]
	life_text.text = "Life %d" % st["max_life"]
	life_bar.ratio = 1.0
	life_bar.queue_redraw()
	var xp: int = int(st["xp"])
	var xp_next: int = maxi(int(st["xp_next"]), 1)
	xp_text.text = "XP %d / %d" % [xp, xp_next]
	xp_bar.ratio = float(xp) / float(xp_next)
	xp_bar.queue_redraw()
	shard_label.text = str(st["shard"])


# --- tabs ---------------------------------------------------------------------

func rarity_color(rarity: String) -> Color:
	match rarity:
		"Magic": return Color(0.56, 0.68, 1.0)
		"Rare": return Color(1.0, 0.85, 0.35)
		"Unique": return Color(1.0, 0.56, 0.30)
	return Color(0.86, 0.84, 0.80)


# Pick an icon for an item from its base name (weapons by type, else by slot).
func item_icon_name(item_name: String) -> String:
	var n := item_name.to_lower()
	if n.contains("bow"): return "bow"
	if n.contains("staff") or n.contains("rod"): return "staff"
	if n.contains("dagger") or n.contains("knife"): return "daggers"
	if n.contains("hammer") or n.contains("maul") or n.contains("pick"): return "warhammer"
	if n.contains("axe"): return "axe"
	if n.contains("sword") or n.contains("blade"): return "sword"
	if n.contains("ring") or n.contains("band") or n.contains("loop") or n.contains("seal") or n.contains("signet") or n.contains("circle"): return "ring"
	if n.contains("boot") or n.contains("tread") or n.contains("step") or n.contains("greave") or n.contains("sole") or n.contains("path") or n.contains("stride"): return "boots"
	if n.contains("glove") or n.contains("gauntlet") or n.contains("grip") or n.contains("wrap") or n.contains("cuff") or n.contains("hand") or n.contains("talon"): return "gauntlet"
	if n.contains("hood") or n.contains("mask") or n.contains("crown") or n.contains("helm") or n.contains("casque") or n.contains("veil"): return "helm"
	return "breastplate"


func node_icon_name(kind: String) -> String:
	match kind:
		"keystone": return "star_skull"
		"ascendancy": return "jewel_crown"
	return "branch_arrow"


# Painted skill icons (art/skills, ParkEusung CC0) by skill id. If a skill has
# no entry here, skill_icon_name() picks a game-icons.net glyph instead.
const SKILL_ART := {
	"skill_cleave": "crossed_slash",
	"skill_shield_bash": "sacred_shield",
	"skill_ember_slash": "berserk",
	"skill_ground_slam": "divine_light",
	"skill_pierce": "poison_dagger",
	"skill_frost_shot": "ice_shard",
	"skill_flicker_strike": "magic_missile",
	"skill_venom_cloud": "vine_whip",
	"skill_arc": "lightning_spear",
	"skill_fireball": "fireball",
	"skill_frost_nova": "nature_heal",
	"skill_void_bolt": "shadow_bolt",
}

# Painted boss icons (art/bosses, ParkEusung CC0) by boss id. If a boss has no
# entry here, BOSS_ART_BY_TIER picks one from the dungeon tier instead.
const BOSS_ART := {
	"boss_kiln_tyrant": "fire_demon",
	"boss_gallows_warden": "skeleton_warrior",
	"boss_flood_warden": "kraken",
	"boss_split_reflection": "mimic",
	"boss_reliquary_bell": "fallen_angel",
	"boss_rotroot_mother": "slime",
	"boss_oathbreaker_captain": "death_knight",
	"boss_emberwood_stag": "werewolf",
	"boss_frozen_abbess": "vampire_lord",
	"boss_slag_golem": "goblin",
	"boss_quarry_drake": "elder_dragon",
	"boss_catacomb_choir": "lich",
	"boss_rampart_colossus": "death_knight",
	"boss_glass_regent": "vampire_lord",
	"boss_spire_archon": "fallen_angel",
	"boss_void_choir": "lich",
	"boss_crypt_keepers": "skeleton_warrior",
	"boss_vault_mimic": "mimic",
	"boss_bell_ringer": "fallen_angel",
	"boss_foundry_bellows": "fire_demon",
	"boss_chapel_cantor": "vampire_lord",
	"boss_barrow_king": "death_knight",
	"boss_ark_helmsman": "kraken",
	"boss_garden_tender": "slime",
	"boss_crownless_king": "death_knight",
	"boss_quiet_warden": "goblin",
}
const BOSS_ART_BY_TIER := ["goblin", "skeleton_warrior", "kraken", "mimic", "fallen_angel", "slime", "death_knight", "werewolf", "vampire_lord", "goblin", "elder_dragon", "lich", "death_knight", "vampire_lord", "fallen_angel", "lich"]


# The painted skill icon key for a skill id, or "" if there is none.
func skill_art_name(skill_id: String) -> String:
	if SKILL_ART.has(skill_id):
		return SKILL_ART[skill_id]
	# Fall back to the name, in case a caller passes a name instead of an id.
	var n := skill_id.to_lower()
	if n.contains("cleave"): return "crossed_slash"
	if n.contains("shield"): return "sacred_shield"
	if n.contains("ember"): return "berserk"
	if n.contains("slam"): return "divine_light"
	if n.contains("pierce"): return "poison_dagger"
	if n.contains("frost shot"): return "ice_shard"
	if n.contains("flicker"): return "magic_missile"
	if n.contains("venom"): return "vine_whip"
	if n.contains("arc"): return "lightning_spear"
	if n.contains("fireball"): return "fireball"
	if n.contains("frost nova"): return "nature_heal"
	if n.contains("void"): return "shadow_bolt"
	return ""


# The painted boss icon key for a dungeon row from the bridge.
func boss_art_name(row: Dictionary) -> String:
	var boss_id := str(row.get("boss_id", ""))
	if BOSS_ART.has(boss_id):
		return BOSS_ART[boss_id]
	var tier := clampi(int(row.get("tier", 1)), 1, BOSS_ART_BY_TIER.size())
	return BOSS_ART_BY_TIER[tier - 1]


# A painted skill tile, or the plain glyph tile if no art exists.
func skill_tile(skill_id: String, px: float, color: Color, border: Color = Ui.BORDER, tile_size: float = 44.0) -> PanelContainer:
	var art_name := skill_art_name(skill_id)
	if art_name != "":
		return Ui.tile_with(Ui.art_rect("skills", art_name, px, "sword", color), color, border, tile_size)
	return Ui.tile(skill_icon_name(skill_id), px, color, border, tile_size)


# A small painted skill image for a button or row.
func skill_glyph(skill_id: String, px: float, color: Color) -> TextureRect:
	var art_name := skill_art_name(skill_id)
	if art_name != "":
		return Ui.art_rect("skills", art_name, px, "sword", color)
	return Ui.glyph(skill_icon_name(skill_id), px, color)


# The texture for a Button.icon on a skill row: painted art when it exists,
# otherwise the plain game-icons.net glyph.
func skill_art_texture(skill_id: String) -> Texture2D:
	var art_name := skill_art_name(skill_id)
	if art_name != "":
		return Ui.art("skills", art_name)
	return Ui.icon(skill_icon_name(skill_id))


func skill_icon_name(skill_name: String) -> String:
	var n := skill_name.to_lower()
	if n.contains("arc"): return "lightning_arc"
	if n.contains("cleave"): return "cleaver"
	if n.contains("ember"): return "fire_wave"
	if n.contains("fire"): return "fireball"
	if n.contains("flicker"): return "crossed_slashes"
	if n.contains("frost nova"): return "snowflake"
	if n.contains("frost"): return "ice_spear"
	if n.contains("slam"): return "hammer_drop"
	if n.contains("pierce"): return "arrowhead"
	if n.contains("shield"): return "shieldcomb"
	if n.contains("venom"): return "poison_gas"
	if n.contains("void"): return "orb_direction"
	return "sword"


# Painted support icon (art/skills, ParkEusung CC0) by support name. Supports
# about an element or an attack use the matching painted icon; the rest keep
# their game-icons.net glyph.
func support_art_name(sup_name: String) -> String:
	var n := sup_name.to_lower()
	if n.contains("added fire") or n.contains("ember focus"): return "fireball"
	if n.contains("added cold") or n.contains("ice focus"): return "ice_shard"
	if n.contains("added lightning") or n.contains("storm focus"): return "lightning_spear"
	if n.contains("void focus") or n.contains("deep cuts") or n.contains("sharp eye"): return "shadow_bolt"
	if n.contains("brutal") or n.contains("wide sweep") or n.contains("drinking"): return "berserk"
	if n.contains("far shot") or n.contains("quick cast") or n.contains("swift"): return "magic_missile"
	if n.contains("elemental surge"): return "fireball"
	if n.contains("lasting hold"): return "nature_heal"
	if n.contains("tempered guard"): return "sacred_shield"
	return ""


func support_icon_name(sup_name: String) -> String:
	var n := sup_name.to_lower()
	if n.contains("cold"): return "ice_bolt"
	if n.contains("fire"): return "fire_zone"
	if n.contains("lightning"): return "lightning_branches"
	if n.contains("brutal"): return "thor_hammer"
	if n.contains("deep cuts"): return "bleeding_wound"
	if n.contains("drinking"): return "bleeding_heart"
	if n.contains("elemental"): return "burning_meteor"
	if n.contains("ember"): return "burning_eye"
	if n.contains("far shot"): return "arrow_cluster"
	if n.contains("ice"): return "ice_shield"
	if n.contains("lasting"): return "hourglass"
	if n.contains("quick"): return "sprint"
	if n.contains("sharp eye"): return "eyeball"
	if n.contains("storm"): return "lightning_helix"
	if n.contains("swift"): return "crossed_air_flows"
	if n.contains("tempered"): return "magic_shield"
	if n.contains("void"): return "orbital"
	if n.contains("wide"): return "axe"
	return "check"


func _on_craft_selected(idx: int) -> void:
	craft_idx = idx


func inv_tab_button(text: String, active: bool) -> Button:
	var b := Button.new()
	b.text = text
	b.focus_mode = Control.FOCUS_NONE
	b.custom_minimum_size = Vector2(190.0, 26.0)
	b.add_theme_font_override("font", Ui.font_weight(600))
	b.add_theme_font_size_override("font_size", 13)
	if active:
		b.add_theme_stylebox_override("disabled", Ui.flat(Color(0.26, 0.19, 0.11, 0.98), Ui.GOLD, 5, 10.0, 3.0))
		b.add_theme_color_override("font_disabled_color", Ui.GOLD)
	else:
		b.add_theme_stylebox_override("normal", Ui.flat(Color(0.12, 0.095, 0.075, 0.96), Color(0.42, 0.32, 0.20, 0.95), 5, 10.0, 3.0))
		b.add_theme_stylebox_override("hover", Ui.flat(Color(0.18, 0.14, 0.10, 0.98), Ui.GOLD, 5, 10.0, 3.0))
		b.add_theme_color_override("font_color", Ui.GOLD_SOFT)
		b.add_theme_color_override("font_hover_color", Ui.GOLD)
	return b


func set_inv_view(view: int) -> void:
	inv_view = view
	inv_selected_uid = 0
	inv_selected_slot = ""
	refresh_all()


func item_art_control(item: Dictionary, px: float, color: Color) -> Control:
	var item_name := str(item.get("name", ""))
	var key := item_art_name(item_name, str(item.get("slot", "")), str(item.get("base", "")))
	if key != "":
		var parts := key.split("/")
		return Ui.art_rect(parts[0], parts[1], px, item_icon_name(item_name), color)
	return Ui.glyph(item_icon_name(item_name), px, color)


# Painted item art texture for one equipped item, or null when the slot is empty
# or uses only a glyph.
func item_painted_texture(item: Variant) -> Texture2D:
	if item == null:
		return null
	var entry: Dictionary = item
	var key := item_art_name(str(entry.get("name", "")), str(entry.get("slot", "")), str(entry.get("base", "")))
	if key == "":
		return null
	var parts := key.split("/")
	return Ui.art(parts[0], parts[1])


func hero_class_color(cls: String) -> Color:
	match cls:
		"Shade": return Color(0.62, 0.86, 0.66)
		"Emberwright": return Color(1.0, 0.58, 0.34)
	return Color(0.90, 0.70, 0.42)


func inv_grid_slot(item: Variant, source: int) -> Control:
	var tile := PanelContainer.new()
	tile.custom_minimum_size = Vector2(36.0, 36.0)
	tile.mouse_filter = Control.MOUSE_FILTER_STOP
	if item == null:
		tile.add_theme_stylebox_override("panel", Ui.flat(Color(0.055, 0.05, 0.062, 0.95), Color(0.20, 0.175, 0.17, 0.85), 3, 0.0, 0.0))
		tile.mouse_default_cursor_shape = Control.CURSOR_ARROW
		return tile
	var rc := rarity_color(str(item.get("rarity", "Normal")))
	var uid := int(item.get("uid", 0))
	var sel := uid == inv_selected_uid
	var border := Color(1.0, 0.84, 0.42, 1.0) if sel else Color(rc.r, rc.g, rc.b, 0.82)
	var bg := Color(0.05 + rc.r * 0.11, 0.045 + rc.g * 0.11, 0.05 + rc.b * 0.11, 0.97)
	var sb := Ui.flat(bg, border, 3, 3.0, 3.0)
	sb.set_border_width_all(2 if sel else 1)
	tile.add_theme_stylebox_override("panel", sb)
	tile.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	tile.tooltip_text = str(item.get("name", ""))
	var art := item_art_control(item, 24.0, rc)
	art.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	art.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	tile.add_child(art)
	tile.gui_input.connect(_on_inv_slot_input.bind(uid, source))
	return tile


func _on_inv_slot_input(event: InputEvent, uid: int, _source: int) -> void:
	if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
		inv_selected_uid = uid
		inv_selected_slot = ""
		refresh_all()


func _on_equipped_slot_input(event: InputEvent, slot_name: String) -> void:
	if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
		inv_selected_slot = slot_name
		inv_selected_uid = 0
		refresh_all()


func empty_slot_glyph(slot_name: String) -> String:
	match slot_name:
		"Weapon": return "sword"
		"Helm": return "helm"
		"Armor": return "breastplate"
		"Gloves": return "gauntlet"
		"Boots": return "boots"
		"Ring": return "ring"
	return "bag"


func equipped_slot_tile(slot_name: String, item: Variant) -> Control:
	if item == null:
		var empty := Ui.tile(empty_slot_glyph(slot_name), 20.0, Color(0.38, 0.35, 0.38), Color(0.24, 0.21, 0.20, 0.9), 40.0)
		empty.tooltip_text = "%s: empty" % slot_name
		empty.mouse_filter = Control.MOUSE_FILTER_STOP
		return empty
	var rc := rarity_color(str(item.get("rarity", "Normal")))
	var tile := item_tile(str(item.get("name", "")), 26.0, rc, Color(rc.r, rc.g, rc.b, 0.85), 40.0, slot_name, str(item.get("base", "")))
	var lines: Array = item.get("lines", [])
	var stats: Array = []
	for i in range(1, lines.size()):
		stats.append(str(lines[i]))
	var stat_txt := " | ".join(PackedStringArray(stats))
	tile.tooltip_text = "%s: %s\n%s" % [slot_name, str(item.get("name", "")), stat_txt]
	tile.mouse_filter = Control.MOUSE_FILTER_STOP
	tile.mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	tile.gui_input.connect(_on_equipped_slot_input.bind(slot_name))
	return tile


# Task Bar Hero style hero card: equipment slots around an animated portrait.
func build_hero_card(st: Dictionary, equipped_by_slot: Dictionary) -> PanelContainer:
	var card := Ui.card(Ui.BORDER, Color(0.095, 0.082, 0.10, 0.97), 12.0, 5.0)
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 12)
	card.add_child(row)
	var left := VBoxContainer.new()
	left.add_theme_constant_override("separation", 4)
	for slot_name in ["Weapon", "Helm", "Armor"]:
		left.add_child(equipped_slot_tile(slot_name, equipped_by_slot.get(slot_name, null)))
	row.add_child(left)
	var mid := VBoxContainer.new()
	mid.add_theme_constant_override("separation", 1)
	mid.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	mid.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	var cls := str(st.get("class", "Ironbound"))
	var equipped_art := {}
	for art_slot in ["Weapon", "Helm", "Armor", "Gloves"]:
		equipped_art[art_slot] = item_painted_texture(equipped_by_slot.get(art_slot, null))
	var portrait = PaperDoll.new()
	portrait.custom_minimum_size = Vector2(150.0, 92.0)
	portrait.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	portrait.setup(equipped_art, hero_class_color(cls))
	mid.add_child(portrait)
	var name_lbl := Ui.label(cls, 15, Ui.GOLD)
	name_lbl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	name_lbl.add_theme_font_override("font", Ui.font_weight(700))
	mid.add_child(name_lbl)
	var lvl := Ui.label("Level %d" % int(st.get("level", 1)), 12, Color(0.92, 0.85, 0.72))
	lvl.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	mid.add_child(lvl)
	var stat := Ui.label("Life %d  -  Dmg %d" % [int(st.get("max_life", 0)), int(st.get("raw_damage", 0))], 11, Ui.MUTED)
	stat.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	mid.add_child(stat)
	row.add_child(mid)
	var right := VBoxContainer.new()
	right.add_theme_constant_override("separation", 4)
	for slot_name in ["Gloves", "Boots", "Ring"]:
		right.add_child(equipped_slot_tile(slot_name, equipped_by_slot.get(slot_name, null)))
	row.add_child(right)
	var info := VBoxContainer.new()
	info.add_theme_constant_override("separation", 3)
	info.custom_minimum_size.x = 330.0
	info.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	var t1 := Ui.label("GEAR & STASH", 12, Ui.GOLD_SOFT)
	t1.add_theme_font_override("font", Ui.font_weight(700))
	info.add_child(t1)
	var hint := Ui.label("Click an item in the grid to inspect it. Equip stronger gear from the bag, store spare items in the stash, or move stash items back when you need them.", 11, Ui.MUTED)
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	info.add_child(hint)
	var eq_count := 0
	for v in equipped_by_slot.values():
		if v != null:
			eq_count += 1
	var counts := Ui.label("Equipped %d / 6    Bag %d / %d    Stash %d / %d" % [
		eq_count, int(st.get("bag_count", 0)), int(st.get("bag_size", 40)), int(st.get("stash_count", 0)), int(st.get("stash_size", 40))
	], 11, Color(0.72, 0.68, 0.62))
	info.add_child(counts)
	row.add_child(info)
	return card


func build_item_detail(item: Dictionary, source: int) -> PanelContainer:
	var card := Ui.card(Ui.BORDER, Ui.BG_CARD, 12.0, 6.0)
	card.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	card.size_flags_vertical = Control.SIZE_EXPAND_FILL
	var col := VBoxContainer.new()
	col.add_theme_constant_override("separation", 4)
	card.add_child(col)
	if item.is_empty():
		var empty_lbl := Ui.label("No items here yet. Run a dungeon to find gear.", 13, Ui.MUTED)
		empty_lbl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		col.add_child(empty_lbl)
		return card
	var rc := rarity_color(str(item.get("rarity", "Normal")))
	var head := HBoxContainer.new()
	head.add_theme_constant_override("separation", 8)
	col.add_child(head)
	head.add_child(item_art_control(item, 34.0, rc))
	var hcol := VBoxContainer.new()
	hcol.add_theme_constant_override("separation", 1)
	hcol.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	head.add_child(hcol)
	var title := Ui.label(str(item.get("name", "")), 16, rc)
	title.add_theme_font_override("font", Ui.font_weight(700))
	title.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hcol.add_child(title)
	var lines: Array = item.get("lines", [])
	var head_line := str(lines[0]) if lines.size() > 0 else "%s [%s]" % [str(item.get("name", "")), str(item.get("rarity", ""))]
	var sub := Ui.label("%s  -  %s" % [str(item.get("slot", "")), head_line], 12, Ui.MUTED)
	sub.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hcol.add_child(sub)
	for i in range(1, lines.size()):
		var ln := Ui.label(str(lines[i]), 12, Color(0.76, 0.80, 0.84))
		ln.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		col.add_child(ln)
	var actions := HBoxContainer.new()
	actions.add_theme_constant_override("separation", 6)
	col.add_child(actions)
	var uid := int(item.get("uid", 0))
	if source == 0:
		var b_equip := painted_button("Equip", "items", "kite_shield")
		b_equip.tooltip_text = "Put this item on"
		b_equip.pressed.connect(do_equip.bind(uid))
		actions.add_child(b_equip)
		var b_craft := Ui.button("Craft", "anvil")
		b_craft.tooltip_text = "Use one craft material on this item"
		b_craft.pressed.connect(do_craft.bind(uid))
		actions.add_child(b_craft)
		var b_store := Ui.button("Store", "bag")
		b_store.tooltip_text = "Move this item to the stash"
		b_store.pressed.connect(do_deposit.bind(uid))
		actions.add_child(b_store)
		var b_salvage := Ui.button("Salvage", "recycle")
		b_salvage.tooltip_text = "Break this item down for Shards"
		b_salvage.pressed.connect(do_salvage.bind(uid))
		actions.add_child(b_salvage)
	elif source == 1:
		var b_to_bag := Ui.button("To Bag", "bag")
		b_to_bag.tooltip_text = "Move this item back to the bag"
		b_to_bag.pressed.connect(do_withdraw.bind(uid))
		actions.add_child(b_to_bag)
		var b_equip2 := Ui.button("Equip", "sword")
		b_equip2.tooltip_text = "Move this item to the bag and put it on"
		b_equip2.pressed.connect(do_stash_equip.bind(uid))
		actions.add_child(b_equip2)
	elif source == 2:
		var eq_lbl := Ui.label("EQUIPPED", 12, Ui.GOLD)
		eq_lbl.add_theme_font_override("font", Ui.font_weight(600))
		var eq_hint := Ui.label("Select a bag or stash item to change gear.", 11, Ui.MUTED)
		eq_hint.size_flags_vertical = Control.SIZE_SHRINK_CENTER
		actions.add_child(eq_lbl)
		actions.add_child(eq_hint)
	return card


func tab_inventory() -> void:
	var st: Dictionary = bridge.state()
	# Top row: wallet chips on the left, craft material picker on the right.
	var top := HBoxContainer.new()
	top.add_theme_constant_override("separation", 6)
	tab_body.add_child(top)
	var wallet := HBoxContainer.new()
	wallet.add_theme_constant_override("separation", 6)
	top.add_child(wallet)
	var currencies := [
		["shard", "Shard", "crystal", Color(0.60, 0.86, 1.0), "skills/ice_shard"],
		["ember", "Ember", "fire_small", Color(1.0, 0.58, 0.30), "skills/fireball"],
		["rune", "Rune", "rune", Color(0.72, 0.66, 1.0), ""],
		["sigil", "Sigil", "sigil", Color(0.95, 0.58, 0.74), ""],
		["essence", "Essence", "flask", Color(0.58, 0.90, 0.68), "skills/nature_heal"],
		["core", "Core", "orb", Color(1.0, 0.82, 0.40), ""],
	]
	for c in currencies:
		var chip_text := "%s  %d" % [c[1], st[c[0]]]
		if c[4] != "":
			var parts := str(c[4]).split("/")
			wallet.add_child(Ui.chip_art(parts[0], parts[1], chip_text, c[3], Ui.BG_CARD, 8.0, c[2]))
		else:
			wallet.add_child(Ui.chip(c[2], chip_text, c[3], Ui.BG_CARD, 8.0, true))
	var spacer := Control.new()
	spacer.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	top.add_child(spacer)
	top.add_child(Ui.glyph("anvil", 16.0, Ui.GOLD_SOFT))
	var mat_label := Ui.label("Craft material", 12, Ui.MUTED)
	mat_label.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	top.add_child(mat_label)
	material_box = OptionButton.new()
	material_box.focus_mode = Control.FOCUS_NONE
	for m in MATERIALS:
		material_box.add_item(m)
	material_box.selected = clampi(craft_idx, 0, MATERIALS.size() - 1)
	material_box.item_selected.connect(_on_craft_selected)
	top.add_child(material_box)

	var items: Array = bridge.inventory()
	var equipped_by_slot := {}
	var bag_list: Array = []
	for item in items:
		if bool(item.get("equipped", false)):
			equipped_by_slot[str(item.get("slot", ""))] = item
		else:
			bag_list.append(item)
	tab_body.add_child(build_hero_card(st, equipped_by_slot))

	# Bag / Stash tabs.
	var stash_list: Array = bridge.stash()
	var bag_size := int(st.get("bag_size", 40))
	var stash_size := int(st.get("stash_size", 40))
	var tabs := HBoxContainer.new()
	tabs.add_theme_constant_override("separation", 6)
	tab_body.add_child(tabs)
	var bag_tab := inv_tab_button("Bag  %d / %d" % [bag_list.size(), bag_size], inv_view == 0)
	bag_tab.disabled = inv_view == 0
	bag_tab.pressed.connect(set_inv_view.bind(0))
	tabs.add_child(bag_tab)
	var stash_tab := inv_tab_button("Stash  %d / %d" % [stash_list.size(), stash_size], inv_view == 1)
	stash_tab.disabled = inv_view == 1
	stash_tab.pressed.connect(set_inv_view.bind(1))
	tabs.add_child(stash_tab)
	var tab_hint := Ui.label("Bag: gear you carry. Stash: long-term storage.", 11, Ui.DIM)
	tab_hint.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	tabs.add_child(tab_hint)

	var list: Array = bag_list if inv_view == 0 else stash_list
	var capacity: int = stash_size if inv_view == 1 else bag_size
	var selected := {}
	var detail_source := inv_view
	if inv_selected_slot != "" and equipped_by_slot.has(inv_selected_slot):
		selected = equipped_by_slot[inv_selected_slot]
		detail_source = 2
	else:
		inv_selected_slot = ""
		if inv_selected_uid != 0:
			for it in list:
				if int(it.get("uid", 0)) == inv_selected_uid:
					selected = it
					break
		if selected.is_empty() and not list.is_empty():
			selected = list[0]
			inv_selected_uid = int(selected.get("uid", 0))
		if selected.is_empty():
			inv_selected_uid = 0

	var content := HBoxContainer.new()
	content.add_theme_constant_override("separation", 12)
	tab_body.add_child(content)
	var grid := GridContainer.new()
	grid.columns = 10
	grid.add_theme_constant_override("h_separation", 4)
	grid.add_theme_constant_override("v_separation", 4)
	grid.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	content.add_child(grid)
	for i in capacity:
		if i < list.size():
			grid.add_child(inv_grid_slot(list[i], inv_view))
		else:
			grid.add_child(inv_grid_slot(null, inv_view))
	content.add_child(build_item_detail(selected, detail_source))


func do_equip(uid: int) -> void:
	inv_selected_uid = 0
	status("equipped" if bridge.equip(uid) else "cannot equip")
	commit()


func do_salvage(uid: int) -> void:
	inv_selected_uid = 0
	status("salvaged for Shards" if bridge.salvage(uid) else "cannot salvage")
	commit()


func do_craft(uid: int) -> void:
	var material: String = MATERIALS[clampi(craft_idx, 0, MATERIALS.size() - 1)]
	var err: String = bridge.craft(uid, material)
	status(("crafted with " + material) if err == "" else ("craft failed: " + err))
	commit()


func do_deposit(uid: int) -> void:
	inv_selected_uid = 0
	status("stored in stash" if bridge.deposit(uid) else "stash is full")
	commit()


func do_withdraw(uid: int) -> void:
	inv_selected_uid = 0
	status("moved to bag" if bridge.withdraw(uid) else "bag is full")
	commit()


func do_stash_equip(uid: int) -> void:
	inv_selected_uid = 0
	if not bridge.withdraw(uid):
		status("bag is full")
	elif bridge.equip(uid):
		status("equipped")
	else:
		status("moved to bag (cannot equip)")
	commit()


func tab_tree() -> void:
	var st: Dictionary = bridge.state()
	var summary := Ui.card(Color(0.36, 0.30, 0.20, 0.9), Ui.BG_CARD, 10.0, 6.0)
	tab_body.add_child(summary)
	var srow := HBoxContainer.new()
	srow.add_theme_constant_override("separation", 8)
	summary.add_child(srow)
	srow.add_child(Ui.glyph("branch_arrow", 18.0, Ui.GOLD))
	srow.add_child(Ui.label("Passive points: %d allocated, %d free of %d earned" % [
		st["tree_allocated"], st["tree_free"], st["tree_points"]
	], 13, Ui.LEAF))
	var hint := Ui.label("Drag to pan  -  wheel to zoom  -  middle click to centre  -  click a lit node to allocate", 12, Ui.MUTED)
	hint.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	hint.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
	srow.add_child(hint)

	tree_view = TreeCanvas.new()
	tree_view.custom_minimum_size = Vector2(0, PANEL_HEIGHT - 118)
	tree_view.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	tree_view.size_flags_vertical = Control.SIZE_EXPAND_FILL
	tab_body.add_child(tree_view)
	tree_view.set_nodes(bridge.tree_nodes())
	tree_view.center_on_start()
	tree_view.node_clicked.connect(do_allocate)


func do_allocate(node_id: String) -> void:
	status(("allocated " + node_id) if bridge.allocate(node_id) else "cannot allocate (no points or not connected)")
	commit()


func tab_skills() -> void:
	var st: Dictionary = bridge.state()
	var skills: Array = bridge.skills()
	var supports: Array = bridge.supports()

	var active_name: String = str(st["skill"])
	for sk in skills:
		if sk["selected"]:
			active_name = str(sk["name"])
	var sup_by_id := {}
	for sup in supports:
		sup_by_id[str(sup["id"])] = sup

	# The current skill and its linked supports.
	var card := Ui.card(Ui.BORDER_HI, Ui.BG_CARD, 10.0, 8.0)
	tab_body.add_child(card)
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 10)
	card.add_child(row)
	var active_id := ""
	for sk in skills:
		if sk["selected"]:
			active_id = str(sk["id"])
	row.add_child(skill_tile(active_id, 30.0, Ui.GOLD, Ui.BORDER_HI))
	var col := VBoxContainer.new()
	col.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	col.add_theme_constant_override("separation", 3)
	row.add_child(col)
	col.add_child(Ui.label("Active skill: %s" % active_name, 14, Ui.GOLD))
	var sup_row := HBoxContainer.new()
	sup_row.add_theme_constant_override("separation", 6)
	col.add_child(sup_row)
	if st["supports"].is_empty():
		sup_row.add_child(Ui.label("No supports linked", 12, Ui.MUTED))
	for sid in st["supports"]:
		var sname: String = str(sup_by_id[sid]["name"]) if sup_by_id.has(sid) else str(sid)
		var chip_art := support_art_name(sname)
		if chip_art != "":
			sup_row.add_child(Ui.chip_art("skills", chip_art, sname, Ui.ICE, Ui.BG_DEEP, 6.0, support_icon_name(sname)))
		else:
			sup_row.add_child(Ui.chip(support_icon_name(sname), sname, Ui.ICE, Ui.BG_DEEP, 6.0))

	section_header("SKILLS FOR YOUR CLASS")
	for sk in skills:
		if not sk["for_class"]:
			continue
		var sname := str(sk["name"])
		var btn := Button.new()
		btn.focus_mode = Control.FOCUS_NONE
		btn.alignment = HORIZONTAL_ALIGNMENT_LEFT
		btn.text = "%s   (dmg %d, cast %d ms, x%.2f)" % [sname, sk["base_damage"], sk["cast_ms"], float(sk["mult"]) / 1000.0]
		btn.icon = skill_art_texture(str(sk["id"]))
		btn.add_theme_color_override("icon_normal_color", Ui.GOLD if sk["selected"] else Ui.GOLD_SOFT)
		btn.add_theme_color_override("icon_disabled_color", Ui.GOLD)
		btn.disabled = sk["selected"]
		btn.pressed.connect(do_pick_skill.bind(str(sk["id"])))
		tab_body.add_child(btn)

	section_header("SUPPORT GEMS  (up to 3; tags must match the skill)")
	for sup in supports:
		var sname := str(sup["name"])
		var on: bool = st["supports"].has(sup["id"])
		var sbtn := Button.new()
		sbtn.focus_mode = Control.FOCUS_NONE
		sbtn.alignment = HORIZONTAL_ALIGNMENT_LEFT
		sbtn.text = "%s  -  %s" % [sname, str(sup["text"])]
		var sup_art := support_art_name(sname)
		if sup_art != "":
			sbtn.icon = Ui.art("skills", sup_art)
		else:
			sbtn.icon = Ui.icon(support_icon_name(sname))
		if on:
			sbtn.add_theme_stylebox_override("normal", Ui.flat(Color(0.20, 0.155, 0.09, 0.98), Ui.GOLD, 5, 10.0, 4.0))
			sbtn.add_theme_color_override("font_color", Ui.GOLD)
			sbtn.add_theme_color_override("icon_normal_color", Ui.GOLD)
		else:
			sbtn.add_theme_color_override("icon_normal_color", Ui.MUTED)
		sbtn.pressed.connect(do_toggle_support.bind(str(sup["id"])))
		tab_body.add_child(sbtn)


func do_pick_skill(skill_id: String) -> void:
	status(("skill set: " + skill_id) if bridge.set_skill(skill_id, []) else ("cannot set " + skill_id))
	commit()


func do_toggle_support(support_id: String) -> void:
	var st: Dictionary = bridge.state()
	var next: Array = Array(st["supports"])
	if next.has(support_id):
		next.erase(support_id)
	elif next.size() >= 3:
		status("a skill holds at most 3 supports")
		return
	else:
		next.append(support_id)
	if bridge.set_skill(st["skill"], next):
		status("supports: " + (", ".join(next) if next.size() > 0 else "none"))
	else:
		status("support rejected: tags do not match or too many")
	commit()


func element_color(element: String) -> Color:
	match element:
		"Fire": return Color(1.0, 0.52, 0.26)
		"Cold": return Color(0.55, 0.80, 1.0)
		"Lightning": return Color(0.96, 0.88, 0.42)
		"Chaos": return Color(0.72, 0.46, 0.92)
	return Color(0.84, 0.80, 0.74)


func dungeon_image(image_name: String) -> Texture2D:
	var path := "res://art/dungeons/%s.png" % image_name
	if ResourceLoader.exists(path):
		return load(path) as Texture2D
	return null


# Desaturated cool-gray painted boss portrait for a locked dungeon card.
# The result is cached per boss art name so redraws stay cheap.
func locked_boss_portrait(art_name: String, px: float) -> Control:
	var path := "res://art/bosses/%s.png" % art_name
	if not ResourceLoader.exists(path):
		return Ui.glyph("padlock", px * 0.72, Color(0.48, 0.46, 0.50))
	if not locked_boss_art_cache.has(art_name):
		var src: Texture2D = Ui.art("bosses", art_name)
		var img: Image = src.get_image()
		img.convert(Image.FORMAT_RGBA8)
		for y in img.get_height():
			for x in img.get_width():
				var c := img.get_pixel(x, y)
				var lum := c.r * 0.30 + c.g * 0.59 + c.b * 0.11
				var v := lum * 0.62
				img.set_pixel(x, y, Color(v * 0.92, v * 0.95, v * 1.06, c.a))
		locked_boss_art_cache[art_name] = ImageTexture.create_from_image(img)
	var t := TextureRect.new()
	t.texture = locked_boss_art_cache[art_name]
	t.custom_minimum_size = Vector2(px, px)
	t.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	t.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	t.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	t.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	t.mouse_filter = Control.MOUSE_FILTER_IGNORE
	return t


# Locked boss tile: grayscale portrait in a gray frame with a padlock badge
# overlapping the bottom-right corner.
func locked_boss_tile(art_name: String, px: float = 62.0) -> Control:
	var holder := Control.new()
	holder.custom_minimum_size = Vector2(px, px)
	holder.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	holder.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var pic := locked_boss_portrait(art_name, px - 8.0)
	var tile := Ui.tile_with(pic, Color(0.36, 0.35, 0.40), Color(0.34, 0.33, 0.38, 0.95), px)
	tile.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	holder.add_child(tile)
	var badge := PanelContainer.new()
	var sb := Ui.flat(Color(0.07, 0.065, 0.08, 0.98), Color(0.66, 0.61, 0.54, 0.95), 10, 2.0, 2.0)
	badge.add_theme_stylebox_override("panel", sb)
	badge.mouse_filter = Control.MOUSE_FILTER_IGNORE
	badge.add_child(Ui.glyph("padlock", 12.0, Color(0.92, 0.84, 0.68)))
	badge.anchor_left = 1.0
	badge.anchor_top = 1.0
	badge.anchor_right = 1.0
	badge.anchor_bottom = 1.0
	badge.offset_left = -23.0
	badge.offset_top = -23.0
	badge.offset_right = -1.0
	badge.offset_bottom = -1.0
	holder.add_child(badge)
	return holder


func tab_maps() -> void:
	if last_result != "":
		var banner := Ui.card(Color(0.65, 0.50, 0.25, 0.9), Color(0.15, 0.12, 0.09, 0.97), 10.0, 8.0)
		tab_body.add_child(banner)
		var brow := HBoxContainer.new()
		brow.add_theme_constant_override("separation", 8)
		banner.add_child(brow)
		brow.add_child(Ui.art_rect("items", "greatsword", 18.0, "sword", Ui.GOLD))
		var bl := Ui.label(last_result, 14, Color(1.0, 0.9, 0.62))
		bl.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		bl.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		brow.add_child(bl)

	section_header("DUNGEONS  (run one to fight its boss; a win gives XP, Shards and maybe the boss unique)")
	for row in bridge.dungeons():
		var unlocked: bool = row["unlocked"]
		var cleared: bool = row["cleared"]
		var el := element_color(str(row["element"]))
		var locked_text := Color(0.50, 0.49, 0.53)
		var rc: PanelContainer
		if unlocked:
			rc = Ui.card(Ui.BORDER, Ui.BG_CARD, 8.0, 6.0)
		else:
			# Cool dark gray card with a steel left edge, so locked rows read as
			# inactive at a glance.
			var lsb := Ui.flat(Color(0.070, 0.068, 0.082, 0.96), Color(0.42, 0.41, 0.46, 0.95), 6, 8.0, 6.0)
			lsb.border_width_left = 4
			rc = PanelContainer.new()
			rc.add_theme_stylebox_override("panel", lsb)
			rc.tooltip_text = "Locked. " + str(row["unlock_text"])
		tab_body.add_child(rc)
		var line := HBoxContainer.new()
		line.add_theme_constant_override("separation", 10)
		rc.add_child(line)

		# Painted boss art (art/bosses). Locked cards get a gray portrait with
		# a padlock badge on the tile.
		var boss_name := boss_art_name(row)
		if unlocked:
			var boss_pic := Ui.art_rect("bosses", boss_name, 56.0, "portal", Ui.EMBER)
			line.add_child(Ui.tile_with(boss_pic, el, el, 60.0))
		else:
			line.add_child(locked_boss_tile(boss_name, 62.0))

		var vcol := VBoxContainer.new()
		vcol.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		vcol.add_theme_constant_override("separation", 1)
		line.add_child(vcol)

		var head := HBoxContainer.new()
		head.add_theme_constant_override("separation", 6)
		vcol.add_child(head)
		var title := "%s%s%s" % [str(row["name"]), "  (side)" if row["side"] else "", "  -  cleared" if cleared else ""]
		head.add_child(Ui.label(title, 14, Ui.GOLD if unlocked else Color(0.78, 0.76, 0.80)))
		if not unlocked:
			var lock_chip := Ui.chip("padlock", "LOCKED", Color(0.92, 0.86, 0.74), Color(0.115, 0.105, 0.13, 0.98))
			lock_chip.add_theme_stylebox_override("panel", Ui.flat(Color(0.115, 0.105, 0.13, 0.98), Color(0.50, 0.47, 0.44, 0.90), 5, 8.0, 3.0))
			head.add_child(lock_chip)
		head.add_child(Ui.chip("", "%s  T%d" % [str(row["element"]), int(row["tier"])], el if unlocked else Color(0.56, 0.54, 0.58), Ui.BG_CARD if unlocked else Color(0.09, 0.085, 0.10, 0.96)))

		if not unlocked:
			# Put the unlock condition in its own bar near the top so players
			# see why the card is locked before the dimmed details.
			var hint := PanelContainer.new()
			hint.add_theme_stylebox_override("panel", Ui.flat(Color(0.105, 0.10, 0.12, 0.97), Color(0.40, 0.38, 0.36, 0.85), 4, 7.0, 3.0))
			vcol.add_child(hint)
			var hrow := HBoxContainer.new()
			hrow.add_theme_constant_override("separation", 6)
			hint.add_child(hrow)
			var hicon := Ui.glyph("padlock", 13.0, Color(0.86, 0.78, 0.62))
			hicon.size_flags_vertical = Control.SIZE_SHRINK_CENTER
			hrow.add_child(hicon)
			var htext := Ui.label(str(row["unlock_text"]), 12, Color(0.90, 0.83, 0.68))
			htext.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
			htext.size_flags_horizontal = Control.SIZE_EXPAND_FILL
			hrow.add_child(htext)

		var lore := Ui.label(str(row["lore"]), 12, Color(0.78, 0.76, 0.74) if unlocked else locked_text)
		lore.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		vcol.add_child(lore)

		var boss := Ui.label("Boss: %s  (life %d, damage %d)" % [str(row["boss_name"]), int(row["boss_life"]), int(row["boss_damage"])], 12, Color(0.90, 0.62, 0.52) if unlocked else locked_text)
		boss.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		vcol.add_child(boss)

		var lines: Array = row["drop_lines"]
		var drop_text := "Boss drop: %s [%s]  -  %d%% chance" % [str(row["drop_name"]), str(row["drop_slot"]), int(row["drop_chance"])]
		if not lines.is_empty():
			drop_text += "  -  " + " | ".join(PackedStringArray(lines))
		var drop := Ui.label(drop_text, 12, Color(1.0, 0.66, 0.38) if unlocked else locked_text)
		drop.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		vcol.add_child(drop)

		var reward := Ui.label("Reward: %d XP, %d Shards" % [int(row["xp"]), int(row["shards"])], 12, Color(0.68, 0.78, 0.86) if unlocked else locked_text)
		vcol.add_child(reward)

		var run := painted_button("Run", "items", "greatsword") if unlocked else Ui.button("Locked", "padlock")
		run.tooltip_text = "Run this dungeon" if unlocked else str(row["unlock_text"])
		run.disabled = not unlocked
		run.pressed.connect(start_dungeon_fight.bind(row))
		line.add_child(run)


func start_dungeon_fight(row: Dictionary) -> void:
	if run_in_progress or arena.active:
		return
	var dungeon_id := str(row.get("id", ""))
	var res: Dictionary = bridge.run_dungeon(dungeon_id)
	if not res.get("ok", false):
		status(str(res.get("error", "no game")))
		return
	pending_run_result = res
	pending_run_row = row
	run_in_progress = true
	status("fighting %s..." % str(row.get("boss_name", "the boss")))
	arena.play(_build_arena_data(row, res))


# Pixel boss sprite (art/sprites) chosen from the painted boss art name.
const BOSS_SPRITE := {
	"fire_demon": "big_demon",
	"skeleton_warrior": "skelet",
	"kraken": "big_zombie",
	"mimic": "chest_mimic",
	"fallen_angel": "angel",
	"slime": "tiny_zombie",
	"death_knight": "masked_orc",
	"werewolf": "wogol",
	"vampire_lord": "necromancer",
	"goblin": "goblin",
	"elder_dragon": "ogre",
	"lich": "necromancer",
}

func boss_sprite_name(row: Dictionary) -> String:
	return str(BOSS_SPRITE.get(boss_art_name(row), "goblin"))


# Gather the art and stats for the visual fight overlay. The hero and boss use
# animated pixel sprite atlases from art/sprites.
func _build_arena_data(row: Dictionary, res: Dictionary) -> Dictionary:
	var st: Dictionary = bridge.state()
	var cls := str(st.get("class", "Ironbound"))
	var hero_color := Color(0.90, 0.70, 0.42)
	match cls:
		"Shade":
			hero_color = Color(0.62, 0.86, 0.66)
		"Emberwright":
			hero_color = Color(1.0, 0.58, 0.34)
	var skill_tex: Texture2D = null
	var skill_art := skill_art_name(str(st.get("skill", "")))
	if skill_art != "":
		skill_tex = Ui.art("skills", skill_art)
	return {
		"dungeon": str(row.get("name", "")),
		"element": str(row.get("element", "")),
		"tier": int(row.get("tier", 1)),
		"hero_name": cls,
		"hero_level": int(st.get("level", 1)),
		"hero_max_life": int(st.get("max_life", 100)),
		"hero_color": hero_color,
		"boss_name": str(row.get("boss_name", "Boss")),
		"boss_max_life": int(row.get("boss_life", 100)),
		"boss_color": element_color(str(row.get("element", ""))),
		"hero_sprite": Ui.sprite(class_sprite_name(cls)),
		"boss_sprite": Ui.sprite(boss_sprite_name(row)),
		"skill_tex": skill_tex,
		"result": res,
	}


func _on_arena_finished() -> void:
	if not run_in_progress:
		return
	run_in_progress = false
	var res: Dictionary = pending_run_result
	var row: Dictionary = pending_run_row
	pending_run_result = {}
	pending_run_row = {}
	_apply_run_result(str(row.get("id", "")), str(row.get("name", "")), res)


func _apply_run_result(dungeon_id: String, dname_hint: String, res: Dictionary) -> void:
	var dname := dname_hint
	if dname == "":
		for row in bridge.dungeons():
			if str(row["id"]) == dungeon_id:
				dname = str(row["name"])
				break
	if res["won"]:
		var parts: Array = []
		var unique_drop: Variant = res["unique_drop"]
		if unique_drop != null:
			parts.append("unique: " + str(unique_drop["name"]))
		else:
			parts.append("no unique")
		if res["bag_full"]:
			parts.append("bag full")
		var bonus_drop: Variant = res["bonus_drop"]
		if bonus_drop != null:
			parts.append("drop: " + str(bonus_drop["name"]) + " [" + str(bonus_drop["rarity"]) + "]")
		var opened: Array = res["unlocked"]
		if res["first_clear"]:
			last_result = "%s WON (first clear) in %.1f s  -  dealt %d, took %d  -  %s%s" % [
				dname, float(res["time_ms"]) / 1000.0, res["damage_dealt"], res["damage_taken"],
				", ".join(PackedStringArray(parts)),
				("  -  opened: " + ", ".join(PackedStringArray(opened))) if not opened.is_empty() else ""
			]
		else:
			last_result = "%s WON in %.1f s  -  dealt %d, took %d  -  %s" % [
				dname, float(res["time_ms"]) / 1000.0, res["damage_dealt"], res["damage_taken"], ", ".join(PackedStringArray(parts))
			]
	else:
		var advice: String = res.get("recap_advice", "try more life, resist or armour")
		last_result = "%s LOST in %.1f s  -  %s" % [dname, float(res["time_ms"]) / 1000.0, advice]
	status("dungeon finished")
	commit()
