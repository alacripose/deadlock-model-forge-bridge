"""A mod body bound to a hero rig, headless, through the forge's own import, map, solve and proof.

The two sides are different here, which is the point of the porter: the hero body gives the rig
(`operators.py:505-506` sets `target_armature` and `target_body` from it) and the mod body is the
`custom_mesh` that is re-weighted onto it.

Run by the bridge as::

    blender --background --factory-startup --python chain/porter_bind.py -- <hero vmdl> <mod vmdl> <facts> <digest>
"""

from __future__ import annotations

import json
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
    rows = []
    for name in sources:
        found = suggestions.get(name)
        rows.append(
            {
                "source": name,
                "target": found.target if found is not None else "",
                "state": found.state if found is not None else "UNMATCHED",
            }
        )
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

    # The solve refuses a weighted source with no target, as it did on the single-body chain. Its refusals are reported
    # by name here rather than pre-empted: that is the measurement the two-side run is for.
    settings = types.SimpleNamespace(
        custom_mesh=mod_mesh,
        custom_armature=mod_rig,
        target_armature=hero_rig,
        target_body=hero_mesh,
        bone_map=[types.SimpleNamespace(**row) for row in rows],
        protected_groups="",
        weight_mode="MAPPED",
        max_distance=0.35,
        falloff="SMOOTH",
        max_influences=4,
        surface_samples=32,
        extra_policy="FOLD",
        fallback_bone="",
        clear_existing=False,
        unmatched="",
    )
    options = addon_weights.WeightOptions(mode="MAPPED")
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
            ticket="T-FORGE-BRIDGE-0001",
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
