-- Example driver for createlib.lua: two leveling loadouts and an Endgame loadout.
-- Copy it to target/builds-created/<build-name>/build.lua, prepend the __args line, and edit the stages.
-- Run (Bash tool, repo root):
--   PATH="$PWD/runtime:$PATH" ./target/release/examples/eval.exe "$(cygpath -m target/builds-created/<build-name>/build.lua)" \
--     > target/builds-created/<build-name>/result.json 2> target/builds-created/<build-name>/eval.err
-- __args = { lib = [[B:/.../create-build/scripts/lua/createlib.lua]], out = [[B:/.../target/builds-created/<build-name>/build.xml]] }

local L = dofile(__args.lib)
local log, results = { }, { }

L.start("Ranger", "Pathfinder", 15)

-- Stage 1 -----------------------------------------------------------------------------
L.stage("Lv 1-15 Act 1")
L.config({ resistancePenalty = 0 })
L.questsThrough(1)
L.equip("Weapon 1", L.item("", "Crude Bow", { "Prefix:LocalPhysicalDamagePercent", "Suffix:LocalIncreasedAttackSpeed" }, { ilvl = 12, rarity = "MAGIC" }))
L.equip("Ring 1", L.item("", "Ruby Ring", { "Prefix:IncreasedLife", "Suffix:ColdResistance" }, { ilvl = 12, rarity = "MAGIC" }))
L.setGroups({ "Label: Main\nPoisonburst Arrow 5/0 1\nPoison I 1/0 1" })
L.greedy(L.isTreeNode, 11, 3, nil, log)
table.insert(results, L.summary("Lv 1-15 Act 1"))

-- Stage 2: copies stage 1, then changes what differs ------------------------------------
L.stage("Lv 16-30 Act 2")
L.setLevel(30)
L.config({ resistancePenalty = -10 })
L.questsThrough(2, { Medallion = "30% increased Charm Effect Duration\n\t+1 Charm Slot" })
L.greedy(L.isTreeNode, 10, 3, nil, log)
L.greedy(L.isAscendancyNode("Pathfinder"), 2, 2, nil, log)
table.insert(results, L.summary("Lv 16-30 Act 2"))

-- Endgame: required nodes first, then greedy fill -------------------------------------
L.stage("Endgame Lv 95")
L.setLevel(95)
L.config({ resistancePenalty = -60 })
-- Choice rewards: copy the option text exactly from data/quest_rewards.json (it contains \n\t).
L.questsThrough(6, { ["Ngamahu's Test"] = "+5% to Fire Resistance", ["Tasalio's Test"] = "+5% to Cold Resistance", ["Tawhoa's Test"] = "+5% to Lightning Resistance" })
-- L.allocNames({ "Identity Notable" }, "Pathfinder")   -- non-power nodes the build must have
-- L.equip("Body Armour", L.item("Budget Jacket", "Sleek Jacket", { ... }, { ilvl = 75, roll = 0.4 }))
-- L.greedy(L.isTreeNode, 118 - L.pointsUsed(), 6, { dps = 1, ehp = 1.5, res = 0.04, attr = 0.02 }, log)
L.fixAttributes()
table.insert(results, L.summary("Endgame Lv 95"))

L.save(__args.out)
return { log = log, results = results }
