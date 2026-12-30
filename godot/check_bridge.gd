extends SceneTree

func _init() -> void:
	var bridge = ClassDB.instantiate("AshboundBridge")
	print("bridge version: ", bridge.version())
	print("new_game: ", bridge.new_game("Ironbound", 42))
	var st = bridge.state()
	print("state: ", st["class"], " level ", st["level"], " life ", st["max_life"], " dmg ", st["raw_damage"])
	var dungeons: Array = bridge.dungeons()
	var open := 0
	for d in dungeons:
		if d["unlocked"]:
			open += 1
	print("dungeons: ", dungeons.size(), " open at start: ", open)
	print("locked dungeon run: ", bridge.run_dungeon("dun_void_sanctum").get("error", ""))
	var run: Dictionary = bridge.run_dungeon("dun_ashfall_kiln")
	print("ashfall kiln ok: ", run.get("ok", false), " won: ", run.get("won", false), " time: ", run.get("time_ms", 0), "ms")
	var cleared := 0
	for d in bridge.dungeons():
		if d["cleared"]:
			cleared += 1
	print("after run: cleared ", cleared, " inventory ", bridge.inventory().size())
	print("skills: ", bridge.skills().size(), " supports: ", bridge.supports().size(), " nodes: ", bridge.tree_nodes().size())
	quit()
