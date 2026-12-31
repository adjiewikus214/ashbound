extends Control
# Visual dungeon fight overlay.
# The Rust core already decides the fight. This control replays the result as
# a short scene: a pixel-art hero and boss (0x72 DungeonTileset II, CC0) play
# idle, run and hit frames, move, lose life, show damage numbers and skill
# bursts, then show a banner before the Maps tab returns with the result.

const Ui := preload("res://ui_kit.gd")

signal finished

var active := false
var finished_emitted := false
var t := 0.0
var intro_end := 0.85
var body_end := 3.5
var end_at := 3.65
var finish_at := 5.65
var floor_y := 372.0

var f_reg: Font
var f_semi: Font
var f_bold: Font

var dungeon_name := ""
var element_name := ""
var tier := 1
var hero_name := ""
var hero_level := 1
var hero_max_life := 1.0
var hero_final := 1.0
var hero_life := 1.0
var hero_goal := 1.0
var hero_color := Color(1.0, 0.76, 0.38)
var boss_name := ""
var boss_max_life := 1.0
var boss_final := 0.0
var boss_life := 1.0
var boss_goal := 0.0
var boss_color := Color(1.0, 0.50, 0.22)
var won := false
var time_ms := 0

var tex_bg: Texture2D
var tex_boss: Texture2D
var tex_hero: Texture2D
var tex_skill: Texture2D

var events: Array = []
var strikes: Array = []
var popups: Array = []
var embers: Array = []
var rng := RandomNumberGenerator.new()
var _shake := Vector2.ZERO


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_STOP
	texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	visible = false
	f_reg = Ui.font_weight(400)
	f_semi = Ui.font_weight(600)
	f_bold = Ui.font_weight(700)
	tex_bg = Ui.stone_texture(512, 256, Color(0.060, 0.050, 0.062), 0.55)


func play(data: Dictionary) -> void:
	f_reg = Ui.font_weight(400)
	f_semi = Ui.font_weight(600)
	f_bold = Ui.font_weight(700)
	if tex_bg == null:
		tex_bg = Ui.stone_texture(512, 256, Color(0.060, 0.050, 0.062), 0.55)
	floor_y = size.y - 78.0
	dungeon_name = str(data.get("dungeon", "Dungeon"))
	element_name = str(data.get("element", ""))
	tier = int(data.get("tier", 1))
	hero_name = str(data.get("hero_name", "Hero"))
	hero_level = int(data.get("hero_level", 1))
	hero_max_life = maxf(float(data.get("hero_max_life", 100)), 1.0)
	hero_color = data.get("hero_color", Ui.GOLD)
	boss_name = str(data.get("boss_name", "Boss"))
	boss_max_life = maxf(float(data.get("boss_max_life", 100)), 1.0)
	boss_color = data.get("boss_color", Ui.EMBER)
	tex_hero = data.get("hero_sprite", null)
	tex_boss = data.get("boss_sprite", null)
	tex_skill = data.get("skill_tex", null)

	var res: Dictionary = data.get("result", {})
	won = bool(res.get("won", false))
	time_ms = int(res.get("time_ms", 0))
	var hero_hits := int(res.get("hero_hits", 0))
	var hero_crits := int(res.get("hero_crits", 0))
	var boss_hits := int(res.get("monster_hits", 0))
	var dmg_dealt := maxi(int(res.get("damage_dealt", 0)), 0)
	var dmg_taken := maxi(int(res.get("damage_taken", 0)), 0)

	# The length follows the fight time, kept short for a desktop strip.
	var body_len := clampf(float(time_ms) / 1000.0 * 0.5, 2.2, 3.4)
	body_end = intro_end + body_len
	end_at = body_end + 0.15
	finish_at = end_at + 2.0
	t = 0.0
	active = true
	finished_emitted = false
	visible = true
	strikes.clear()
	popups.clear()

	var shown_hero := clampi(hero_hits, 0, 9)
	if hero_hits > 0 and shown_hero == 0:
		shown_hero = 1
	var shown_boss := clampi(boss_hits, 0, 7)
	if boss_hits > 0 and shown_boss == 0:
		shown_boss = 1

	# Final life values: the hero dies on a loss, the boss dies on a win.
	hero_final = 0.0 if not won else clampf(hero_max_life - float(dmg_taken), 1.0, hero_max_life)
	boss_final = 0.0 if won else clampf(boss_max_life - float(dmg_dealt), 0.0, boss_max_life)
	hero_life = hero_max_life
	boss_life = boss_max_life
	hero_goal = hero_max_life
	boss_goal = boss_max_life

	events.clear()
	var deal_parts := _split(dmg_dealt, shown_hero)
	var boss_hp_parts := _split(int(round(boss_max_life - boss_final)), shown_hero)
	for i in shown_hero:
		var et := 0.0
		if won:
			et = lerpf(intro_end + 0.10, body_end, float(i + 1) / float(shown_hero))
		else:
			et = lerpf(intro_end + 0.10, body_end - 0.18, float(i + 1) / float(shown_hero + 1))
		var crit := i < mini(hero_crits, shown_hero)
		events.append({"t": et, "side": "hero", "dmg": deal_parts[i], "hp": boss_hp_parts[i], "crit": crit, "fired": false})

	var take_parts := _split(dmg_taken, shown_boss)
	var hero_hp_parts := _split(int(round(hero_max_life - hero_final)), shown_boss)
	for i in shown_boss:
		var et := 0.0
		if won:
			et = lerpf(intro_end + 0.35, body_end - 0.25, float(i + 1) / float(shown_boss + 1))
		else:
			et = lerpf(intro_end + 0.25, body_end, float(i + 1) / float(shown_boss))
		events.append({"t": et, "side": "boss", "dmg": take_parts[i], "hp": hero_hp_parts[i], "crit": false, "fired": false})
	events.sort_custom(func(a, b): return float(a["t"]) < float(b["t"]))

	rng.seed = 177
	embers.clear()
	for i in 40:
		var ex := rng.randf_range(0.0, 1100.0)
		var ey := rng.randf_range(40.0, 460.0)
		var ec: Color = boss_color if rng.randf() < 0.65 else hero_color
		embers.append({
			"x": ex, "y": ey,
			"vx": rng.randf_range(-9.0, 9.0),
			"vy": rng.randf_range(10.0, 30.0),
			"r": rng.randf_range(1.0, 2.6),
			"ph": rng.randf_range(0.0, TAU),
			"c": ec,
		})
	queue_redraw()


func _split(total: int, n: int) -> Array:
	var out: Array = []
	if n <= 0:
		return out
	total = maxi(total, 0)
	var base := floori(float(total) / float(n))
	var rem := total - base * n
	for i in n:
		out.append(base + (1 if i < rem else 0))
	return out


func _process(delta: float) -> void:
	if not active:
		return
	t += delta
	for ev in events:
		if not bool(ev["fired"]) and t >= float(ev["t"]):
			ev["fired"] = true
			_trigger(ev)
	for i in range(popups.size() - 1, -1, -1):
		if t - float(popups[i]["t"]) > float(popups[i]["life"]):
			popups.remove_at(i)
	for i in range(strikes.size() - 1, -1, -1):
		if t - float(strikes[i]["t"]) > 0.55:
			strikes.remove_at(i)
	if t >= body_end:
		hero_goal = hero_final
		boss_goal = boss_final
	var k := 1.0 - exp(-10.0 * delta)
	hero_life = lerpf(hero_life, hero_goal, k)
	boss_life = lerpf(boss_life, boss_goal, k)
	if absf(hero_life - hero_goal) < 0.05:
		hero_life = hero_goal
	if absf(boss_life - boss_goal) < 0.05:
		boss_life = boss_goal
	for em in embers:
		em["y"] = float(em["y"]) - float(em["vy"]) * delta
		em["x"] = float(em["x"]) + float(em["vx"]) * delta + sin(t * 1.3 + float(em["ph"])) * 8.0 * delta
		if float(em["y"]) < 40.0:
			em["y"] = size.y + 20.0
		if float(em["x"]) < 0.0:
			em["x"] = 1100.0
		elif float(em["x"]) > 1100.0:
			em["x"] = 0.0
	if t >= finish_at:
		finish_now()
		return
	queue_redraw()


func _trigger(ev: Dictionary) -> void:
	var side := str(ev["side"])
	var dmg := int(ev["dmg"])
	var crit := bool(ev["crit"])
	var pos: Vector2
	var col: Color
	if side == "hero":
		boss_goal = maxf(boss_goal - float(ev["hp"]), 0.0)
		pos = Vector2(808.0, floor_y - 115.0)
		col = hero_color
	else:
		hero_goal = maxf(hero_goal - float(ev["hp"]), 0.0)
		pos = Vector2(280.0, floor_y - 105.0)
		col = boss_color
	strikes.append({"pos": pos, "t": t, "color": col, "crit": crit, "side": side})
	var jx := rng.randf_range(-26.0, 26.0)
	var jy := rng.randf_range(-10.0, 8.0)
	var txt := str(dmg)
	var pcol := Color(1.0, 0.90, 0.66) if side == "hero" else Color(1.0, 0.48, 0.42)
	if crit:
		txt = "CRIT " + str(dmg)
		pcol = Color(1.0, 0.78, 0.28)
	popups.append({
		"pos": pos + Vector2(jx, jy - 24.0),
		"text": txt, "color": pcol, "t": t, "life": 0.95, "crit": crit,
	})


func finish_now() -> void:
	var was_emitted := finished_emitted
	active = false
	visible = false
	if not was_emitted:
		finished_emitted = true
		emit_signal("finished")


func _gui_input(event: InputEvent) -> void:
	if not active:
		return
	if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
		accept_event()
		finish_now()


func _lunge(side: String) -> float:
	var off := 0.0
	for ev in events:
		if str(ev["side"]) != side:
			continue
		var dt := t - float(ev["t"])
		if dt >= -0.26 and dt <= 0.22:
			var p := 0.0
			if dt <= 0.0:
				p = 1.0 - pow(1.0 - (dt + 0.26) / 0.26, 2.0)
			else:
				p = 1.0 - dt / 0.22
			off = maxf(off, clampf(p, 0.0, 1.0))
	return off


func _flash(target: String) -> float:
	var hit_side := "boss" if target == "hero" else "hero"
	var f := 0.0
	for ev in events:
		if str(ev["side"]) != hit_side:
			continue
		var dt := t - float(ev["t"])
		if dt >= 0.0 and dt <= 0.22:
			f = maxf(f, 1.0 - dt / 0.22)
	return f


func _sprite_scale(tex: Texture2D) -> float:
	if tex == null:
		return 5.0
	var fw := float(tex.get_width()) / 9.0
	var fh := float(tex.get_height())
	if fw >= 24.0:
		return 4.0
	if fh >= 20.0:
		return 5.0
	return 7.0


func _anim_frame(side: String) -> int:
	# Atlas columns: idle 0-3, run 4-7, hit 8.
	var target := "hero" if side == "hero" else "boss"
	if _flash(target) > 0.0:
		return 8
	if _lunge(side) > 0.02:
		return 4 + (int(t * 16.0) % 4)
	return int(t * 5.0) % 4


func _draw_sprite(tex: Texture2D, col: int, center: Vector2, colf: Color) -> void:
	if tex == null:
		return
	var fw := float(tex.get_width()) / 9.0
	var fh := float(tex.get_height())
	var sc := _sprite_scale(tex)
	var w := fw * sc
	var h := fh * sc
	var src := Rect2(float(clampi(col, 0, 8)) * fw, 0.0, fw, fh)
	var dest := Rect2(center.x - w * 0.5, center.y - h * 0.5, w, h)
	draw_texture_rect_region(tex, dest, src, colf)


func _draw() -> void:
	if not active:
		return
	# Background: stone walls, lit floor, dark top and bottom edges.
	draw_texture_rect(tex_bg, Rect2(Vector2.ZERO, size), true, Color(0.72, 0.68, 0.74, 1.0))
	draw_rect(Rect2(0.0, 0.0, size.x, 68.0), Color(0.0, 0.0, 0.0, 0.55))
	draw_rect(Rect2(0.0, 68.0, size.x, floor_y - 68.0), Color(0.04, 0.025, 0.03, 0.26))
	draw_rect(Rect2(0.0, floor_y - 2.0, size.x, size.y - floor_y + 2.0), Color(0.0, 0.0, 0.0, 0.52))
	draw_set_transform(Vector2(size.x * 0.5, floor_y + 20.0), 0.0, Vector2(1.0, 0.22))
	draw_circle(Vector2.ZERO, 430.0, Color(boss_color.r, boss_color.g, boss_color.b, 0.075))
	draw_circle(Vector2.ZERO, 270.0, Color(hero_color.r, hero_color.g, hero_color.b, 0.055))
	draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)
	draw_line(Vector2(0.0, floor_y), Vector2(size.x, floor_y), Color(0.55, 0.42, 0.28, 0.35), 2.0)
	draw_line(Vector2(0.0, floor_y + 3.0), Vector2(size.x, floor_y + 3.0), Color(0.0, 0.0, 0.0, 0.45), 3.0)
	# Dark pillars at the edges.
	for px in [76.0, size.x - 76.0]:
		draw_rect(Rect2(px - 26.0, 78.0, 52.0, floor_y - 78.0), Color(0.03, 0.025, 0.03, 0.5))
		draw_rect(Rect2(px - 32.0, 70.0, 64.0, 10.0), Color(0.25, 0.20, 0.14, 0.45))
		draw_rect(Rect2(px - 32.0, floor_y - 8.0, 64.0, 8.0), Color(0.25, 0.20, 0.14, 0.4))
	# Drifting embers.
	for em in embers:
		var ea := 0.35 + 0.35 * sin(t * 1.8 + float(em["ph"]))
		if ea > 0.0:
			var ec: Color = em["c"]
			draw_circle(Vector2(float(em["x"]), float(em["y"])), float(em["r"]), Color(ec.r, ec.g, ec.b, clampf(ea, 0.0, 0.85)))

	# Screen shake from recent hits.
	_shake = Vector2.ZERO
	for ev in events:
		var sdt := t - float(ev["t"])
		if sdt >= 0.0 and sdt <= 0.22:
			var amp := (1.0 - sdt / 0.22) * 5.0
			_shake = Vector2(sin(t * 110.0) * amp, cos(t * 97.0) * amp * 0.6)

	draw_set_transform(_shake, 0.0, Vector2.ONE)
	_draw_boss()
	_draw_hero()
	_draw_strikes()
	_draw_popups()
	draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)
	_draw_header()
	if t < intro_end + 0.35:
		_draw_intro()
	if t >= end_at:
		_draw_result()


func _draw_hero() -> void:
	var lunge := _lunge("hero")
	var bob := sin(t * 2.2) * 2.0
	var hit := _flash("hero")
	var alpha := 1.0
	var extra_y := 0.0
	if not won and t > end_at:
		var dt := minf(t - end_at, 1.2)
		alpha = clampf(1.0 - dt * 0.75, 0.25, 1.0)
		extra_y = dt * 26.0
	var h := 140.0
	if tex_hero != null:
		h = float(tex_hero.get_height()) * _sprite_scale(tex_hero)
	var center := Vector2(280.0 + lunge * 56.0, floor_y + 2.0 - h * 0.5 + bob + extra_y)
	var tint := Color(1.0, 1.0 - 0.42 * hit, 1.0 - 0.42 * hit, alpha)
	draw_circle(center + Vector2(0.0, 6.0), 72.0, Color(hero_color.r, hero_color.g, hero_color.b, 0.055 * alpha))
	draw_circle(center + Vector2(0.0, 6.0), 50.0, Color(hero_color.r, hero_color.g, hero_color.b, 0.075 * alpha))
	var sw := 30.0
	if tex_hero != null:
		sw = clampf((float(tex_hero.get_width()) / 9.0) * _sprite_scale(tex_hero) * 0.38, 26.0, 44.0)
	draw_set_transform(_shake + Vector2(center.x, floor_y + 3.0 - lunge * 8.0), 0.0, Vector2(1.0, 0.24))
	draw_circle(Vector2.ZERO, sw, Color(0.0, 0.0, 0.0, 0.55))
	draw_set_transform(_shake, 0.0, Vector2.ONE)
	_draw_sprite(tex_hero, _anim_frame("hero"), center, tint)


func _draw_boss() -> void:
	var lunge := _lunge("boss")
	var bob := sin(t * 1.6 + 1.0) * 3.0
	var hit := _flash("boss")
	var alpha := 1.0
	var extra_y := 0.0
	var scale_mul := 1.0
	if won and t > end_at:
		var dt := minf(t - end_at, 1.2)
		alpha = clampf(1.0 - dt * 0.8, 0.22, 1.0)
		extra_y = dt * 22.0
		scale_mul = clampf(1.0 - dt * 0.12, 0.82, 1.0)
	var h := 144.0
	if tex_boss != null:
		h = float(tex_boss.get_height()) * _sprite_scale(tex_boss)
	var center := Vector2(808.0 - lunge * 58.0, floor_y + 2.0 - h * 0.5 + bob + extra_y)
	var tint := Color(1.0, 1.0 - 0.42 * hit, 1.0 - 0.42 * hit, alpha)
	draw_circle(center + Vector2(0.0, 10.0), 104.0, Color(boss_color.r, boss_color.g, boss_color.b, 0.05 * alpha))
	draw_circle(center + Vector2(0.0, 10.0), 78.0, Color(boss_color.r, boss_color.g, boss_color.b, 0.07 * alpha))
	draw_circle(center + Vector2(0.0, 10.0), 52.0, Color(boss_color.r, boss_color.g, boss_color.b, 0.09 * alpha))
	var sw := 30.0
	if tex_boss != null:
		sw = clampf((float(tex_boss.get_width()) / 9.0) * _sprite_scale(tex_boss) * 0.38, 26.0, 52.0)
	draw_set_transform(_shake + Vector2(center.x, floor_y + 4.0 - lunge * 8.0), 0.0, Vector2(1.0, 0.25))
	draw_circle(Vector2.ZERO, sw, Color(0.0, 0.0, 0.0, 0.55))
	draw_set_transform(_shake, 0.0, Vector2.ONE)
	_draw_sprite(tex_boss, _anim_frame("boss"), center, tint)


func _draw_strikes() -> void:
	for st in strikes:
		var p := (t - float(st["t"])) / 0.48
		if p < 0.0 or p > 1.0:
			continue
		var a := 1.0 - p
		var pos: Vector2 = st["pos"]
		var col: Color = st["color"]
		draw_circle(pos, 18.0 + 46.0 * p, Color(col.r, col.g, col.b, 0.16 * a))
		var rad := 20.0 + 58.0 * p
		draw_arc(pos, rad, 0.0, TAU, 32, Color(col.r, col.g, col.b, 0.75 * a), 3.0, true)
		if bool(st["crit"]):
			draw_arc(pos, rad + 7.0, 0.0, TAU, 32, Color(1.0, 0.86, 0.45, 0.8 * a), 2.0, true)
		for k in 4:
			var ang := 0.5 * PI * k + p * 1.2
			var d1 := 14.0 + 26.0 * p
			var d2 := 34.0 + 52.0 * p
			draw_line(pos + Vector2(cos(ang), sin(ang)) * d1, pos + Vector2(cos(ang), sin(ang)) * d2, Color(1.0, 0.95, 0.85, 0.55 * a), 2.0, true)
		if tex_skill != null and str(st["side"]) == "hero":
			var s := 34.0 + 34.0 * p
			draw_set_transform(_shake + pos, -0.15 + p * 0.35, Vector2(s / 128.0, s / 128.0))
			draw_texture(tex_skill, Vector2(-64.0, -64.0), Color(1.0, 1.0, 1.0, a))
			draw_set_transform(_shake, 0.0, Vector2.ONE)


func _draw_popups() -> void:
	for pu in popups:
		var age := t - float(pu["t"])
		var life := float(pu["life"])
		if age < 0.0 or age > life:
			continue
		var p := age / life
		var a := clampf(1.0 - p * p, 0.0, 1.0)
		var pos: Vector2 = pu["pos"] + Vector2(0.0, -40.0 * (1.0 - pow(1.0 - p, 2.0)) - p * 8.0)
		var crit := bool(pu["crit"])
		var size_f := 23 if crit else 18
		var col: Color = pu["color"]
		col.a = a
		var font: Font = f_bold if crit else f_semi
		var w := 220.0
		draw_string(font, pos + Vector2(-w * 0.5 + 2.0, 2.0), str(pu["text"]), HORIZONTAL_ALIGNMENT_CENTER, w, size_f, Color(0.0, 0.0, 0.0, 0.75 * a))
		draw_string(font, pos + Vector2(-w * 0.5, 0.0), str(pu["text"]), HORIZONTAL_ALIGNMENT_CENTER, w, size_f, col)


func _draw_bar(rect: Rect2, ratio: float, fill: Color, text: String) -> void:
	var bg := StyleBoxFlat.new()
	bg.bg_color = Color(0.03, 0.028, 0.036, 0.95)
	bg.set_corner_radius_all(4)
	bg.set_border_width_all(1)
	bg.border_color = Color(0.36, 0.28, 0.18, 0.95)
	draw_style_box(bg, rect)
	var w := (rect.size.x - 4.0) * clampf(ratio, 0.0, 1.0)
	if w > 0.5:
		var fw := maxf(w, 4.0)
		var fg := StyleBoxFlat.new()
		fg.bg_color = fill
		fg.set_corner_radius_all(3)
		draw_style_box(fg, Rect2(rect.position + Vector2(2.0, 2.0), Vector2(fw, rect.size.y - 4.0)))
		var gl := StyleBoxFlat.new()
		gl.bg_color = Color(1.0, 1.0, 1.0, 0.16)
		gl.corner_radius_top_left = 2
		gl.corner_radius_top_right = 2
		draw_style_box(gl, Rect2(rect.position + Vector2(3.0, 3.0), Vector2(maxf(fw - 2.0, 1.0), maxf((rect.size.y - 4.0) * 0.36, 2.0))))
	var ty := rect.position.y + rect.size.y - 4.0
	draw_string(f_semi, Vector2(rect.position.x + 1.0, ty + 1.0), text, HORIZONTAL_ALIGNMENT_CENTER, rect.size.x, 10, Color(0.0, 0.0, 0.0, 0.85))
	draw_string(f_semi, Vector2(rect.position.x, ty), text, HORIZONTAL_ALIGNMENT_CENTER, rect.size.x, 10, Color(1.0, 1.0, 1.0, 0.95))


func _draw_header() -> void:
	_draw_bar(Rect2(34.0, 36.0, 310.0, 16.0), hero_life / hero_max_life, Color(0.78, 0.16, 0.16), "%d / %d" % [int(round(hero_life)), int(round(hero_max_life))])
	_draw_bar(Rect2(756.0, 36.0, 310.0, 16.0), boss_life / boss_max_life, boss_color.darkened(0.05), "%d / %d" % [int(round(boss_life)), int(round(boss_max_life))])
	draw_string(f_bold, Vector2(34.0, 27.0), "%s  Lv %d" % [hero_name.to_upper(), hero_level], HORIZONTAL_ALIGNMENT_LEFT, -1, 15, Color(0.97, 0.93, 0.86))
	draw_string(f_bold, Vector2(756.0, 27.0), boss_name.to_upper(), HORIZONTAL_ALIGNMENT_RIGHT, 310.0, 15, boss_color.lightened(0.35))
	draw_string(f_bold, Vector2(360.0, 23.0), dungeon_name.to_upper(), HORIZONTAL_ALIGNMENT_CENTER, 380.0, 13, Ui.GOLD_SOFT)
	draw_string(f_reg, Vector2(360.0, 41.0), "%s  -  %s T%d" % [boss_name, element_name, tier], HORIZONTAL_ALIGNMENT_CENTER, 380.0, 11, Color(0.76, 0.72, 0.69))
	draw_line(Vector2(28.0, 78.0), Vector2(size.x - 28.0, 78.0), Color(0.45, 0.34, 0.20, 0.45), 1.0)


func _draw_intro() -> void:
	var p := clampf(t / 0.35, 0.0, 1.0)
	draw_rect(Rect2(Vector2.ZERO, size), Color(0.0, 0.0, 0.0, (1.0 - p) * 0.85))
	if t < intro_end + 0.25:
		var a := 1.0
		if t > intro_end - 0.25:
			a = clampf((intro_end + 0.25 - t) / 0.5, 0.0, 1.0)
		var mid := (78.0 + floor_y) * 0.5
		var top := mid - 52.0
		draw_rect(Rect2(0.0, top, size.x, 104.0), Color(0.02, 0.015, 0.02, 0.72 * a))
		draw_line(Vector2(170.0, top + 2.0), Vector2(size.x - 170.0, top + 2.0), Color(0.78, 0.60, 0.32, 0.55 * a), 1.0)
		draw_line(Vector2(170.0, top + 102.0), Vector2(size.x - 170.0, top + 102.0), Color(0.78, 0.60, 0.32, 0.55 * a), 1.0)
		draw_string(f_bold, Vector2(0.0, top + 53.0), dungeon_name.to_upper(), HORIZONTAL_ALIGNMENT_CENTER, size.x, 30, Color(1.0, 0.82, 0.48, a))
		draw_string(f_semi, Vector2(0.0, top + 83.0), "%s  -  %s T%d" % [boss_name.to_upper(), element_name.to_upper(), tier], HORIZONTAL_ALIGNMENT_CENTER, size.x, 14, Color(0.90, 0.82, 0.72, a))


func _draw_result() -> void:
	var dt := t - end_at
	var a := clampf(dt / 0.25, 0.0, 1.0)
	var mid := (78.0 + floor_y) * 0.5
	var top := mid - 58.0
	draw_rect(Rect2(0.0, top, size.x, 116.0), Color(0.015, 0.01, 0.015, 0.74 * a))
	draw_line(Vector2(170.0, top + 2.0), Vector2(size.x - 170.0, top + 2.0), Color(0.78, 0.60, 0.32, 0.60 * a), 1.5)
	draw_line(Vector2(170.0, top + 114.0), Vector2(size.x - 170.0, top + 114.0), Color(0.78, 0.60, 0.32, 0.60 * a), 1.5)
	if won:
		draw_string(f_bold, Vector2(2.0, top + 62.0), "VICTORY", HORIZONTAL_ALIGNMENT_CENTER, size.x, 48, Color(0.0, 0.0, 0.0, 0.8 * a))
		draw_string(f_bold, Vector2(0.0, top + 60.0), "VICTORY", HORIZONTAL_ALIGNMENT_CENTER, size.x, 48, Color(1.0, 0.82, 0.42, a))
		draw_string(f_semi, Vector2(0.0, top + 94.0), "%s falls in %.1f s" % [boss_name, float(time_ms) / 1000.0], HORIZONTAL_ALIGNMENT_CENTER, size.x, 15, Color(0.94, 0.88, 0.78, a))
	else:
		draw_string(f_bold, Vector2(2.0, top + 62.0), "DEFEATED", HORIZONTAL_ALIGNMENT_CENTER, size.x, 48, Color(0.0, 0.0, 0.0, 0.8 * a))
		draw_string(f_bold, Vector2(0.0, top + 60.0), "DEFEATED", HORIZONTAL_ALIGNMENT_CENTER, size.x, 48, Color(0.92, 0.28, 0.24, a))
		draw_string(f_semi, Vector2(0.0, top + 94.0), "Struck down by %s in %.1f s" % [boss_name, float(time_ms) / 1000.0], HORIZONTAL_ALIGNMENT_CENTER, size.x, 15, Color(0.94, 0.88, 0.78, a))
	if dt > 0.4:
		var pulse := 0.55 + 0.3 * sin(t * 5.0)
		draw_string(f_reg, Vector2(0.0, size.y - 22.0), "CLICK TO CONTINUE", HORIZONTAL_ALIGNMENT_CENTER, size.x, 11, Color(0.78, 0.74, 0.70, pulse))
