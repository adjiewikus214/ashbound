extends SceneTree
func _init() -> void:
	var main = load("res://main.gd").new()
	var names: Array = [["Ash Pick", "Weapon"], ["Iron Maul", "Weapon"], ["Ember Blade", "Weapon"], ["Slag Hammer", "Weapon"], ["Cinder Greatsword", "Weapon"], ["Night Knife", "Weapon"], ["Glass Dagger", "Weapon"], ["Ember Bow", "Weapon"], ["Rune Staff", "Weapon"], ["Void Rod", "Weapon"], ["Ash Hood", "Helm"], ["Iron Casque", "Helm"], ["Cinder Crown", "Helm"], ["Night Veil", "Helm"], ["Rune Hood", "Helm"], ["Void Mask", "Helm"], ["Ash Tunic", "Armor"], ["Iron Plate", "Armor"], ["Ember Vest", "Armor"], ["Night Coat", "Armor"], ["Rune Robe", "Armor"], ["Void Carapace", "Armor"], ["Ash Wraps", "Gloves"], ["Iron Gauntlets", "Gloves"], ["Ember Grips", "Gloves"], ["Night Hands", "Gloves"], ["Rune Cuffs", "Gloves"], ["Void Talons", "Gloves"], ["Ash Treads", "Boots"], ["Iron Greaves", "Boots"], ["Ember Steps", "Boots"], ["Night Soles", "Boots"], ["Rune Path", "Boots"], ["Void Stride", "Boots"], ["Ash Band", "Ring"], ["Ember Loop", "Ring"], ["Cinder Seal", "Ring"], ["Night Signet", "Ring"], ["Rune Circle", "Ring"], ["Void Ring", "Ring"], ["Crown of Cinders", "Helm"], ["Iron Oath", "Armor"], ["Shade Step", "Boots"], ["Ember Grip", "Gloves"], ["Rune Loop", "Ring"], ["Void Seal", "Ring"], ["The First Pick", "Weapon"], ["Cinder Edge", "Weapon"], ["Night Needle", "Weapon"], ["Glass Thorn", "Weapon"], ["Rune Root", "Weapon"], ["Void Branch", "Weapon"], ["Hood of Quiet Ash", "Helm"], ["Storm Coat", "Armor"], ["Deep Tread", "Boots"], ["Cinder Fingers", "Gloves"], ["Leech Band", "Ring"], ["Gilded Ash Ring", "Ring"], ["Mending Plate", "Armor"], ["Last Light", "Weapon"], ["Tyrant's Cinder Grip", "Gloves"], ["The Warden's Noose", "Ring"], ["Chain of the Drowned", "Ring"], ["Mirror Edge", "Weapon"], ["The Bell Clapper", "Weapon"], ["Root of Decay", "Ring"], ["Oathbreaker's Blade", "Weapon"], ["Cinder Antler", "Helm"], ["Veil of Rimewater", "Helm"], ["Slag Heart", "Armor"], ["Storm Scales", "Armor"], ["Drowned Litany", "Ring"], ["Colossus Bulwark", "Armor"], ["Crown of Panes", "Helm"], ["Archon Circlet", "Ring"], ["Mantle of the Choir", "Armor"], ["Crypt Keeper's Hammer", "Weapon"], ["Small Face", "Ring"], ["Ringer's Belt", "Gloves"], ["Foundry Bellows", "Gloves"], ["Cantor's Rings", "Ring"], ["Barrow King's Sword", "Weapon"], ["Ark Amulet", "Ring"], ["Garden Shears", "Weapon"], ["Crownless Ring", "Ring"], ["Hood of Quiet", "Helm"]]
	var missing: Array = []
	var counts := {}
	for it in names:
		var key: String = main.item_art_name(it[0], it[1])
		if key == "":
			missing.append(it)
			continue
		var parts: PackedStringArray = key.split("/")
		if not ResourceLoader.exists("res://art/%s/%s.png" % [parts[0], parts[1]]):
			missing.append(it + ["missing file: " + key])
		counts[key] = int(counts.get(key, 0)) + 1
	print("items=", names.size(), " unmapped=", missing.size())
	for m in missing:
		print("  ", m)
	for k in counts:
		print("  ", k, " -> ", counts[k])
	quit()
