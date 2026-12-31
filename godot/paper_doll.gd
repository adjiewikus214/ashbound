extends Control
# Painted-gear paper-doll for the Inventory hero card.
# The figure is built from the equipped item art: weapon and off-hand behind
# and beside the armor, with the helm on top. Empty slots show a faint glyph
# silhouette in the same place. A small idle bob keeps the card alive.

const Ui := preload("res://ui_kit.gd")

var tex_weapon: Texture2D
var tex_helm: Texture2D
var tex_armor: Texture2D
var tex_off: Texture2D
var tint := Color(1.0, 0.76, 0.38)
var _time := 0.0


func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	set_process(true)


func setup(equipped: Dictionary, class_color: Color) -> void:
	tint = class_color
	tex_weapon = equipped.get("Weapon", null)
	tex_helm = equipped.get("Helm", null)
	tex_armor = equipped.get("Armor", null)
	tex_off = equipped.get("Gloves", null)
	if custom_minimum_size == Vector2.ZERO:
		custom_minimum_size = Vector2(150.0, 92.0)
	queue_redraw()


func _process(delta: float) -> void:
	if not is_visible_in_tree():
		return
	_time += delta
	queue_redraw()


func _draw_part(tex: Texture2D, pos: Vector2, px: float, rot: float, mod: Color) -> void:
	if tex == null:
		return
	var side := float(maxi(tex.get_width(), tex.get_height()))
	var s := px / maxf(side, 1.0)
	draw_set_transform(pos, rot, Vector2(s, s))
	draw_texture(tex, -tex.get_size() * 0.5, mod)
	draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)


func _draw_slot(tex: Texture2D, glyph_name: String, pos: Vector2, px: float, rot: float) -> void:
	if tex != null:
		_draw_part(tex, pos, px, rot, Color(1.0, 1.0, 1.0, 1.0))
	else:
		_draw_part(Ui.icon(glyph_name), pos, px * 0.82, rot, Color(0.44, 0.41, 0.45, 0.70))


func _draw() -> void:
	var w := maxf(size.x, 150.0)
	var h := maxf(size.y, 92.0)
	var cx := w * 0.5
	# Dark portrait frame with a class-colored edge.
	var bg := StyleBoxFlat.new()
	bg.bg_color = Color(0.04, 0.035, 0.048, 0.93)
	bg.set_corner_radius_all(6)
	bg.set_border_width_all(1)
	bg.border_color = Color(tint.r, tint.g, tint.b, 0.50)
	draw_style_box(bg, Rect2(0.0, 0.0, w, h))
	# Soft class glow behind the figure.
	draw_circle(Vector2(cx, h * 0.52), 38.0, Color(tint.r, tint.g, tint.b, 0.07))
	draw_circle(Vector2(cx, h * 0.52), 27.0, Color(tint.r, tint.g, tint.b, 0.07))
	var bob := sin(_time * 2.0) * 1.1
	var body := Vector2(cx, h * 0.52 + 1.0 + bob)
	# Floor shadow.
	draw_set_transform(Vector2(cx, h - 6.0 + bob * 0.3), 0.0, Vector2(1.0, 0.22))
	draw_circle(Vector2.ZERO, 31.0, Color(0.0, 0.0, 0.0, 0.55))
	draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)
	# Weapon behind the armor, off-hand in front, helm on top.
	_draw_slot(tex_weapon, "sword", body + Vector2(31.0, -1.0), 60.0, 0.56)
	_draw_slot(tex_armor, "breastplate", body + Vector2(0.0, 5.0), 56.0, 0.0)
	_draw_slot(tex_off, "gauntlet", body + Vector2(-31.0, 1.0), 44.0, -0.14)
	_draw_slot(tex_helm, "helm", body + Vector2(0.0, -22.0), 44.0, 0.0)
