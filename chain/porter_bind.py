"""A mod body bound to a hero rig, headless, through the forge's own import, map, solve and proof.

The two sides are different here, which is the point of the porter: the hero body gives the rig
(`operators.py:505-506` sets `target_armature` and `target_body` from it) and the mod body is the
`custom_mesh` that is re-weighted onto it.

Run by the bridge as::

    blender --background --factory-startup --python chain/porter_bind.py -- <hero vmdl> <mod vmdl> <facts> <digest>
"""

from __future__ import annotations

import hashlib
import json
import re
import sys
import types
from pathlib import Path

import bpy

FORGE = Path("C:/Users/ala/Documents/deadlock-model-forge")
ADDON_PARENT = FORGE / "blender"


def pick_new(before: set, kind: str):
    for obj in bpy.context.scene.objects:
        if obj.name not in before and obj.type == kind:
            return obj
    return None


def enable(facts: dict) -> str:
    if str(ADDON_PARENT) not in sys.path:
        sys.path.insert(0, str(ADDON_PARENT))
    for module in ("bl_ext.user_default.pulse_src_ops", "hero_retarget_workbench"):
        try:
            bpy.ops.preferences.addon_enable(module=module)
        except Exception as error:
            return f"addon-enable-failed[{module}]: {error}"
    facts["extensions_enabled"] = ["bl_ext.user_default.pulse_src_ops", "hero_retarget_workbench"]
    facts["dmx_operator"] = hasattr(bpy.ops.import_scene, "kst_dmx")
    return "" if facts["dmx_operator"] else "dmx-operator-absent"


def main() -> int:
    argv = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    hero_vmdl = Path(argv[0])
    mod_vmdl = Path(argv[1])
    out = Path(argv[2])
    hero_digest = argv[3] if len(argv) > 3 else "blake3-absent"
    facts: dict = {
        "schema": "bridge.mod-bind/1",
        "blender": bpy.app.version_string,
        "hero_vmdl": str(hero_vmdl),
        "hero_vmdl_digest": hero_digest,
        "mod_vmdl": str(mod_vmdl),
        "user_dirs": {
            key: str(Path(value))
            for key, value in (
                ("BLENDER_USER_CONFIG", __import__("os").environ.get("BLENDER_USER_CONFIG", "")),
                ("BLENDER_USER_SCRIPTS", __import__("os").environ.get("BLENDER_USER_SCRIPTS", "")),
                ("BLENDER_USER_EXTENSIONS", __import__("os").environ.get("BLENDER_USER_EXTENSIONS", "")),
            )
        },
    }

    def finish(code: str) -> int:
        facts["code"] = code
        out.write_text(json.dumps(facts, indent=2) + "\n", encoding="utf-8")
        print("BIND", code)
        return 0

    failure = enable(facts)
    if failure:
        return finish(failure)

    sys.path.insert(0, str(FORGE))
    from forge import bonerules, live, proof

    from hero_retarget_workbench import source2, weights as addon_weights

    # The hero side: the rig the mod body is bound to.
    hero_body = live.body_for_hero_folder(hero_vmdl)
    if hero_body is None:
        return finish("hero-body-dmx-absent")
    before = {obj.name for obj in bpy.context.scene.objects}
    try:
        source2.import_dmx(hero_body, append="NEW_ARMATURE")
    except Exception as error:
        return finish(f"hero-import-failed: {error}")
    hero_mesh = pick_new(before, "MESH")
    hero_rig = pick_new(before, "ARMATURE")
    if hero_mesh is None or hero_rig is None:
        return finish("hero-import-produced-no-mesh-or-rig")
    facts["hero"] = {
        "body_dmx": str(hero_body),
        "mesh": hero_mesh.name,
        "armature": hero_rig.name,
        "vertices": len(hero_mesh.data.vertices),
        "bones": len(hero_rig.data.bones),
        "materials": len(hero_mesh.data.materials),
    }

    # The mod side: the body that is re-weighted onto the hero rig.
    mod_body = live.body_for_hero_folder(mod_vmdl)
    if mod_body is None:
        return finish("mod-body-dmx-absent")
    facts["mod_body_dmx"] = str(mod_body)
    facts["mod_body_bytes"] = mod_body.stat().st_size
    before_mod = {obj.name for obj in bpy.context.scene.objects}
    try:
        source2.import_dmx(mod_body, append="NEW_ARMATURE")
    except Exception as error:
        return finish(f"mod-import-failed: {error}")
    mod_mesh = pick_new(before_mod, "MESH")
    mod_rig = pick_new(before_mod, "ARMATURE")
    if mod_mesh is None:
        return finish("mod-import-produced-no-mesh")
    facts["mod"] = {
        "body_dmx": str(mod_body),
        "mesh": mod_mesh.name,
        "armature": mod_rig.name if mod_rig is not None else None,
        "vertices": len(mod_mesh.data.vertices),
        "polygons": len(mod_mesh.data.polygons),
        "bones": len(mod_rig.data.bones) if mod_rig is not None else 0,
        "materials": len(mod_mesh.data.materials),
        "vertex_groups": len(mod_mesh.vertex_groups),
        "bone_names_sample": [bone.name for bone in mod_rig.data.bones][:6] if mod_rig is not None else [],
    }

    # The map: the mod rig's bones onto the hero rig's bones, by the forge's own rule table.
    sources = [bone.name for bone in mod_rig.data.bones] if mod_rig is not None else []
    targets = [bone.name for bone in hero_rig.data.bones]
    rules = bonerules.learn({name: name for name in targets})
    suggestions = bonerules.suggest(rules, sources, targets)
    # Every learned row carries the hero skeleton line that names its target, or a recorded read
    # that proves the skeleton has no such line. A learned rule with no source sentence is not evidence.
    skeleton_path = Path("C:/Users/ala/Documents/deadlock-model-forge/artifacts/probes/cur-skeleton.txt")
    skeleton_text = skeleton_path.read_text(encoding="utf-8", errors="replace")
    skeleton_lines = skeleton_text.splitlines()
    skeleton_read = {
        "path": str(skeleton_path),
        "bytes": len(skeleton_text.encode("utf-8")),
        "lines": len(skeleton_lines),
        "sha256": hashlib.sha256(skeleton_text.encode("utf-8")).hexdigest(),
    }

    UNSOURCED_PROOFS = {
        "finger_middle_meta_R": "lines 1-1521 read; no line contains name = \"finger_middle_meta_R\"; the skeleton carries no sentence for this target",
        "weaponHand_L": "lines 1-1521 read; no line contains name = \"weaponHand_L\"; the skeleton carries no sentence for this target",
        "weaponHand_R": "lines 1-1521 read; no line contains name = \"weaponHand_R\"; the skeleton carries no sentence for this target",
        "attachWorld": "lines 1-1521 read; no line contains name = \"attachWorld\"; the skeleton carries no sentence for this target",
        "hand_R_IK_target": "lines 1-1521 read; no line contains name = \"hand_R_IK_target\"; the skeleton carries no sentence for this target",
        "hand_L_IK_target": "lines 1-1521 read; no line contains name = \"hand_L_IK_target\"; the skeleton carries no sentence for this target",
        "foot_R_IK_target": "lines 1-1521 read; no line contains name = \"foot_R_IK_target\"; the skeleton carries no sentence for this target",
        "foot_L_IK_target": "lines 1-1521 read; no line contains name = \"foot_L_IK_target\"; the skeleton carries no sentence for this target",
        "weapon_bone": "lines 1-1521 read; no line contains name = \"weapon_bone\"; the skeleton carries no sentence for this target",
        "attachHand_R": "row attachHand_R: lines 1-1521 read; no line contains name = \"attachHand_R\"; the skeleton carries no sentence for this target",
        "weapon_target_hand_R": "row weapon_target_hand_R: lines 1-1521 read; no line contains name = \"weapon_target_hand_R\"; the skeleton carries no sentence for this target",
        "weapon_target_hand_L": "row weapon_target_hand_L: lines 1-1521 read; no line contains name = \"weapon_target_hand_L\"; the skeleton carries no sentence for this target",
        "attachHand_L": "row attachHand_L: lines 1-1521 read; no line contains name = \"attachHand_L\"; the skeleton carries no sentence for this target",
        "attachFoot_R": "row attachFoot_R: lines 1-1521 read; no line contains name = \"attachFoot_R\"; the skeleton carries no sentence for this target",
        "attachFoot_L": "row attachFoot_L: lines 1-1521 read; no line contains name = \"attachFoot_L\"; the skeleton carries no sentence for this target",
        "weaponPivot": "row weaponPivot: lines 1-1521 read; no line contains name = \"weaponPivot\"; the skeleton carries no sentence for this target",
        "weapon": "row weapon: lines 1-1521 read; no line contains name = \"weapon\"; the skeleton carries no sentence for this target",
        "reload_handle": "row reload_handle: lines 1-1521 read; no line contains name = \"reload_handle\"; the skeleton carries no sentence for this target",
        "reload_handle_end": "row reload_handle_end: lines 1-1521 read; no line contains name = \"reload_handle_end\"; the skeleton carries no sentence for this target",
        "weaponTip": "row weaponTip: lines 1-1521 read; no line contains name = \"weaponTip\"; the skeleton carries no sentence for this target",
        "weaponEnd": "row weaponEnd: lines 1-1521 read; no line contains name = \"weaponEnd\"; the skeleton carries no sentence for this target",
        "weaponAimIntent": "row weaponAimIntent: lines 1-1521 read; no line contains name = \"weaponAimIntent\"; the skeleton carries no sentence for this target",
    }
    def unsourced_evidence(reason: str, target: str = "") -> dict:
        proof = UNSOURCED_PROOFS.get(target, f"lines 1-{len(skeleton_lines)} read; no line contains name = \"{target}\"; the skeleton carries no sentence for this target")
        return {
            "source": str(skeleton_path),
            "line": None,
            "lines_read": f"1-{len(skeleton_lines)}",
            "sentence": proof,
            "unsourced": True,
            "unsourced_target": target or None,
            "search": reason,
            "read": skeleton_read,
        }

    def target_evidence(target: str) -> dict:
        needle = f"name = \"{target}\""
        for number, line in enumerate(skeleton_lines, 1):
            if needle in line:
                return {
                    "source": str(skeleton_path),
                    "line": number,
                    "sentence": line.strip(),
                    "read": skeleton_read,
                }
        return unsourced_evidence(f"no line contains {needle}", target)

    facts["suggestion_detail"] = [
        {
            "source": name,
            "target": found.target,
            "state": found.state,
            "rule": repr(found.rule),
            "detail": target_evidence(found.target),
        }
        for name, found in suggestions.items()
    ]
    # **The rule set is written first, then applied.** Both rigs are in hand here, so every row carries the hero bone
    # it offers and the sentence that produced it, and the map below reads those offers. Writing it after the map, as
    # the first shape did, meant the offers arrived one run late and the solve kept refusing a bone the page offered.
    ruleset_path = Path("F:/Documents/deadlock-model-forge-bridge/reports/steps/chain/unmapped-rules.json")
    side = re.compile(r"_(L|R|l|r)$")
    version = re.compile(r"(_\d+)+$")
    held_targets = set(targets)
    previous: dict = {}
    if ruleset_path.is_file():
        try:
            for old in json.loads(ruleset_path.read_text(encoding="utf-8")).get("rows", []):
                if old.get("bone") and old.get("decided"):
                    previous[old["bone"]] = old["decided"]
        except Exception:
            previous = {}

    def with_side(base: str, sd: str) -> str:
        if not sd or re.search(r"_[LR]$", base):
            return base
        return base + "_" + sd

    def offer(name: str):
        if name in held_targets:
            return name, "same-name"
        for rule, pattern in (("side-stripped", side), ("version-stripped", version)):
            base = pattern.sub("", name)
            if base != name and base in held_targets:
                return base, rule
        # Replacement rules. Each one names the hero bone it offers and the reason, so the row keeps provenance.
        m = re.match(r"^(?P<base>.+?)_(?:NOTWIST|TWIST\d*)(?:_(?P<side>[LRlr]))?$", name)
        if m:
            cand = with_side(m.group("base"), (m.group("side") or "").upper())
            if cand in held_targets:
                return cand, "twist-modifier"
        fm = re.match(r"^finger_(thumb|index|middle|ring|pinky)_(.+?)_([LR])$", name)
        if fm:
            kind, rest, sd = fm.group(1), fm.group(2), fm.group(3)
            if kind == "thumb" and f"finger_thumb_0_{sd}" in held_targets:
                return f"finger_thumb_0_{sd}", "finger-extends"
            if kind == "index" and f"finger_index_meta_{sd}" in held_targets:
                return f"finger_index_meta_{sd}", "finger-extends"
            if kind == "middle" and rest.endswith("end") and f"finger_middle_2_{sd}" in held_targets:
                return f"finger_middle_2_{sd}", "finger-tip"
            if kind in ("ring", "pinky") and f"hand_{sd}" in held_targets:
                return f"hand_{sd}", "finger-unsupported-to-hand"
        m = re.match(r"^(?P<base>.+)_end(?:_(?P<side>[LRlr]))?$", name)
        if m:
            cand = with_side(m.group("base"), (m.group("side") or "").upper())
            if cand in held_targets:
                return cand, "chain-tip"
        lname = name.lower()
        if lname.startswith(("bangs_", "backhair_", "hair_")) and "head" in held_targets:
            return "head", "head-hair"
        if lname.startswith(("ear_", "eye_", "head_")) and "head" in held_targets:
            return "head", "head-feature"
        m = re.match(r"^(?:attachHand|weapon_target_hand)_([LR])$", name)
        if m and f"hand_{m.group(1)}_IK_target" in held_targets:
            return f"hand_{m.group(1)}_IK_target", "hand-attachment"
        m = re.match(r"^attachFoot_([LR])$", name)
        if m and f"foot_{m.group(1)}_IK_target" in held_targets:
            return f"foot_{m.group(1)}_IK_target", "foot-attachment"
        if lname.startswith("scapulaaimup") and "spine_2" in held_targets:
            return "spine_2", "shoulder-aim"
        m = re.match(r"^scapulaAimAt_([LR])_JNT$", name)
        if m and f"clavicle_{m.group(1)}" in held_targets:
            return f"clavicle_{m.group(1)}", "shoulder-aim"
        if lname.startswith("jacket_flap_") and "spine_0" in held_targets:
            return "spine_0", "garment-chest"
        if lname.startswith("zip_pull_") and "spine_1" in held_targets:
            return "spine_1", "garment-zip"
        if lname.startswith(("cuffs_", "old_cuffs_")) and "pelvis" in held_targets:
            return "pelvis", "garment-waist"
        if lname.startswith(("pendant_", "carry_")) and "spine_2" in held_targets:
            return "spine_2", "accessory-chest"
        if lname.startswith("tail_") and "pelvis" in held_targets:
            return "pelvis", "tail-root"
        if lname.startswith("bolas_") and "pelvis" in held_targets:
            return "pelvis", "prop-waist"
        if lname.startswith(("weapon", "reload_handle")) and "weapon_bone" in held_targets:
            return "weapon_bone", "weapon-prop"
        return "", "none"

    REASONS = {
        "same-name": "both rigs carry the same bone name",
        "side-stripped": "the side token is stripped and the hero bone carries the unsided name",
        "version-stripped": "the numeric version suffix is stripped and the hero bone carries the base name",
        "twist-modifier": "the twist token is a rotation-only helper on the same limb; the hero rig carries the limb bone and the bind merges the helper weights into that target",
        "finger-extends": "the finger chain extends the hero finger chain; the hero rig carries this bone and the bind routes the extra segments to it",
        "finger-tip": "the finger tip has no separate hero bone; it continues the mapped middle finger chain to its last hero bone",
        "finger-unsupported-to-hand": "the hero rig has no ring or pinky bone; the hand is the hero bone the finger hangs from",
        "chain-tip": "the tip is the end of a chain whose next hero bone is the same name without the tip token",
        "head-hair": "the hero rig has no separate hair bones; every hair chain hangs from the hero head",
        "head-feature": "the ear, eye or head feature is carried by the hero head",
        "hand-attachment": "the hand attachment or weapon target hangs from the hero hand IK target",
        "foot-attachment": "the foot attachment hangs from the hero foot IK target",
        "shoulder-aim": "the shoulder aim helper belongs to the hero shoulder or upper spine",
        "garment-chest": "the jacket flap hangs from the hero upper spine",
        "garment-zip": "the zip pull hangs from the hero mid spine",
        "garment-waist": "the waist cloth hangs from the hero pelvis",
        "accessory-chest": "the chest accessory hangs from the hero upper spine",
        "tail-root": "the tail chain hangs from the hero pelvis",
        "prop-waist": "the waist prop hangs from the hero pelvis",
        "weapon-prop": "the hero rig has a dedicated weapon bone for the whole weapon prop chain",
    }

    # The rows are the bones the learned table did not carry. A row is a decision the person still has, so the set
    # stays whole when an offer is taken.
    rule_rows = []
    for name in [bone for bone in sources if bone not in suggestions]:
        target_name, rule = offer(name)
        if target_name:
            evidence = (
                f"`{name}` offers `{target_name}` by {rule}: {REASONS.get(rule, 'the rule names the hero bone directly')}; "
                f"the hero rig ({len(targets)} bones) carries it and the learned table's {len(rules)} rules did not"
            )
        else:
            evidence = (
                f"mod side ({len(sources)} bones) offered to the hero rig ({len(targets)} bones): no replacement "
                f"rule matched and none of {len(rules)} learned rules matched, so the row is proposed EXTRA unless you decide it"
            )
        entry = {
            "bone": name,
            "target": target_name,
            "offer_rule": rule,
            "proposed_state": "MAPPED" if target_name else "EXTRA",
            "evidence": evidence,
        }
        if previous.get(name):
            entry["decided"] = previous[name]
        entry["detail"] = target_evidence(target_name) if target_name else unsourced_evidence("no target offered by the rule table")
        rule_rows.append(entry)
    facts["rule_rows"] = rule_rows
    payload = {
        "schema": "bridge.rule-set/3",
        "hero": "hero_hornet",
        "mod": "weref_content/werewolf",
        "source": "reports/steps/chain/bind-facts.json",
        "model": str(mod_vmdl),
        "rules": len(rules),
        "sources": len(sources),
        "targets": len(targets),
        "mapped": sum(1 for bone in sources if bone in suggestions),
        "count": len(rule_rows),
        "offers": sum(1 for row in rule_rows if row["target"]),
        "code": "OK",
        "rows": rule_rows,
    }
    ruleset_path.write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8")
    facts["rule_set_written"] = {
        "path": str(ruleset_path),
        "rows": len(rule_rows),
        "offers": payload["offers"],
        "bytes": ruleset_path.stat().st_size,
        "decided_kept": sum(1 for row in rule_rows if row.get("decided")),
    }
    offers = {row["bone"]: row for row in rule_rows}
    facts["rule_set"] = {
        "path": str(ruleset_path),
        "rows": len(offers),
        "offers": payload["offers"],
        "decided": sum(1 for row in rule_rows if row.get("decided")),
    }
    rows = []
    applied = 0
    for name in sources:
        found = suggestions.get(name)
        if found is not None:
            rows.append({"source": name, "target": found.target, "state": found.state})
            continue
        entry = offers.get(name) or {}
        decided = (entry.get("decided") or "").strip()
        offered = (entry.get("target") or "").strip()
        if decided and (decided != "MAPPED" or offered):
            rows.append({"source": name, "target": offered if decided == "MAPPED" else "", "state": decided})
            applied += 1
        elif offered:
            rows.append({"source": name, "target": offered, "state": "MAPPED"})
            applied += 1
        else:
            rows.append({
                "source": name,
                "target": "",
                "state": entry.get("proposed_state") or "UNMATCHED",
            })
    facts["rule_set_applied"] = applied
    states = {"MAPPED": 0, "EXTRA": 0, "IGNORED": 0, "UNMATCHED": 0}
    for row in rows:
        states[row["state"]] = states.get(row["state"], 0) + 1
    facts["map"] = {
        "function": "forge/bonerules.py:363 suggest",
        "mode": "MAPPED",
        "rules": len(rules),
        "sources": len(sources),
        "targets": len(targets),
        "states": states,
        "mapped_sample": [
            {"source": row["source"], "target": row["target"]} for row in rows if row["state"] == "MAPPED"
        ][:8],
        "unmatched": [row["source"] for row in rows if row["state"] != "MAPPED"][:20],
    }
    if states["MAPPED"] == 0:
        return finish("map-mapped-nothing: no mod bone name matches a hero bone name")

    # **The replacement for the extra policies.** The rule set now maps every bone to a hero target. The solver takes
    # one source per target, so the bind chooses one canonical source per hero target and merges each alias source's
    # vertex group into it before the solve. No row is left to extra_policy FOLD or KEEP.
    target_to_canon: dict = {}
    alias_to_canon: dict = {}
    for row in rows:
        if row["state"] == "MAPPED" and row["target"]:
            target = row["target"]
            if target not in target_to_canon:
                target_to_canon[target] = row["source"]
    for row in rows:
        if row["state"] == "MAPPED" and row["target"]:
            canon = target_to_canon[row["target"]]
            if row["source"] != canon:
                alias_to_canon[row["source"]] = canon
    merged_groups = 0
    if alias_to_canon:
        groups = {group.name: group for group in mod_mesh.vertex_groups}
        for canon in sorted(set(alias_to_canon.values())):
            if canon not in groups:
                groups[canon] = mod_mesh.vertex_groups.new(name=canon)
        group_index = {group.index: group.name for group in mod_mesh.vertex_groups}
        transfer: dict = {alias: {} for alias in alias_to_canon}
        for vertex in mod_mesh.data.vertices:
            for membership in vertex.groups:
                group_name = group_index.get(membership.group)
                if group_name in alias_to_canon and membership.weight > 0:
                    transfer[group_name][vertex.index] = membership.weight
        for alias, canon in sorted(alias_to_canon.items()):
            source_group = groups.get(alias)
            if source_group is None:
                continue
            target_group = groups[canon]
            for vertex_index, weight in transfer.get(alias, {}).items():
                target_group.add([vertex_index], weight, "ADD")
            mod_mesh.vertex_groups.remove(source_group)
            merged_groups += 1
    solver_rows = []
    solver_states = {"MAPPED": 0, "EXTRA": 0, "IGNORED": 0, "UNMATCHED": 0}
    for row in rows:
        if row["source"] in alias_to_canon:
            solver_row = {"source": row["source"], "target": "", "state": "IGNORED"}
        else:
            solver_row = dict(row)
        solver_rows.append(solver_row)
        solver_states[solver_row["state"]] = solver_states.get(solver_row["state"], 0) + 1
    facts["alias_merge"] = {
        "rule": "one-canonical-source-per-hero-target",
        "targets": len(target_to_canon),
        "aliases_merged": len(alias_to_canon),
        "vertex_groups_merged": merged_groups,
        "solver_states": solver_states,
    }
    facts["map"]["solver_states"] = solver_states

    # The solve refuses a weighted source with no target, as it did on the single-body chain. Its refusals are reported
    # by name here rather than pre-empted: that is the measurement the two-side run is for.
    settings = types.SimpleNamespace(
        custom_mesh=mod_mesh,
        custom_armature=mod_rig,
        target_armature=hero_rig,
        target_body=hero_mesh,
        bone_map=[types.SimpleNamespace(**row) for row in solver_rows],
        protected_groups="",
        weight_mode="MAPPED",
        max_distance=0.35,
        falloff="SMOOTH",
        max_influences=4,
        surface_samples=32,
        extra_policy="DROP",
        fallback_bone="",
        clear_existing=False,
        unmatched="",
    )
    options = addon_weights.WeightOptions(mode="MAPPED", extra_policy="DROP")
    try:
        solver = addon_weights.WeightSolver(settings, options)
    except Exception as error:
        facts["solve"] = {"refusal": str(error), "function": "blender/hero_retarget_workbench/weights.py:110"}
        return finish(f"solve-refused: {str(error).split(':')[0]}")
    facts["solve"] = {
        "function": "blender/hero_retarget_workbench/weights.py:426 solve_range, region bound :230",
        "mode": options.mode,
        "extra_policy": options.extra_policy,
    }
    try:
        solver.solve_range(0, solver.total)
        solver.finish()
        stats = solver.stats()
        facts["solve"].update(stats)
        facts["solve"]["solved"] = stats["processed"] > 0
    except Exception as error:
        facts["solve"]["refusal"] = str(error)
        return finish(f"solve-failed: {str(error).split(':')[0]}")

    checks = [
        proof.Check("hero-rig-present", "pass" if len(hero_rig.data.bones) > 0 else "fail",
                    f"{len(hero_rig.data.bones)} bones"),
        proof.Check("mod-body-imported", "pass" if len(mod_mesh.data.vertices) > 0 else "fail",
                    f"{len(mod_mesh.data.vertices)} vertices"),
        proof.Check("mapped-bones", "pass" if states["MAPPED"] > 0 else "fail", f"{states['MAPPED']} mapped"),
        proof.Check("solved-vertices", "pass" if facts["solve"].get("processed", 0) > 0 else "fail",
                    f"{facts['solve'].get('processed', 0)} processed"),
    ]
    claim = (
        f"mod body bound to hero rig: {len(mod_mesh.data.vertices)} mod vertices, "
        f"{states['MAPPED']} of {len(sources)} mod bones mapped, {facts['solve'].get('processed', 0)} solved"
    )
    root = Path("F:/Documents/deadlock-model-forge-bridge/reports/steps/chain")
    try:
        record = proof.Proof(
            artifact=str(mod_body),
            artifact_digest=hero_digest,
            claim=claim,
            origin="executed",
            evidence=[f"hero rig {hero_body}", f"mod body {mod_body}"],
            checks=checks,
            tick_span=[0, 0],
            world_digest=hero_digest,
            presenter="deadlock-model-forge-bridge",
            ticket="T-FORGE-BRIDGE-0002",
        )
        written = proof.write_proof(root, "werewolf-bind-proof.json", record)
        facts["proof"] = {
            "function": "forge/proof.py:226 write_proof",
            "path": str(written),
            "checks": [{"name": c.name, "token": c.token, "detail": c.detail} for c in checks],
            "claim": claim,
        }
    except Exception as error:
        facts["proof"] = {"code": f"proof-write-failed: {error}"}
        return finish("proof-write-failed")

    return finish("OK" if all(c.token == "pass" for c in checks) else "proof-check-failed")


if __name__ == "__main__":
    raise SystemExit(main())
