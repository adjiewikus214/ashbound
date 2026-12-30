extends SceneTree
# Opens the real Ashbound main scene, switches tabs, and saves a screenshot
# of the window for each tab. Run from the godot folder:
#   godot --path godot --script res://_capture_tmp.gd

func _init() -> void:
	var scene: PackedScene = load("res://main.tscn")
	var root_node: Control = scene.instantiate()
	get_root().add_child(root_node)
	await process_frame
	await process_frame
	await _shot("inventory", 0)
	await _shot("skills", 2)
	quit()


func _shot(tag: String, tab: int) -> void:
	var main = get_root().get_child(get_root().get_child_count() - 1)
	main.select_tab(tab)
	await process_frame
	await process_frame
	await process_frame
	var img: Image = get_root().get_texture().get_image()
	var path := "D:/taskbar_exile/.preview/ashbound_%s.png" % tag
	img.save_png(path)
	print("saved ", path, " ", img.get_size())
