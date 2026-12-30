extends Control

# Drawn passive tree canvas. Draws path lines between linked nodes and a disc
# per node. The class start sits at the origin. Drag with the mouse to pan,
# use the wheel to zoom, hover for the tooltip, click to allocate.
# All data comes from bridge.tree_nodes(): x, y, links, kind, state flags.

signal node_clicked(node_id: String)

const Ui := preload("res://ui_kit.gd")

const BG := Color(0.035, 0.03, 0.04, 1.0)
const RING_LINE := Color(0.22, 0.18, 0.14, 0.55)
const LINK_IDLE := Color(0.30, 0.27, 0.26, 0.9)
const LINK_OPEN := Color(0.62, 0.50, 0.30, 0.95)
const LINK_ON := Color(1.0, 0.76, 0.38, 1.0)
const C_NORMAL := Color(0.52, 0.48, 0.44)
const C_KEYSTONE := Color(1.0, 0.66, 0.28)
const C_START := Color(0.95, 0.82, 0.52)
const C_ALLOC := Color(1.0, 0.76, 0.38)
const C_OPEN := Color(0.70, 0.88, 0.66)
const C_FOREIGN := Color(0.30, 0.28, 0.30)
const C_TEXT := Color(0.91, 0.88, 0.84)

var nodes: Array = []
var by_id := {}
var pan := Vector2.ZERO
var zoom := 0.55
var dragging := false
var drag_moved := 0.0
var hover_id := ""
var _need_center := true


func _ready() -> void:
	clip_contents = true
	mouse_filter = Control.MOUSE_FILTER_STOP
	focus_mode = Control.FOCUS_ALL
	texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR


func set_nodes(list: Array) -> void:
	nodes = list
	by_id.clear()
	for n in nodes:
		by_id[str(n["id"])] = n
	_need_center = true
	queue_redraw()


# Frame the class sector: centre on the owned nodes and pick a zoom that
# fits them in the canvas. The class start sits on the inner ring edge.
func center_on_start() -> void:
	var lo := Vector2(1e9, 1e9)
	var hi := Vector2(-1e9, -1e9)
	var any := false
	for n in nodes:
		if not n["for_class"]:
			continue
		var p := Vector2(float(n["x"]), float(n["y"]))
		lo = Vector2(minf(lo.x, p.x), minf(lo.y, p.y))
		hi = Vector2(maxf(hi.x, p.x), maxf(hi.y, p.y))
		any = true
	if not any:
		pan = Vector2.ZERO
		zoom = 0.4
		queue_redraw()
		return
	var center := (lo + hi) * 0.5
	var span := hi - lo
	pan = -center
	if size.x > 10.0 and size.y > 10.0:
		zoom = clampf(minf(size.x / maxf(span.x, 1.0), size.y / maxf(span.y, 1.0)) * 0.92, 0.16, 1.2)
	else:
		zoom = 0.28
	queue_redraw()


func world_to_screen(p: Vector2) -> Vector2:
	return size * 0.5 + (p + pan) * zoom


func screen_to_world(p: Vector2) -> Vector2:
	return (p - size * 0.5) / zoom - pan


func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseButton:
		var mb := event as InputEventMouseButton
		if mb.button_index == MOUSE_BUTTON_WHEEL_UP and mb.pressed:
			zoom_at(mb.position, 1.12)
			accept_event()
		elif mb.button_index == MOUSE_BUTTON_WHEEL_DOWN and mb.pressed:
			zoom_at(mb.position, 1.0 / 1.12)
			accept_event()
		elif mb.button_index == MOUSE_BUTTON_LEFT:
			if mb.pressed:
				dragging = true
				drag_moved = 0.0
			else:
				if dragging and drag_moved < 6.0:
					var id := pick(mb.position)
					if id != "":
						node_clicked.emit(id)
				dragging = false
			accept_event()
		elif mb.button_index == MOUSE_BUTTON_MIDDLE and mb.pressed:
			center_on_start()
			accept_event()
	elif event is InputEventMouseMotion:
		var mm := event as InputEventMouseMotion
		if dragging:
			pan += mm.relative / zoom
			drag_moved += mm.relative.length()
			queue_redraw()
		else:
			var id := pick(mm.position)
			if id != hover_id:
				hover_id = id
				queue_redraw()


func zoom_at(screen_pos: Vector2, factor: float) -> void:
	var before := screen_to_world(screen_pos)
	zoom = clampf(zoom * factor, 0.16, 2.2)
	var after := screen_to_world(screen_pos)
	pan += after - before
	queue_redraw()


func pick(screen_pos: Vector2) -> String:
	var best := ""
	var best_d := 1e9
	for n in nodes:
		var wp := Vector2(float(n["x"]), float(n["y"]))
		var sp := world_to_screen(wp)
		var r := _radius(str(n["kind"]), n["start"]) * zoom + 4.0
		var d := sp.distance_to(screen_pos)
		if d <= maxf(r, 9.0) and d < best_d:
			best_d = d
			best = str(n["id"])
	return best


func _radius(kind: String, start: bool) -> float:
	if start:
		return 15.0
	if kind == "keystone":
		return 13.0
	if kind == "ascendancy":
		return 9.0
	return 6.0


func _draw() -> void:
	if _need_center and size.x > 10.0 and size.y > 10.0:
		_need_center = false
		center_on_start()
	draw_rect(Rect2(Vector2.ZERO, size), BG)
	# Faint range rings around the origin.
	for rr in [300.0, 480.0, 660.0]:
		draw_arc(world_to_screen(Vector2.ZERO), rr * zoom, 0.0, TAU, 96, RING_LINE, 1.0, true)

	# Links first, each pair once.
	for n in nodes:
		if not n["for_class"]:
			continue
		var a := Vector2(float(n["x"]), float(n["y"]))
		var sa := world_to_screen(a)
		for other in n["links"]:
			if str(other) < str(n["id"]):
				continue
			var o = by_id.get(str(other))
			if o == null:
				continue
			var b := Vector2(float(o["x"]), float(o["y"]))
			var sb := world_to_screen(b)
			var col := LINK_IDLE
			if n["allocated"] and o["allocated"]:
				col = LINK_ON
			elif (n["allocatable"] or n["allocated"]) and (o["allocatable"] or o["allocated"]):
				col = LINK_OPEN
			var w := 1.6 if col != LINK_IDLE else 1.0
			draw_line(sa, sb, col, w, true)

	# Nodes.
	var font := Ui.font()
	for n in nodes:
		var wp := Vector2(float(n["x"]), float(n["y"]))
		var sp := world_to_screen(wp)
		if sp.x < -30.0 or sp.y < -30.0 or sp.x > size.x + 30.0 or sp.y > size.y + 30.0:
			continue
		var kind := str(n["kind"])
		var start: bool = n["start"]
		var r := _radius(kind, start) * zoom
		r = maxf(r, 2.5)
		var owned: bool = n["for_class"]
		var col := C_NORMAL
		if not owned:
			col = C_FOREIGN
		elif n["allocated"]:
			col = C_ALLOC
		elif n["allocatable"]:
			col = C_OPEN
		elif kind == "keystone":
			col = C_KEYSTONE
		elif kind == "ascendancy":
			col = Color(0.62, 0.52, 0.86)
		if start:
			col = C_START if owned else C_FOREIGN
		# Outer ring: gold when allocated, faint ring otherwise.
		if owned:
			draw_arc(sp, r + 2.5, 0.0, TAU, 20, Color(0, 0, 0, 0.75), 3.0, true)
			if n["allocated"]:
				draw_arc(sp, r + 2.5, 0.0, TAU, 24, Color(1.0, 0.82, 0.45, 0.95), 2.0, true)
			elif n["allocatable"]:
				draw_arc(sp, r + 2.5, 0.0, TAU, 24, Color(0.70, 0.88, 0.66, 0.8), 1.5, true)
		draw_circle(sp, r, col)
		if kind == "keystone" and owned:
			draw_arc(sp, r * 0.55, 0.0, TAU, 16, Color(1, 0.95, 0.85, 0.85), 1.5, true)
		if start and owned:
			draw_arc(sp, r * 0.6, 0.0, TAU, 16, BG, 2.0, true)
		if str(n["id"]) == hover_id:
			draw_arc(sp, r + 5.0, 0.0, TAU, 28, Color(1, 1, 1, 0.9), 2.0, true)

	# Hover tooltip.
	if hover_id != "" and by_id.has(hover_id):
		_draw_tooltip(by_id[hover_id], font)


func _draw_tooltip(n: Dictionary, font: Font) -> void:
	var lines: Array = []
	lines.append(str(n["name"]))
	if n["kind"] == "keystone":
		lines.append("Keystone")
	elif n["kind"] == "ascendancy":
		lines.append("Ascendancy")
	elif n["start"]:
		lines.append("Class start")
	if str(n["text"]) != "":
		lines.append(str(n["text"]))
	for l in n["lines"]:
		lines.append("  " + str(l))
	if n["allocated"]:
		lines.append("Allocated")
	elif not n["for_class"]:
		lines.append("Other class")
	elif n["allocatable"]:
		lines.append("Click to allocate")
	else:
		lines.append("Locked until you reach a linked node")

	var fs := 12
	var w := 0.0
	var line_h := font.get_height(fs) + 2.0
	for l in lines:
		w = maxf(w, font.get_string_size(str(l), HORIZONTAL_ALIGNMENT_LEFT, -1, fs).x)
	w += 18.0
	var h := line_h * lines.size() + 12.0
	var wp := Vector2(float(n["x"]), float(n["y"]))
	var sp := world_to_screen(wp)
	var pos := sp + Vector2(16.0, -h - 10.0)
	pos.x = clampf(pos.x, 6.0, maxf(6.0, size.x - w - 6.0))
	pos.y = clampf(pos.y, 6.0, maxf(6.0, size.y - h - 6.0))
	draw_rect(Rect2(pos, Vector2(w, h)), Color(0.07, 0.06, 0.075, 0.97))
	draw_rect(Rect2(pos, Vector2(w, h)), Ui.GOLD_SOFT, false, 1.5)
	for i in lines.size():
		var col := C_TEXT
		var text := str(lines[i])
		if i == 0:
			col = Ui.GOLD
		elif text.begins_with("  "):
			col = Color(0.76, 0.86, 0.98)
		elif text == "Allocated":
			col = C_ALLOC
		elif text == "Click to allocate":
			col = C_OPEN
		elif text == "Other class" or text == "Locked until you reach a linked node":
			col = Ui.DIM
		draw_string(font, pos + Vector2(9.0, 8.0 + line_h * (i + 1)), text, HORIZONTAL_ALIGNMENT_LEFT, -1, fs, col)
