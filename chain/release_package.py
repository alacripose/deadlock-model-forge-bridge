"""Pack and install the compiled CSDK13 addon through the addon's own release route.

Run by the bridge as::

    blender --background --factory-startup --python chain/release_package.py -- \
        <project_root> <csdk_root> <s2v_cli> <deadlock_root> <pak_out> <facts_out>

Every pack and install call is the addon's `release.pack` and `release.install`: S2V's own
`--vpk_create` writes the VPK, and install backs up the live addon slot before copying it.
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

import bpy

FORGE = Path("C:/Users/ala/Documents/deadlock-model-forge")
ADDON_PARENT = FORGE / "blender"


def enable_addon(facts: dict) -> bool:
    if str(ADDON_PARENT) not in sys.path:
        sys.path.insert(0, str(ADDON_PARENT))
    for module in ("bl_ext.user_default.pulse_src_ops", "hero_retarget_workbench"):
        try:
            bpy.ops.preferences.addon_enable(module=module)
        except Exception as error:
            facts["addon_enable_error"] = f"{module}: {error}"
            return False
    facts["extensions_enabled"] = ["bl_ext.user_default.pulse_src_ops", "hero_retarget_workbench"]
    return True


def main() -> int:
    argv = sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else []
    project_root, csdk_root, s2v_cli, deadlock_root, pak_out, facts_out = argv[:6]
    out = Path(facts_out)
    facts: dict = {
        "schema": "bridge.release-package/1",
        "function": "blender/hero_retarget_workbench/release.py:213 pack, :343 install",
        "project_root": project_root,
        "csdk_root": csdk_root,
        "s2v_cli": s2v_cli,
        "deadlock_root": deadlock_root,
        "pak_out": pak_out,
    }

    def finish(code: str) -> int:
        facts["code"] = code
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_text(json.dumps(facts, indent=2) + "\n", encoding="utf-8")
        print("PACKAGE", code)
        return 0

    if not enable_addon(facts):
        return finish("addon-enable-failed")
    try:
        from hero_retarget_workbench import release, core
    except Exception as error:
        facts["import_error"] = f"{type(error).__name__}: {error}"
        return finish("release-import-failed")
    facts["release_file"] = str(Path(release.__file__).resolve())
    facts["core_file"] = str(Path(core.__file__).resolve())
    facts["core_import_root"] = str(FORGE)
    facts["artifacts_root"] = project_root

    settings = bpy.context.scene.dmf
    settings.project_root = str(FORGE)
    # The forge imports from its own checkout; the addon's staging and receipt land in the bridge worktree.
    core.project_root = lambda _settings: Path(project_root)
    settings.csdk_root = csdk_root
    settings.s2v_cli = s2v_cli
    settings.deadlock_root = deadlock_root
    settings.stage_dir = ""
    settings.tools_folder = ""
    settings.addon_name = "bridge_hornet"
    settings.release_slot_number = 0
    settings.release_pak = ""

    env = core.env(settings)
    facts["env"] = {
        "game_root": str(env.game_root) if env.game_root else None,
        "game_dir": str(env.game_dir) if env.game_dir else None,
        "vpk": str(env.vpk) if env.vpk else None,
        "s2v": str(env.s2v) if env.s2v else None,
        "csdk_root": str(env.csdk_root) if env.csdk_root else None,
    }
    try:
        packed = release.pack(settings, Path(pak_out), name=settings.addon_name)
    except Exception as error:
        message = str(error)
        facts["pack_error"] = message
        facts["missing"] = message
        code = message.split(":", 1)[0] if message.startswith("release-") else "package-pack-failed"
        return finish(code)
    facts["pack"] = packed
    settings.release_pak = packed["pak"]
    try:
        installed = release.install(settings, Path(packed["pak"]))
    except Exception as error:
        message = str(error)
        facts["install_error"] = message
        facts["missing"] = message
        code = message.split(":", 1)[0] if message.startswith("release-") else "package-install-failed"
        return finish(code)
    facts["install"] = installed
    return finish("OK")


if __name__ == "__main__":
    raise SystemExit(main())
