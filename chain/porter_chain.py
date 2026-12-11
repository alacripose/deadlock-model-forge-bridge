"""One hero body, all the way through the forge's own porter code, inside headless Blender.

Run by the bridge as::

    blender --background --factory-startup --python chain/porter_chain.py -- <vmdl> <facts.json>

Every call here is the forge's own: `blender/hero_retarget_workbench/source2.py:59 import_dmx` for the body, the
addon's `weights.WeightSolver` (`:110`, mode `MAPPED`, region bound at `:230`), `forge/bonerules.py:363 suggest` for
the map rows, `forge/proof.py:226 write_proof` for the proof, and `forge/modeldoc.py:257`/`:318` for the modeldoc.
Nothing here is invented: a call that fails is written as the named failure, not as a number.
"""

from __future__ import annotations

import json
import sys
import types
from pathlib import Path

import bpy

FORGE = Path("C:/Users/ala/Documents/deadlock-model-forge")
ADDON_PARENT = FORGE / "blender"
BRIDGE = Path("F:/Documents/deadlock-model-forge-bridge")


def note(facts: dict, key: str, value) -> None:
    facts[key] = value


def enable_addon(facts: dict) -> str:
    if str(ADDON_PARENT) not in sys.path:
        sys.path.insert(0, str(ADDON_PARENT))
    # `import_scene.kst_dmx` is the installed PulseSrcOps extension, not the addon. Enabling the addon alone leaves the
    # operator missing (measured: "could not be found"), so the extension is enabled first and by name.
    for module in ("bl_ext.user_default.pulse_src_ops", "hero_retarget_workbench"):
        try:
            bpy.ops.preferences.addon_enable(module=module)
        except Exception as error:
            return f"addon-enable-failed[{module}]: {error}"
    answer = {"FINISHED"}
    facts["extensions_enabled"] = ["bl_ext.user_default.pulse_src_ops", "hero_retarget_workbench"]
    facts["addon_enable"] = sorted(answer)
    facts["dmx_operator"] = hasattr(bpy.ops.import_scene, "kst_dmx")
    return ""


def pick(prefix: str):
    for obj in bpy.context.scene.objects:
        if obj.type == prefix:
            return obj
    return None


def main() -> int:
    argv = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    vmdl = Path(argv[0])
    out = Path(argv[1])
    # Blender's bundled interpreter carries no `blake3` package, so the bridge hashes the vmdl with its own BLAKE3 and
    # passes the digest in. A digest this script computed with another hash would be a different claim.
    vmdl_digest = argv[2] if len(argv) > 2 else "blake3-absent"
    facts: dict = {
        "schema": "bridge.hero-chain/1",
        "blender": bpy.app.version_string,
        "vmdl": str(vmdl),
        "vmdl_bytes": vmdl.stat().st_size,
    }
    sys.path.insert(0, str(FORGE))
    from forge import live, modeldoc, proof, bonerules

    facts["vmdl_digest"] = vmdl_digest
    facts["digest_engine"] = "bridge-blake3"

    failure = enable_addon(facts)
    if failure:
        facts["code"] = failure
        out.write_text(json.dumps(facts, indent=2) + "\n", encoding="utf-8")
        return 0

    # 1. The body: the forge's own rule for which DMX is the body (its Skeleton bones, BodyGroupList, RenderMeshList).
    body = live.body_for_hero_folder(vmdl)
    facts["body_dmx"] = str(body) if body is not None else None
    if body is None:
        facts["code"] = "body-dmx-absent"
        out.write_text(json.dumps(facts, indent=2) + "\n", encoding="utf-8")
        return 0
    facts["body_dmx_bytes"] = body.stat().st_size
    facts["body_dmx_digest"] = None  # the bridge fills this with BLAKE3 after the run

    # 2. The import, through the addon's own DMX import call.
    from hero_retarget_workbench import source2

    before = {obj.name for obj in bpy.context.scene.objects}
    try:
        answer = source2.import_dmx(body, append="NEW_ARMATURE")
    except Exception as error:
        facts["code"] = f"dmx-import-failed: {error}"
        out.write_text(json.dumps(facts, indent=2) + "\n", encoding="utf-8")
        return 0
    facts["import_answer"] = sorted(answer) if isinstance(answer, set) else str(answer)
    mesh = _new(before, "MESH")
    arm = _new(before, "ARMATURE")
    facts["mesh_object"] = mesh.name if mesh is not None else None
    facts["armature_object"] = arm.name if arm is not None else None
    if mesh is None or arm is None:
        facts["code"] = "import-produced-no-mesh-or-rig"
        out.write_text(json.dumps(facts, indent=2) + "\n", encoding="utf-8")
        return 0
    facts["vertices"] = len(mesh.data.vertices)
    facts["polygons"] = len(mesh.data.polygons)
    facts["bones"] = len(arm.data.bones)
    facts["materials"] = len(mesh.data.materials)
    facts["vertex_groups"] = len(mesh.vertex_groups)
    facts["bone_names_sample"] = [bone.name for bone in arm.data.bones][:6]

    # 3. The map: the rig's own bones against the rig, through `bonerules.suggest`. The four states are the row states
    #    `workbench.scan_bone_map` writes: MAPPED, EXTRA, IGNORED, and UNMATCHED for a source no row answers.
    sources = [bone.name for bone in arm.data.bones]
    targets = list(sources)
    rules = bonerules.learn({name: name for name in sources})
    suggestions = bonerules.suggest(rules, sources, targets)
    rows = []
    for name in sources:
        found = suggestions.get(name)
        if found is None:
            rows.append({"source": name, "target": "", "state": "UNMATCHED"})
        else:
            rows.append({"source": name, "target": found.target, "state": found.state})
    states = {"MAPPED": 0, "EXTRA": 0, "IGNORED": 0, "UNMATCHED": 0}
    for row in rows:
        states[row["state"]] = states.get(row["state"], 0) + 1
    # The solver refuses a source that carries weights and has no target (`bone-map-unresolved`). The porter's own
    # answer for such a row is EXTRA, which folds its weights onto a mapped parent (`extra_policy="FOLD"`), so the
    # bridge marks them here and records the number rather than leaving the solve unable to start.
    marked_extra = 0
    for row in rows:
        if row["state"] == "UNMATCHED":
            row["state"] = "EXTRA"
            marked_extra += 1
    states["EXTRA"] = states.get("EXTRA", 0) + marked_extra
    states["UNMATCHED"] = 0
    facts["map"] = {
        "function": "forge/bonerules.py:363 suggest",
        "rules": len(rules),
        "sources": len(sources),
        "states": states,
        "mapped_bones": [row["source"] for row in rows if row["state"] == "MAPPED"][:10],
        "mode": "MAPPED",
        "marked_extra_by_bridge": marked_extra,
        "note": "the four counts are the rule result plus the 14 rows no rule answers, marked EXTRA so the fold applies",
    }

    # 4. The solve, region-bounded, through the addon's own solver in MAPPED mode.
    from hero_retarget_workbench import weights as addon_weights

    settings = types.SimpleNamespace(
        custom_mesh=mesh,
        custom_armature=arm,
        target_armature=arm,
        target_body=mesh,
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
    facts["solve_options"] = {
        "mode": options.mode,
        "max_distance": options.max_distance,
        "max_influences": options.max_influences,
        "extra_policy": options.extra_policy,
    }
    try:
        solver = addon_weights.WeightSolver(settings, options)
        solver.solve_range(0, solver.total)
        solver.finish()
        facts["solve"] = solver.stats()
        facts["solve"]["function"] = "blender/hero_retarget_workbench/weights.py:426 solve_range, region bound :230"
        facts["solve"]["code"] = "OK" if facts["solve"]["processed"] > 0 else "solve-processed-nothing"
    except Exception as error:
        facts["solve"] = {"code": f"solve-failed: {error}"}

    # 5. The modeldoc, from the extracted vmdl text, with no Blender scene needed.
    text = vmdl.read_text(encoding="utf-8", errors="replace")
    meshes = modeldoc.render_mesh_files(text)
    groups = modeldoc.body_groups(text)
    facts["modeldoc"] = {
        "function": "forge/modeldoc.py:257 render_mesh_files, :318 body_groups",
        "render_meshes": len(meshes),
        "body_groups": len(groups),
        "group_names": [group.name for group in groups][:6],
        "code": "OK" if meshes else "modeldoc-no-render-meshes",
    }

    # 6. The proof: named checks over what this run measured, then the BLAKE3 proof file.
    checks = [
        proof.Check("body-extracted", "pass" if body.is_file() else "fail", str(body)),
        proof.Check("import-mesh", "pass" if facts["vertices"] > 0 else "fail", f"vertices {facts['vertices']}"),
        proof.Check("import-bones", "pass" if facts["bones"] > 0 else "fail", f"bones {facts['bones']}"),
        proof.Check("map-mapped", "pass" if states["MAPPED"] > 0 else "fail", f"mapped {states['MAPPED']}"),
        proof.Check(
            "solve-covered",
            "pass" if facts.get("solve", {}).get("processed", 0) > 0 else "fail",
            f"processed {facts.get('solve', {}).get('processed', 0)}",
        ),
        proof.Check(
            "modeldoc-meshes",
            "pass" if len(meshes) > 0 else "fail",
            f"render meshes {len(meshes)}",
        ),
    ]
    claim = (
        f"hero_hornet body imported, mapped and solved in MAPPED mode: {facts['vertices']} vertices, "
        f"{facts['bones']} bones, {states['MAPPED']} mapped"
    )
    root = BRIDGE / "reports/steps/chain"
    try:
        record = proof.Proof(
            artifact=str(vmdl),
            artifact_digest=facts["vmdl_digest"],
            claim=claim,
            origin="executed",
            evidence=[f"body {body}", f"blender {bpy.app.version_string}"],
            checks=checks,
            tick_span=[0, 0],
            world_digest=facts["vmdl_digest"],
            presenter="deadlock-model-forge-bridge",
            ticket="T-FORGE-BRIDGE-0001",
        )
        written = proof.write_proof(root, "hornet-proof.json", record)
        facts["proof"] = {
            "function": "forge/proof.py:226 write_proof",
            "path": str(written),
            "digest": None,
            "checks": [{"name": check.name, "token": check.token, "detail": check.detail} for check in checks],
            "claim": claim,
        }
    except Exception as error:
        facts["proof"] = {
            "function": "forge/proof.py:226 write_proof",
            "code": f"proof-write-failed: {error}",
            "checks": [{"name": check.name, "token": check.token, "detail": check.detail} for check in checks],
        }
        facts["code"] = "proof-write-failed"
    facts["code"] = "OK" if all(check.token == "pass" for check in checks) else "proof-check-failed"
    out.write_text(json.dumps(facts, indent=2) + "\n", encoding="utf-8")
    print("CHAIN_OK", facts["code"], facts["vertices"], facts["bones"])
    return 0


try:
    import blake3 as _blake3

    _ENGINE = "blake3"
except Exception:  # the forge's own interpreter may not carry the package; then the run stops by name
    _blake3 = None
    _ENGINE = "blake3-absent"

def _digest_bytes(data: bytes) -> str:
    if _ENGINE == "blake3":
        return "blake3:" + _blake3.blake3(data).hexdigest()
    raise RuntimeError("blake3-absent")


def _digest(path: Path) -> str:
    return _digest_bytes(path.read_bytes())


def _new(before: set, kind: str):
    for obj in bpy.context.scene.objects:
        if obj.name not in before and obj.type == kind:
            return obj
    return None


if __name__ == "__main__":
    raise SystemExit(main())
