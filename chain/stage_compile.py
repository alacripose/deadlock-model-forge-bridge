"""Stage one addon and compile it with the CSDK's `resourcecompiler`, through the forge's own `compile_stage`.

The tree is the one the forge's own resolver names, which on this machine is Ala's CSDK13 on C:
(`C:/Users/ala/Downloads/Reduced_CSDK_13`): the full tree, carrying `game/citadel/bin/win64/modtools.dll`, which the
copy on F: did not have and could not load. `compile_stage` compiles from `<root>/content/citadel_addons/<addon>` and
its receipt reads `<root>/game/citadel_addons/<addon>`, which is the tree `resourcecompiler` writes. That output
directory is the only C: path this script lets the compiler write.

Run by the bridge as::

    blender --background --factory-startup --python chain/stage_compile.py -- <facts.json>
"""

from __future__ import annotations

import json
import shutil
import sys
from pathlib import Path

FORGE = Path("C:/Users/ala/Documents/deadlock-model-forge")
BRIDGE = Path(__file__).resolve().parents[1]
CHAIN = BRIDGE / "reports/steps/chain"
# The fallback is the copy this bridge made for itself; the CSDK root is whichever tree `paths.detect` names.
FALLBACK = CHAIN / "csdk13"
STAGE = CHAIN / "stage"
ADDON = "bridge_hornet"
VMDL_RELATIVE = "models/heroes_staging/hornet_v3/hornet.vmdl"
BODY_RELATIVE = "models/heroes_staging/hornet_v3/hornet_body.dmx"


def main() -> int:
    argv = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    out = Path(argv[0])
    sys.path.insert(0, str(FORGE))
    # Blender's Python carries no blake3 package. The bridge carries its own and the forge imports it by name.
    try:
        import blake3  # noqa: F401
    except ModuleNotFoundError:
        sys.path.insert(0, str(BRIDGE / "chain"))
        import blake3_pure

        sys.modules["blake3"] = blake3_pure
    from forge import compile as forge_compile, paths, stage as forge_stage

    # The tree is the forge's own answer, not a path copied into this script. `paths.detect` resolved it from the
    # Downloads walk, and the facts carry the rule and the digest of the compiler it named.
    detected = paths.detect()
    root = Path(detected.csdk_root) if detected.csdk_root else FALLBACK
    modtools = root / "game/citadel/bin/win64/modtools.dll"
    facts: dict = {
        "schema": "bridge.stage-compile/1",
        "csdk_root": str(root),
        "csdk_rule": "forge/paths.py detect, the same order steps 01 and 12 report",
        "modtools": str(modtools) if modtools.is_file() else None,
        "modtools_bytes": modtools.stat().st_size if modtools.is_file() else None,
        "addon": ADDON,
        "vmdl": VMDL_RELATIVE,
        "stage_root": str(STAGE),
    }

    def finish(code: str) -> int:
        facts["code"] = code
        out.write_text(json.dumps(facts, indent=2) + "\n", encoding="utf-8")
        print("STAGE", code)
        return 0

    if not (root / "game/bin/win64/resourcecompiler.exe").is_file():
        facts["missing"] = str(root / "game/bin/win64/resourcecompiler.exe")
        return finish("csdk-compiler-absent")
    facts["compiler"] = str(root / "game/bin/win64/resourcecompiler.exe")
    facts["compiler_bytes"] = (root / "game/bin/win64/resourcecompiler.exe").stat().st_size

    # The stage: the hero's own vmdl and body dmx, in the layout compile_stage expects.
    content_addon = STAGE / "content/citadel_addons" / ADDON
    source = CHAIN / "hornet" / VMDL_RELATIVE
    body = source.parent / "hornet_body.dmx"
    if not source.is_file() or not body.is_file():
        facts["missing"] = str(source if not source.is_file() else body)
        return finish("stage-source-absent")
    # The vmdl itself is copied by `stage()`. The body dmx, which the vmdl references beside itself, is the target
    # the replace step owns, so it is placed first and named by its own relative path.
    target = content_addon / VMDL_RELATIVE
    target.parent.mkdir(parents=True, exist_ok=True)
    if not (target.parent / body.name).is_file():
        shutil.copy2(body, target.parent / body.name)
    facts["stage_files"] = sorted(path.name for path in target.parent.iterdir())

    # The forge's own stage writer, tried first and reported whether it answers or refuses.
    stage_error = None
    try:
        staged = forge_stage.stage(
            forge_stage.StageRequest(
                extraction_root=CHAIN / "hornet",
                vmdl=source,
                target_dmx=body,
                custom_dmx=body,
                target_dmx_relative=BODY_RELATIVE,
                vmdl_relative=VMDL_RELATIVE,
                addon_name=ADDON,
                destination=STAGE,
            )
        )
        facts["stage"] = {"function": "forge/stage.py:194 stage", "result": str(staged)}
    except Exception as error:
        stage_error = str(error).split(":", 1)[0] or type(error).__name__
        # `stage()` refused; the refusal is recorded, not swallowed. The manifest is written here so the compile
        # below is still the forge's own.
        facts["stage"] = {"function": "forge/stage.py:194 stage", "refusal": f"{type(error).__name__}: {error}"}
        if not target.is_file():
            shutil.copy2(source, target)
        (content_addon / "stage.json").write_text(
            json.dumps({
                "addon": ADDON,
                "vmdl": VMDL_RELATIVE,
                "vmdl_blake3": "written-by-bridge-after-a-stage-refusal",
                "material_policy": "keep",
            }, indent=2) + "\n",
            encoding="utf-8",
        )
        facts["manifest_source"] = "written by the bridge after the stage refusal"

    # The document the compiler reads is a KV3 modeldoc, not the DMX. The extracted `hornet.vmdl` carries the
    # DmeModel bytes, and `resourcecompiler` refused it by name:
    #   RESOURCE COMPILE ERROR: Load error: Failed to load document kv3 data: Unable to determine buffer
    # A modeldoc names its mesh file; the mesh stays beside it as hornet_body.dmx.
    modeldoc = "\n".join([
        '<!-- kv3 encoding:text:version{e21c7f3c-8a33-41c5-9977-a76d3a32aa0d} format:modeldoc28:version{fb63b6ca-f435-4aa0-a2c7-c66ddc651dca} -->',
        '{',
        '\trootNode = ',
        '\t{',
        '\t\t_class = "RootNode"',
        '\t\tchildren = ',
        '\t\t[',
        '\t\t\t{',
        '\t\t\t\t_class = "BoneMarkupList"',
        '\t\t\t\tchildren = [  ]',
        '\t\t\t\tbone_cull_type = "None"',
        '\t\t\t},',
        '\t\t\t{',
        '\t\t\t\t_class = "RenderMeshList"',
        '\t\t\t\tchildren = ',
        '\t\t\t\t[',
        '\t\t\t\t\t{',
        '\t\t\t\t\t\t_class = "RenderMeshFile"',
        '\t\t\t\t\t\tname = "hornet_body"',
        '\t\t\t\t\t\tfilename = "models/heroes_staging/hornet_v3/hornet_body.dmx"',
        '\t\t\t\t\t},',
        '\t\t\t\t]',
        '\t\t\t},',
        '\t\t]',
        '\t}',
        '}',
        '',
    ])
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(modeldoc, encoding="utf-8")
    facts["modeldoc"] = {"path": str(target), "bytes": target.stat().st_size,
                          "format": "kv3 text modeldoc28", "mesh": "hornet_body.dmx"}


    manifest = (STAGE / "content/citadel_addons" / ADDON / "stage.json").resolve()
    facts["manifest"] = str(manifest)
    if not manifest.is_file():
        facts["missing"] = str(manifest)
        return finish("stage-manifest-absent")
    manifest_facts = json.loads(manifest.read_text(encoding="utf-8"))
    facts["manifest_keys"] = sorted(manifest_facts)
    facts["manifest_vmdl"] = manifest_facts.get("vmdl")

    # The compile, through the forge's own entry point, with its log on F:.
    env = paths.detect(csdk_root=str(root))
    facts["environment"] = {
        "csdk_root": str(env.csdk_root) if env.csdk_root else None,
        "resourcecompiler": str(env.resourcecompiler) if env.resourcecompiler else None,
        "csdk_gameinfo": str(env.csdk_gameinfo) if env.csdk_gameinfo else None,
    }
    log = CHAIN / "compile.log"
    try:
        result = forge_compile.compile_stage(env, STAGE, ADDON, log_path=log, timeout=1800)
    except Exception as error:
        facts["compile"] = {"function": "forge/compile.py:165 compile_stage", "refusal": f"{type(error).__name__}: {error}"}
        if log.is_file():
            facts["compile"]["log_tail"] = log.read_text(encoding="utf-8", errors="replace").splitlines()[-8:]
        return finish(f"compile-refused: {str(error).split(':')[0]}")

    facts["compile"] = {
        "function": "forge/compile.py:165 compile_stage",
        "log": str(log),
        "result": {key: str(value) for key, value in vars(result).items()},
    }
    # The receipt must look where the compiler writes.
    game_addon = root / "game/citadel_addons" / ADDON
    compiled = sorted(path for path in game_addon.rglob("*_c") if path.is_file()) if game_addon.is_dir() else []
    facts["c_written"] = [str(game_addon)]
    facts["compiled_files"] = [
        {"file": str(path.relative_to(root)), "bytes": path.stat().st_size} for path in compiled
    ]
    primary = game_addon / Path(VMDL_RELATIVE).with_suffix(".vmdl_c")
    facts["compiled_vmdl"] = str(primary) if primary.is_file() else None
    facts["compiled_dir"] = str(game_addon)
    if stage_error is not None:
        return finish(f"refused:{stage_error}")
    return finish("OK" if primary.is_file() else "compiled-vmdl-absent-where-the-compiler-writes")


if __name__ == "__main__":
    raise SystemExit(main())
