extends Control
# A small animated pixel-sprite view for UI cards. The texture is a nine-frame
# atlas (idle 0-3, run 4-7, hit 8); it shows the chosen frames on a loop with
# crisp pixels.

var texture: Texture2D
var pixel_scale := 3.0
var frames: Array = [0, 1, 2, 3]
var fps := 5.0
var _time := 0.0
var _frame_idx := 0


func _ready() -> void:
	texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	mouse_filter = Control.MOUSE_FILTER_IGNORE


func setup(tex: Texture2D, scale_f: float = 3.0, frame_list: Array = [0, 1, 2, 3], rate: float = 5.0) -> void:
	texture = tex
	pixel_scale = scale_f
	frames = frame_list
	fps = rate
	_frame_idx = 0
	_time = 0.0
	if tex != null:
		var fw := float(tex.get_width()) / 9.0
		var fh := float(tex.get_height())
		custom_minimum_size = Vector2(fw * pixel_scale, fh * pixel_scale)
		size = custom_minimum_size
	queue_redraw()


func _process(delta: float) -> void:
	if texture == null:
		return
	_time += delta
	var next := int(_time * fps) % maxi(frames.size(), 1)
	if next != _frame_idx:
		_frame_idx = next
		queue_redraw()


func _draw() -> void:
	if texture == null:
		return
	var fw := float(texture.get_width()) / 9.0
	var fh := float(texture.get_height())
	var col: int = int(frames[_frame_idx % frames.size()])
	var src := Rect2(float(col) * fw, 0.0, fw, fh)
	var w := fw * pixel_scale
	var h := fh * pixel_scale
	var dest := Rect2((size.x - w) * 0.5, (size.y - h) * 0.5, w, h)
	draw_texture_rect_region(texture, dest, src)
