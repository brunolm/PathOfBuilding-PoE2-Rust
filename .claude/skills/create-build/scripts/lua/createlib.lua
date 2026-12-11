-- Helpers for authoring a multi-loadout PoB build inside the headless Lua app
-- (crates/pob-oracle eval example). Load with:  local L = dofile(__args.lib)
-- Every function works on the global `build` created by L.start().

local M = { }

local ROLL = 0.5

function M.start(className, ascendancyName, level)
	newBuild()
	local spec = build.spec
	local tree = spec.tree
	local classId = tree.classNameMap[className] or error("unknown class " .. tostring(className))
	spec:SelectClass(classId)
	if ascendancyName then
		local asc = tree.ascendNameMap[ascendancyName] or error("unknown ascendancy " .. ascendancyName)
		spec:SelectAscendClass(asc.ascendClassId)
	end
	M.setLevel(level or 1)
	return spec
end

function M.setLevel(level)
	build.characterLevelAutoMode = false
	build.characterLevel = level
	build.configTab:BuildModList()
end

-- Renames the default sets to `title` (first stage) or copies the active loadout into a new
-- one named `title` (later stages), then activates it. Spec, item set, skill set and config set
-- share the title so the app lists them as one loadout.
function M.stage(title)
	local tree, items, skills, config = build.treeTab, build.itemsTab, build.skillsTab, build.configTab
	if not M.started then
		M.started = true
		tree.specList[tree.activeSpec].title = title
		items.itemSets[items.activeItemSetId].title = title
		skills.skillSets[skills.activeSkillSetId].title = title
		config.configSets[config.activeConfigSetId].title = title
		return
	end
	local spec = tree:CopyTree(tree.activeSpec, title)
	local itemSet = items:CopyItemSet(items.activeItemSetId, title)
	local skillSet = skills:CopySkillSet(skills.activeSkillSetId, title)
	local configSet = config:CopyConfigSet(config.activeConfigSetId, title)
	build:SetActiveLoadout({ specId = spec.id, itemSetId = itemSet.id, skillSetId = skillSet.id, configSetId = configSet.id })
end

-- Config inputs, e.g. { resistancePenalty = -20, conditionEnemyPoisoned = true }.
function M.config(inputs)
	for k, v in pairs(inputs) do build.configTab.input[k] = v end
	build.configTab:BuildModList()
end

-- Campaign reward toggles. Fixed rewards default to ON in PoB, so a leveling stage must turn
-- off the ones from later acts; choice rewards default to "None" and need a pick.
-- `choices` maps quest Info (e.g. "Venom Draught", "Tribal Medicine") to the option text.
function M.questsThrough(act, choices)
	choices = choices or { }
	for _, quest in ipairs(data.questRewards) do
		if quest.useConfig ~= false then
			local key = "quest" .. quest.Description .. quest.Area .. quest.Info
			if quest.Stat then
				build.configTab.input[key] = quest.Act <= act
			elseif quest.Options then
				build.configTab.input[key] = quest.Act <= act and choices[quest.Info] or "None"
			end
		end
	end
	build.configTab:BuildModList()
end

function M.refresh()
	build.spec:BuildAllDependsAndPaths()
	build.calcsTab:BuildOutput()
	return build.calcsTab.mainOutput
end

function M.nodeByName(name, ascendancy)
	for _, node in pairs(build.spec.nodes) do
		if node.dn == name and (ascendancy == nil or node.ascendancyName == ascendancy) then return node end
	end
	error("no node named " .. name)
end

-- Allocates the named nodes (and the shortest path to each), in order.
function M.allocNames(names, ascendancy)
	for _, name in ipairs(names) do
		M.refresh()
		local node = M.nodeByName(name, ascendancy)
		if not node.alloc then build.spec:AllocNode(node) end
	end
	return M.refresh()
end

function M.allocIds(ids)
	for _, id in ipairs(ids) do
		M.refresh()
		local node = build.spec.nodes[id] or error("no node " .. tostring(id))
		if not node.alloc then build.spec:AllocNode(node) end
	end
	return M.refresh()
end

function M.pointsUsed()
	local used, asc = build.spec:CountAllocNodes()
	return used, asc
end

-- Sets every allocated attribute node to the attribute with the largest unmet requirement.
function M.fixAttributes()
	local spec = build.spec
	local ids = { }
	for id in pairs(spec.allocNodes) do
		if spec.tree.nodes[id] and spec.tree.nodes[id].isAttribute then table.insert(ids, id) end
	end
	table.sort(ids)
	for _, id in ipairs(ids) do spec:SwitchAttributeNode(id, 1) end
	local o = M.refresh()
	local names = { "Str", "Dex", "Int" }
	local have = { o.Str - 5 * #ids, o.Dex, o.Int }
	for _, id in ipairs(ids) do
		local pick, best = 2, -math.huge
		for i, a in ipairs(names) do
			local deficit = (o["Req" .. a] or 0) - have[i]
			if deficit > best then pick, best = i, deficit end
		end
		have[pick] = have[pick] + 5
		spec:SwitchAttributeNode(id, pick)
	end
	return M.refresh()
end

local function resistDeficit(o)
	local d = 0
	for _, r in ipairs({ "Fire", "Cold", "Lightning" }) do d = d + math.max(0, 75 - (o[r .. "Resist"] or 0)) end
	return d + 0.25 * math.max(0, 75 - (o.ChaosResist or 0))
end

local function attributeDeficit(o)
	local d = 0
	for _, a in ipairs({ "Str", "Dex", "Int" }) do d = d + math.max(0, (o["Req" .. a] or 0) - (o[a] or 0)) end
	return d
end

-- Relative DPS gain + relative EHP gain + bonuses for closing resistance and attribute gaps.
-- `w` = { dps = 1, ehp = 1, res = 0.04, attr = 0.02 }; raise `ehp` for tankier trees.
local function score(o, b, w)
	local dps = (o.CombinedDPS or 0) / math.max(1, b.CombinedDPS or 0) - 1
	local ehp = (o.TotalEHP or 0) / math.max(1, b.TotalEHP or 0) - 1
	return w.dps * dps + w.ehp * ehp + w.res * (resistDeficit(b) - resistDeficit(o)) + w.attr * (attributeDeficit(b) - attributeDeficit(o))
end

local attributeChoices = { }
local function attributeChoice(id, pick)
	local key = id .. ":" .. pick
	if not attributeChoices[key] then
		local choice = copyTableSafe(build.spec.tree.nodes[id], true, true)
		build.spec:ReplaceNode(choice, choice.options[pick])
		build.spec.tree:ProcessStats(choice)
		attributeChoices[key] = choice
	end
	return attributeChoices[key]
end

local function neediestAttribute(o)
	local pick, best = 2, -math.huge
	for i, a in ipairs({ "Str", "Dex", "Int" }) do
		local deficit = (o["Req" .. a] or 0) - (o[a] or 0)
		if deficit > best then pick, best = i, deficit end
	end
	return pick
end

local function pathSet(node, base)
	local set, n = { }, 0
	for _, p in ipairs(node.path or { }) do
		if not p.alloc then
			set[p.isAttribute and attributeChoice(p.id, neediestAttribute(base)) or p] = true
			n = n + 1
		end
	end
	return set, n
end

function M.isTreeNode(node)
	return not node.ascendancyName and (node.type == "Normal" or node.type == "Notable" or node.type == "Keystone")
end

function M.isAscendancyNode(name)
	return function(node) return node.ascendancyName == name and (node.type == "Normal" or node.type == "Notable") end
end

-- Spends `budget` points one path at a time, taking the best score per point among paths of at
-- most `maxPath` nodes that pass `filter`. Slow: every candidate path is a full calculation.
function M.greedy(filter, budget, maxPath, w, log)
	w = w or { dps = 1, ehp = 1, res = 0.04, attr = 0.02 }
	local spent = 0
	while spent < budget do
		local base = M.refresh()
		local calcFunc = build.calcsTab:GetMiscCalculator()
		local best, bestScore, bestCost
		for _, node in pairs(build.spec.nodes) do
			if not node.alloc and node.path and filter(node) then
				local set, cost = pathSet(node, base)
				if cost > 0 and cost <= math.min(maxPath, budget - spent) then
					local s = score(calcFunc({ addNodes = set }), base, w) / cost
					if not best or s > bestScore then best, bestScore, bestCost = node, s, cost end
				end
			end
		end
		if not best then break end
		build.spec:AllocNode(best)
		spent = spent + bestCost
		local o = M.fixAttributes()
		if log then
			table.insert(log, string.format("%3d +%d %-32s %.4f/pt DPS %.0f EHP %.0f res %d/%d/%d/%d", spent, bestCost, best.dn or tostring(best.id), bestScore, o.CombinedDPS or 0, o.TotalEHP or 0, o.FireResist or 0, o.ColdResist or 0, o.LightningResist or 0, o.ChaosResist or 0))
		end
	end
	return spent
end

-- Items -------------------------------------------------------------------------------------

local function weightFor(mod, tags)
	for i, key in ipairs(mod.weightKey or { }) do
		if tags[key] then return mod.weightVal[i] end
	end
	return 0
end

function M.base(name)
	for _, b in pairs(data.itemBases) do
		if b.name == name and not b.hidden then return b end
	end
	error("no base " .. name)
end

-- Best tier at or below maxLevel for each mod group the base can roll, keyed "Prefix:Group".
function M.modGroups(base, maxLevel)
	local best = { }
	for _, mod in pairs(data.itemMods.Item) do
		if (mod.type == "Prefix" or mod.type == "Suffix") and (mod.level or 0) <= maxLevel and weightFor(mod, base.tags) > 0 then
			local key = mod.type .. ":" .. mod.group
			if not best[key] or mod.level > best[key].level then best[key] = mod end
		end
	end
	return best
end

-- Replaces each "(a-b)" range with the value at `pos` (0 = worst, 1 = best).
function M.roll(text, pos)
	return (text:gsub("%((%-?[%d%.]+)%-(%-?[%d%.]+)%)", function(a, b)
		local v = tonumber(a) + (tonumber(b) - tonumber(a)) * pos
		return a:find("%.") and string.format("%.1f", v) or tostring(math.floor(v + 0.0001))
	end))
end

-- Raw item text for a rare (or magic, with <= 1 prefix and 1 suffix) built from mod groups.
-- `opts` = { ilvl = 65, roll = 0.5, rarity = "RARE", tierDrop = { ["Suffix:Strength"] = 1 },
--            quality = 20, catalyst = "Adaptive", catalystQuality = 20 }
-- tierDrop lowers a group by N tiers below the best available, for unlucky rolls.
-- Catalyst quality only scales lines carrying {tags:...}, so those lines get their mod tags.
function M.item(title, baseName, picks, opts)
	opts = opts or { }
	local ilvl, pos, rarity = opts.ilvl or 65, opts.roll or ROLL, opts.rarity or "RARE"
	local base = M.base(baseName)
	local groups = M.modGroups(base, ilvl)
	-- Magic items have no separate name line: PoB reads the base from the single name line.
	local text = rarity == "MAGIC" and { "Rarity: MAGIC", baseName } or { "Rarity: " .. rarity, title, baseName }
	table.insert(text, "Item Level: " .. ilvl)
	if opts.quality then table.insert(text, "Quality: " .. opts.quality) end
	if opts.catalyst then
		table.insert(text, "Catalyst: " .. opts.catalyst)
		table.insert(text, "CatalystQuality: " .. (opts.catalystQuality or 20))
	end
	local implicits = { }
	local cap = rarity == "MAGIC" and { Prefix = 1, Suffix = 1 } or { Prefix = 3, Suffix = 3 }
	for line in (base.implicit or ""):gmatch("[^\n]+") do
		if not line:find("{variant") then table.insert(implicits, M.roll(line, pos)) end
		local delta, kind = line:match("([+-]%d) (%a+) Modifiers? allowed")
		if delta and cap[kind] then cap[kind] = cap[kind] + tonumber(delta) end
	end
	table.insert(text, "Implicits: " .. #implicits)
	for _, l in ipairs(implicits) do table.insert(text, l) end
	local counts = { Prefix = 0, Suffix = 0 }
	for _, key in ipairs(picks) do
		local mod = groups[key] or error(baseName .. " cannot roll " .. key .. " at ilvl " .. ilvl)
		if opts.tierDrop and opts.tierDrop[key] then mod = M.lowerTier(base, mod, opts.tierDrop[key]) end
		counts[mod.type] = counts[mod.type] + 1
		local tags = (opts.catalyst and mod.modTags and #mod.modTags > 0) and ("{tags:" .. table.concat(mod.modTags, ",") .. "}") or ""
		for _, line in ipairs(mod) do table.insert(text, tags .. M.roll(line, pos)) end
	end
	assert(counts.Prefix <= cap.Prefix and counts.Suffix <= cap.Suffix, baseName .. " has too many affixes for " .. rarity)
	return table.concat(text, "\n")
end

function M.lowerTier(base, mod, steps)
	local tiers = { }
	for _, m in pairs(data.itemMods.Item) do
		if m.group == mod.group and m.type == mod.type and (m.level or 0) <= mod.level and weightFor(m, base.tags) > 0 then table.insert(tiers, m) end
	end
	table.sort(tiers, function(a, b) return a.level > b.level end)
	return tiers[math.min(#tiers, steps + 1)]
end

-- Equips raw item text (rare, magic, or a unique copied from data/uniques) into a slot
-- ("Weapon 1", "Weapon 2", "Helmet", "Body Armour", "Gloves", "Boots", "Amulet", "Ring 1",
-- "Ring 2", "Belt", "Flask 1", "Flask 2", "Charm 1"...).
function M.equip(slot, text)
	local item = new("Item"):Item(text)
	build.itemsTab:AddItem(item, true)
	build.itemsTab.slots[slot]:SetSelItemId(item.id)
	build.itemsTab:PopulateSlots()
	build.buildFlag = true
	return item
end

-- Skills ------------------------------------------------------------------------------------

-- Replaces the active skill set's groups. Each entry is PoB's copy/paste text:
--   "Label: Main\nPoisonburst Arrow 12/0 1\nDeadly Poison I 1/0 1"
function M.setGroups(texts)
	local skills = build.skillsTab
	wipeTable(skills.socketGroupList)
	for _, text in ipairs(texts) do skills:PasteSocketGroup(text) end
	build.mainSocketGroup = 1
	return M.refresh()
end

function M.summary(label)
	local o = M.refresh()
	local used, asc = M.pointsUsed()
	return {
		label = label, points = used, ascendancy = asc, level = build.characterLevel,
		dps = o.CombinedDPS, ehp = o.TotalEHP, life = o.Life, es = o.EnergyShield,
		res = { o.FireResist, o.ColdResist, o.LightningResist, o.ChaosResist },
		overcap = { o.FireResistOverCap, o.ColdResistOverCap, o.LightningResistOverCap },
		attrs = { o.Str, o.Dex, o.Int }, reqs = { o.ReqStr or 0, o.ReqDex or 0, o.ReqInt or 0 },
		spirit = { o.SpiritUnreserved, o.Spirit },
	}
end

function M.save(path)
	local xml = build:SaveDB("code")
	local f = io.open(path, "w")
	f:write(xml)
	f:close()
	return #xml
end

return M
