extends RefCounted
# Ashbound UI kit: palette, original procedural textures, icon loader and
# styled control builders for the strip window and the panel.
#
# Icons: https://game-icons.net (CC BY 3.0). The SVG files in art/icons/
# keep their original shapes. The black background square is removed when
# an icon is loaded, and the white glyph is tinted with modulate.
# See CREDITS.md for the authors.
# Textures: made at runtime with FastNoiseLite, so they are original to
# this project and need no image files.
# Font: Cinzel (SIL Open Font License 1.1) from fonts/Cinzel.ttf.
# See CREDITS.md.

const BG := Color(0.075, 0.065, 0.078, 0.985)
const BG_CARD := Color(0.115, 0.10, 0.12, 0.96)
const BG_DEEP := Color(0.035, 0.03, 0.04, 0.94)
const GOLD := Color(1.0, 0.76, 0.38)
const GOLD_SOFT := Color(0.86, 0.68, 0.42)
const EMBER := Color(1.0, 0.50, 0.22)
const TEXT := Color(0.91, 0.88, 0.84)
const MUTED := Color(0.64, 0.61, 0.64)
const DIM := Color(0.44, 0.42, 0.44)
const LIFE := Color(0.80, 0.17, 0.17)
const XP := Color(0.93, 0.68, 0.24)
const LEAF := Color(0.60, 0.84, 0.58)
const ICE := Color(0.55, 0.80, 1.0)
const BORDER := Color(0.38, 0.29, 0.19, 0.95)
const BORDER_HI := Color(0.85, 0.62, 0.30, 0.95)

static var _icons := {}
static var _textures := {}
static var _font: Font


# The dark-fantasy font for all UI text. It is a variable font, so the
# weight axis is set per use (see font_weight).
static func font() -> Font:
	if _font == null:
		_font = load("res://fonts/Cinzel.ttf") as Font
	return _font


# A copy of the font at one weight (400 regular, 600 bold, 700 title).
static func font_weight(weight: int) -> Font:
	var base := font()
	if base == null:
		return null
	var fv := FontVariation.new()
	fv.base_font = base
	var ts := TextServerManager.get_primary_interface()
	fv.variation_opentype = {ts.name_to_tag("wght"): weight}
	return fv


# A small filled bar (life, XP). The value is 0..1. A "Text" Label child
# sits on top of the fill and shows the number.
class Meter extends Control:
	var ratio := 0.0
	var fill := Color(1, 1, 1)

	func _draw() -> void:
		var bg := StyleBoxFlat.new()
		bg.bg_color = Color(0.03, 0.028, 0.036, 0.95)
		bg.set_corner_radius_all(4)
		bg.set_border_width_all(1)
		bg.border_color = Color(0.34, 0.26, 0.18, 0.95)
		draw_style_box(bg, Rect2(Vector2.ZERO, size))
		var w := (size.x - 4.0) * clampf(ratio, 0.0, 1.0)
		if w > 0.5:
			var fw := maxf(w, 4.0)
			var fg := StyleBoxFlat.new()
			fg.bg_color = fill
			fg.set_corner_radius_all(3)
			draw_style_box(fg, Rect2(Vector2(2.0, 2.0), Vector2(fw, size.y - 4.0)))
			# A soft top gloss makes the filled part read as a lit bar.
			var gloss := StyleBoxFlat.new()
			gloss.bg_color = Color(1, 1, 1, 0.16)
			gloss.corner_radius_top_left = 2
			gloss.corner_radius_top_right = 2
			draw_style_box(gloss, Rect2(Vector2(3.0, 3.0), Vector2(maxf(fw - 2.0, 1.0), maxf((size.y - 4.0) * 0.36, 2.0))))


# --- textures ----------------------------------------------------------------

static func stone_texture(w: int, h: int, base: Color, ember: float) -> Texture2D:
	var key := "%dx%d %s %s" % [w, h, base.to_html(), ember]
	if _textures.has(key):
		return _textures[key]
	var noise := FastNoiseLite.new()
	noise.noise_type = FastNoiseLite.TYPE_SIMPLEX_SMOOTH
	noise.seed = 7
	noise.frequency = 0.045
	noise.fractal_octaves = 4
	var img := Image.create_empty(w, h, false, Image.FORMAT_RGBA8)
	for y in h:
		for x in w:
			var n := noise.get_noise_2d(float(x), float(y)) * 0.5 + 0.5
			var v := 0.65 + n * 0.65
			var c := Color(base.r * v, base.g * v, base.b * v, 1.0)
			if ember > 0.0:
				var warm := pow(n, 5.0) * ember
				c = Color(minf(c.r + warm, 1.0), minf(c.g + warm * 0.45, 1.0), minf(c.b + warm * 0.2, 1.0), 1.0)
			img.set_pixel(x, y, c)
	var tex := ImageTexture.create_from_image(img)
	_textures[key] = tex
	return tex


# Put a tiled texture behind the content of a PanelContainer.
static func add_bg_texture(p: PanelContainer, tex: Texture2D, tint: Color = Color(1, 1, 1, 0.6)) -> void:
	var t := TextureRect.new()
	t.texture = tex
	t.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	t.stretch_mode = TextureRect.STRETCH_TILE
	t.modulate = tint
	t.mouse_filter = Control.MOUSE_FILTER_IGNORE
	p.add_child(t)
	p.move_child(t, 0)


# --- icons -------------------------------------------------------------------

# Load one icon from art/icons. The icons are 64 px PNG files, imported by
# Godot, so they are packed into exported builds like every other texture.
static func icon(icon_name: String) -> Texture2D:
	if _icons.has(icon_name):
		return _icons[icon_name]
	var path := "res://art/icons/%s.png" % icon_name
	var tex: Texture2D = null
	if ResourceLoader.exists(path):
		tex = load(path) as Texture2D
	_icons[icon_name] = tex
	return tex


# Load a painted art file from art/<folder> (for example art/skills). These
# are 128 px PNG files from ParkEusung (CC0). The key includes the folder,
# so a full icon name and a short glyph name can share the same cache.
static func art(folder: String, art_name: String) -> Texture2D:
	var key := "%s/%s" % [folder, art_name]
	if _icons.has(key):
		return _icons[key]
	var path := "res://art/%s/%s.png" % [folder, art_name]
	var tex: Texture2D = null
	if ResourceLoader.exists(path):
		tex = load(path) as Texture2D
	else:
		tex = icon("sword")
	_icons[key] = tex
	return tex


# Load a pixel sprite atlas from art/sprites. Each atlas has nine frames in
# one row: idle 0-3, run 0-3, hit 0. Returns null if the file is missing.
static func sprite(sprite_name: String) -> Texture2D:
	var key := "sprite/%s" % sprite_name
	if _icons.has(key):
		return _icons[key]
	var path := "res://art/sprites/%s.png" % sprite_name
	var tex: Texture2D = null
	if ResourceLoader.exists(path):
		tex = load(path) as Texture2D
	_icons[key] = tex
	return tex


# A painted art image that keeps its aspect ratio, never catches the mouse,
# and falls back to the plain glyph icon if the file is missing.
static func art_rect(folder: String, art_name: String, px: float, fallback: String, color: Color) -> TextureRect:
	var path := "res://art/%s/%s.png" % [folder, art_name]
	if not ResourceLoader.exists(path):
		return glyph(fallback, px, color)
	var t := TextureRect.new()
	t.texture = art(folder, art_name)
	t.custom_minimum_size = Vector2(px, px)
	t.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	t.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	t.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	t.mouse_filter = Control.MOUSE_FILTER_IGNORE
	return t


# A tinted icon that keeps its aspect ratio and never catches the mouse.
static func glyph(icon_name: String, px: float, color: Color) -> TextureRect:
	var t := TextureRect.new()
	t.texture = icon(icon_name)
	t.custom_minimum_size = Vector2(px, px)
	t.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	t.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	t.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	t.modulate = color
	t.mouse_filter = Control.MOUSE_FILTER_IGNORE
	return t


# A glyph inside a small dark framed tile, so it matches painted icon tiles.
static func framed_glyph(icon_name: String, color: Color, px: float = 16.0) -> PanelContainer:
	var box := PanelContainer.new()
	box.custom_minimum_size = Vector2(px, px)
	box.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	box.mouse_filter = Control.MOUSE_FILTER_IGNORE
	box.add_theme_stylebox_override("panel", flat(Color(0.075, 0.06, 0.05, 0.98), Color(0.46, 0.37, 0.25, 0.95), 2, 1.0, 1.0))
	box.add_child(glyph(icon_name, px - 2.0, color))
	return box


# --- styles and small builders -----------------------------------------------

static func flat(bg: Color, border: Color = Color(0, 0, 0, 0), radius: int = 6, margin_h: float = 8.0, margin_v: float = 4.0) -> StyleBoxFlat:
	var sb := StyleBoxFlat.new()
	sb.bg_color = bg
	if border.a > 0.0:
		sb.border_color = border
		sb.set_border_width_all(1)
	sb.set_corner_radius_all(radius)
	sb.content_margin_left = margin_h
	sb.content_margin_right = margin_h
	sb.content_margin_top = margin_v
	sb.content_margin_bottom = margin_v
	return sb


static func make_theme() -> Theme:
	var th := Theme.new()
	var f := font()
	if f != null:
		th.default_font = f
		th.set_font("font", "Button", f)
		th.set_font("font", "OptionButton", f)
		th.set_font("font", "PopupMenu", f)
	th.default_font_size = 14
	th.set_color("font_color", "Label", TEXT)

	var normal := flat(Color(0.14, 0.115, 0.115, 0.96), BORDER, 5, 10.0, 4.0)
	var hover := flat(Color(0.22, 0.17, 0.14, 0.98), BORDER_HI, 5, 10.0, 4.0)
	var pressed := flat(Color(0.09, 0.075, 0.08, 0.98), GOLD, 5, 10.0, 4.0)
	var disabled := flat(Color(0.09, 0.08, 0.09, 0.80), Color(0.24, 0.20, 0.17, 0.8), 5, 10.0, 4.0)

	for type in ["Button", "OptionButton"]:
		th.set_stylebox("normal", type, normal)
		th.set_stylebox("hover", type, hover)
		th.set_stylebox("pressed", type, pressed)
		th.set_stylebox("disabled", type, disabled)
		th.set_stylebox("focus", type, StyleBoxEmpty.new())
		th.set_color("font_color", type, TEXT)
		th.set_color("font_hover_color", type, Color(1.0, 0.95, 0.86))
		th.set_color("font_pressed_color", type, GOLD)
		th.set_color("font_disabled_color", type, MUTED)
		th.set_color("icon_normal_color", type, GOLD_SOFT)
		th.set_color("icon_hover_color", type, Color(1.0, 0.95, 0.86))
		th.set_color("icon_pressed_color", type, GOLD)
		th.set_color("icon_disabled_color", type, DIM)
		th.set_constant("icon_max_width", type, 20)
		th.set_constant("h_separation", type, 6)

	th.set_stylebox("panel", "PopupMenu", flat(Color(0.10, 0.085, 0.10, 0.99), BORDER, 4, 6.0, 6.0))
	th.set_color("font_color", "PopupMenu", TEXT)
	th.set_color("font_hover_color", "PopupMenu", GOLD)
	th.set_stylebox("hover", "PopupMenu", flat(Color(0.22, 0.17, 0.14, 0.98), Color(0, 0, 0, 0), 3, 4.0, 3.0))
	return th


static func label(text: String, size: int = 14, color: Color = TEXT) -> Label:
	var l := Label.new()
	l.text = text
	l.add_theme_font_size_override("font_size", size)
	l.add_theme_color_override("font_color", color)
	return l


static func button(text: String, icon_name: String = "") -> Button:
	var b := Button.new()
	b.text = text
	if icon_name != "":
		b.icon = icon(icon_name)
	b.focus_mode = Control.FOCUS_NONE
	b.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	return b


# A rounded dark chip with an icon and a short text.
static func chip(icon_name: String, text: String, color: Color, bg: Color = BG_CARD, pad_h: float = 8.0, framed: bool = false) -> PanelContainer:
	var p := PanelContainer.new()
	p.add_theme_stylebox_override("panel", flat(bg, Color(0.30, 0.26, 0.22, 0.85), 5, pad_h, 3.0))
	p.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 5)
	p.add_child(row)
	if icon_name != "":
		if framed:
			row.add_child(framed_glyph(icon_name, color))
		else:
			row.add_child(glyph(icon_name, 16.0, color))
	row.add_child(label(text, 13, color))
	return p


# The same chip, but with a painted art image from art/<folder>. The image
# keeps its own colors; the text uses the given color. If the file is
# missing, the plain glyph is used instead.
static func chip_art(folder: String, art_name: String, text: String, color: Color, bg: Color = BG_CARD, pad_h: float = 8.0, fallback: String = "") -> PanelContainer:
	var p := PanelContainer.new()
	p.add_theme_stylebox_override("panel", flat(bg, Color(0.30, 0.26, 0.22, 0.85), 5, pad_h, 3.0))
	p.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	var row := HBoxContainer.new()
	row.add_theme_constant_override("separation", 5)
	p.add_child(row)
	if ResourceLoader.exists("res://art/%s/%s.png" % [folder, art_name]):
		var t := art_rect(folder, art_name, 16.0, fallback, color)
		t.custom_minimum_size = Vector2(16.0, 16.0)
		row.add_child(t)
	elif fallback != "":
		row.add_child(glyph(fallback, 16.0, color))
	row.add_child(label(text, 13, color))
	return p


# A rounded card used for every list row.
static func card(border: Color = BORDER, bg: Color = BG_CARD, pad_h: float = 10.0, pad_v: float = 6.0) -> PanelContainer:
	var p := PanelContainer.new()
	p.add_theme_stylebox_override("panel", flat(bg, border, 6, pad_h, pad_v))
	return p


# A square icon tile with a colored frame (item slot, skill, map tier).
static func tile(icon_name: String, px: float, color: Color, border: Color = BORDER, tile_size: float = 44.0) -> PanelContainer:
	return tile_with(glyph(icon_name, px, color), color, border, tile_size)


# A square tile around an image that is already built (a painted art image).
static func tile_with(child: Control, _color: Color, border: Color = BORDER, tile_size: float = 44.0) -> PanelContainer:
	var p := PanelContainer.new()
	p.custom_minimum_size = Vector2(tile_size, tile_size)
	p.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	var sb := flat(Color(0.045, 0.04, 0.052, 0.96), border, 6, 4.0, 4.0)
	sb.set_border_width_all(2)
	p.add_theme_stylebox_override("panel", sb)
	child.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	child.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	p.add_child(child)
	return p


# A bar with centered text on top. Update ratio and the "Text" child later.
static func meter(ratio: float, fill: Color, w: float, h: float, text: String = "") -> Meter:
	var m := Meter.new()
	m.custom_minimum_size = Vector2(w, h)
	m.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	m.mouse_filter = Control.MOUSE_FILTER_IGNORE
	m.ratio = ratio
	m.fill = fill
	var l := Label.new()
	l.name = "Text"
	l.text = text
	l.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	l.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	l.add_theme_font_size_override("font_size", 11)
	l.add_theme_color_override("font_color", Color(1, 1, 1, 0.96))
	l.add_theme_color_override("font_outline_color", Color(0, 0, 0, 0.85))
	l.add_theme_constant_override("outline_size", 3)
	l.mouse_filter = Control.MOUSE_FILTER_IGNORE
	m.add_child(l)
	l.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	return m
