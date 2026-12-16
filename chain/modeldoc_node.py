"""Produce and verify the real ModelDoc node from the staged modeldoc.

Run by the bridge as::

    blender --background --factory-startup --python chain/modeldoc_node.py -- <project_root> <facts.json>

The node is the actual staged modeldoc28 document, checked through `forge/modeldoc.py` and written
to `reports/steps/chain/modeldoc-node/hornet_node.vmdl` through `modeldoc.merge`.
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

FORGE = Path("C:/Users/ala/Documents/deadlock-model-forge")


def main() -> int:
    argv = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    project = Path(argv[0])
    out = Path(argv[1])
    chain = project / "reports/steps/chain"
    stage = chain / "stage"
    addon = "bridge_hornet"
    relative = "models/heroes_staging/hornet_v3/hornet.vmdl"
    content_addon = stage / "content/citadel_addons" / addon
    source = content_addon / relative
    facts: dict = {
        "schema": "bridge.modeldoc-node/1",
        "function": "forge/modeldoc.py:642 merge, :257 render_mesh_files, :318 body_groups",
        "source": str(source),
        "stage_root": str(stage),
        "source_found": source.is_file(),
    }

    def finish(code: str) -> int:
        facts["code"] = code
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_text(json.dumps(facts, indent=2) + "\n", encoding="utf-8")
        print("MODELDOC NODE", code)
        return 0

    if not source.is_file():
        facts["missing"] = str(source)
        return finish("modeldoc-source-absent")

    sys.path.insert(0, str(FORGE))
    from forge import modeldoc

    text = source.read_text(encoding="utf-8", errors="replace")
    facts["source_bytes"] = source.stat().st_size
    facts["root_class_present"] = '_class = "RootNode"' in text
    try:
        sections_before = sorted(modeldoc.sections(text))
        meshes = modeldoc.render_mesh_files(text)
        groups = modeldoc.body_groups(text)
        merged = modeldoc.merge(text, text, ("RenderMeshList",))
    except Exception as error:
        facts["error"] = f"{type(error).__name__}: {error}"
        return finish("modeldoc-merge-refused")

    facts["sections"] = sections_before
    facts["render_meshes"] = [{"name": row.name, "filename": row.filename} for row in meshes]
    facts["body_groups"] = [
        {"name": row.name, "choices": list(row.choices), "meshes": list(row.meshes)}
        for row in groups
    ]
    facts["merge_actions"] = merged.actions
    node_dir = chain / "modeldoc-node"
    node_dir.mkdir(parents=True, exist_ok=True)
    node = node_dir / "hornet_node.vmdl"
    node.write_text(merged.text, encoding="utf-8")
    facts["node"] = str(node)
    facts["node_bytes"] = node.stat().st_size
    final_meshes = modeldoc.render_mesh_files(merged.text)
    facts["checks"] = {
        "root_node": '_class = "RootNode"' in merged.text,
        "render_mesh_list": "RenderMeshList" in modeldoc.sections(merged.text),
        "hornet_body_mesh": any(row.name == "hornet_body" for row in final_meshes),
        "dmx_present": all((content_addon / row.filename).is_file() for row in final_meshes),
    }
    if facts["root_class_present"] and all(facts["checks"].values()):
        return finish("OK")
    missing = [name for name, ok in facts["checks"].items() if not ok]
    if not facts["root_class_present"]:
        missing.append("root_node")
    facts["missing"] = missing
    return finish("modeldoc-node-invalid")


if __name__ == "__main__":
    raise SystemExit(main())
