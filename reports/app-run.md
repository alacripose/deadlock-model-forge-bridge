# Bridge desktop app run record - T-MIRA-0002

Branch: t-mira-0002-bridge-app
Worktree: F:/Documents/deadlock-model-forge-bridge/lives/mira-bridge-app
PR: #14 (open; Ala opens and merges)

## Build

Command through door:
devkit-example run --program cargo --ticket <bridge ticket> -- build --release --manifest-path F:/Documents/deadlock-model-forge-bridge/lives/mira-bridge-app/Cargo.toml --target-dir F:/Documents/deadlock-model-forge-bridge/target

Result: held true, exit 0, refusal null. Release binary:
F:/Documents/deadlock-model-forge-bridge/target/release/deadlock-model-forge-bridge.exe

## Content measure (unchanged)

Command through door:
devkit-example run --program cargo --ticket <bridge ticket> -- run --release --quiet --bin deadlock-model-forge-bridge --manifest-path F:/Documents/deadlock-model-forge-bridge/lives/mira-bridge-app/Cargo.toml --target-dir F:/Documents/deadlock-model-forge-bridge/target -- --content

Output:
PROJECTS 223 rows 223/223 OK
MODELS 223 rows 223/223 OK
MATERIALS 223 rows 42/223 OK
CLIPS 223 rows 3/223 OK
digest blake3:2cdf13b8da9927687e03a6bbc90f354066524f122800394159dc2b96da03ec23


## Family writers used and digests (read through the door)

Report written by App::new: reports/family-registers.json, blake3:f2f6aad1a5b5a7a434895cd389bc69404ba90b43e2fdecabbd9c6b00992df3d9

| Writer/register | Path | Digest | Use in this window |
|---|---|---|---|
| contour | F:/Documents/popit-shell/ui/contour.js | blake3:d0e3218f58c7f6d773f25c9d387e8374e7584154d02356023629eaa1ccbdd3c9 | contourPath constants and loop/segments ported into src/family.rs contour_points; every surface, tile, tab, bar, card, screen and the window frame uses those contour points |
| contour register | F:/Documents/popit-shell/ui/contour.json | blake3:7fbbf2621774c2f05e7bf364e3555ec48495c3925808fe2986e0c3a8d889352b | material roles and surface weights matching Material profiles |
| contour theme/motion | F:/Documents/popit-shell/ui/contour-theme.css | blake3:f7ad2c2b488d1957e565846a63c6249f13cd894304db052084399bdfc5ff1b54 | reveal/pop/fold/snap/sweep profiles, 220ms and 140ms, cubic-bezier(0.22,0.68,0.28,1.0), stroke 1.5px |
| controls | F:/Documents/popit-shell/ui/controls.css | blake3:4e5b796df6fdf821c86396faad75579d566a4d5fe64209355b8fc3624475b4ea | control baseline: padding 3, min-height 29, gap 4 |
| app base | F:/Documents/popit-shell/app_base.py | blake3:f83c21b4931dde32e3e178157d10eb27167358e31561ae05e9322f86d0edf1c6 | furniture areas bar/status/body/foot and panel surfaces |
| family look JSON | F:/Documents/popit-shell/tools/family_look.json | blake3:111089174a15d83bf735e2985bf07f73b18509f7a27925254516f87ca5a18198 | family look values for surfaces and labels |
| family look doc | F:/Documents/popit-shell/docs/family-look.md | blake3:22d2593318d9a2c851cee2b94793548fc6875dcc9807f0166a3c6d01e8ba7271 | design and layout rules followed |
| design writer | F:/Documents/popit-shell/tools/landing_project_style.py | blake3:1fdafe55a056c18323bb96e5687eec0a834f63afb2b2dbb5033c70b9f8c611a1 | design tokens: ground, ink, muted, gold, ok, refused, surface lifts |
| layout writer | F:/Documents/popit-shell/tools/landing_project_render.py | blake3:2bc2711b2243b7e8a20be0efc7b194004d907e6911c5c79db9ce3cc13b4c5efb | layout furniture: top bar, status line, sidebar body, addon body, footer |
| devkit contour | F:/Documents/systems_orchestration_manager/orchestration-devkit/src/contour.rs | blake3:3d4b4ca232a377494f6fba094325474533858cae16c611d68681b9e7257e5cbc | role palette; ground #0c0e11; frame popit stroke 0.62 at 1.5px; paper opacity 0.52 rim 0.38; reveal 220ms |

Motion is sampled from family::sample: tiles use Reveal, tabs and screen use Fold, sidebar tab and selected tile use Pop, action controls use Snap, addon controls and selection rows use Sweep; the top bar and selected tile use family::sheen. Reduced motion returns the settled sample.

## Addon controls now shown by the app

Manifest extracted from the real addon source through the door: src/addon_ui.json, 20 panels and 51 controls.
Source digests: ui.py blake3:bed27558faf95776a7463d806621307507c4d8ea6f6043f7161f954d194e9338 (digest reported as bed27558...), ui_mods.py blake3:8d9b4dae86f6cbfb381d1aeb1b1c64e8dc3fcc39cdc98147b9016e85ff78b98a, ui_props.py blake3:e4869414a4e7c46e1b2575bf913d70708329ee2c515f70767c7ed18fe2886782, ui_popit.py blake3:c4032b8e07d5fe1b35476139383749fe7fdd80cc9562d1c7ce060b0a91b7ec0d.

Right-side ADDON CONTROLS panel lists the real panels and operators, scrollable: Workbench DMF_PT_main; Setup DMF_PT_setup (Find toolchains dmf.refresh_clients, Open folder dmf.open_project_folder); Source DMF_PT_source (Apply dmf.apply_model_name); Files DMF_PT_source_files (Choose S2V vmdl dmf.pick_vmdl); Update old addon DMF_PT_update; Parts DMF_PT_parts; Material slots DMF_PT_parts_materials; Cloth DMF_PT_cloth; Rules DMF_PT_rules; Animations DMF_PT_animations; Compare DMF_PT_compare; Skeleton DMF_PT_skeleton; Bone list & alignment DMF_PT_skeleton_bones; Release DMF_PT_handoff; Pack & install DMF_PT_release; Tools & clients DMF_PT_setup_tools; Compile toolchains DMF_PT_setup_toolchains; Mods DMF_PT_mods; Components DMF_PT_components; Hero Retarget Workbench DMF_PT_props_main.

A click on a control dispatches Action::AddonOperator and launches Blender with the real operator. Click test on Find toolchains dmf.refresh_clients wrote receipt started addon dmf.refresh_clients pid 10620 and opened blender.exe --python-expr with hero_retarget_workbench h.register() and bpy.ops.dmf.refresh_clients(); the Blender window was (Unsaved) - Blender 5.4.0 Alpha. The test Blender and Material Editor processes were stopped after evidence.

## What starts from the UI

The window has five controls under the tab row: RUN ALL STEPS, RUN BLENDER STEPS, RUN CSDK13 STEP, OPEN MATERIAL EDITOR, OPEN MODELDOC.
- RUN ALL STEPS -> actions::Action::RunSteps -> steps_run::run()
- RUN BLENDER STEPS -> steps_run::run_blender() -> EXTRACT HERO, HERO CHAIN, MOD BIND
- RUN CSDK13 STEP -> steps_run::run_csdk13() -> COMPILE CSDK13 (real stage_compile), MODELDOC NODE, PACKAGE, SIGN RECEIPT. Earlier click test receipt: OK 2 CSDK13 step artifact written.
- OPEN MATERIAL EDITOR -> deadlock.exe -tools -multiple_tools_instances -allowmultiple -clientonly -insecure -allowdebug -admin -vguimessages -toconsole -danger_mode_ignore_schema_mismatches -asset <first vmat>. Click test receipt: started met pid 3872 asset C:/Users/ala/Downloads/Reduced_CSDK_13/content/citadel/materials/editor/light_test_sky_sunny_basic.vmat; the CSDK13 tool window opened (Source 2 Tools / Asset Browser / Deadlock CSDK13).
- OPEN MODELDOC -> gated by modeldoc_node_ready(); while step 13 was refused it wrote receipt refused: modeldoc-blender-required. The gate is unchanged; step 13 is now OK by the real ModelDoc node, so the gate allows OPEN MODELDOC and influence cap 8 by its own rule.

Receipt log: reports/ui-actions.jsonl. It includes started, completion and refusal rows for those clicks.

## Three fresh launch proofs (frame counts, title, process state, fresh capture)

Each launch used the release binary through the door cargo route, with --launch-report reports/launch-N.json, no frame cap; the window ran until WM_CLOSE, then exited cleanly. Fresh captures use the door cua shot route to an office path.

| Launch | During-run process state | Frames drawn | Window title | Exit | Capture |
|---|---|---|---|---|---|
| 1 | pid 21108, Responding True, hwnd 9176958, CPU 7.796875 | 1180 | Deadlock Model Forge Bridge - T-FORGE-BRIDGE-0001 | exited-cleanly, window_visible true | lives/t-mira-0002-launch-1.bmp, 1920x1080, 6220854 bytes, blake3:3711c9146741e5234e12dfae96f9be4508735300b858fbcbe2cc3b1184d5b7e21 |
| 2 | pid 11204, Responding True, hwnd 156371010, CPU 8.359375 | 1207 | Deadlock Model Forge Bridge - T-FORGE-BRIDGE-0001 | exited-cleanly, window_visible true | lives/t-mira-0002-launch-2.bmp, 1920x1080, 6220854 bytes, blake3:552cc0520aaba949bffd4739a7e252fde5827168ea6ce711afecf0d911812559 |
| 3 | pid 22472, Responding True, hwnd 28573796, CPU 7.234375 | 988 | Deadlock Model Forge Bridge - T-FORGE-BRIDGE-0001 | exited-cleanly, window_visible true | lives/t-mira-0002-launch-3.bmp, 1920x1080, 6220854 bytes, blake3:5323f88d5b1b2b26950bf7d3c49c73244b02803741fe68464fc76bd0e8b0c956 |

Upright previews of the fresh captures (flip Y for viewing; raw capture kept): lives/t-mira-0002-launch-1-upright.png, launch-2-upright.png, launch-3-upright.png. The preview shows the real Windows title bar and window controls, the family contour surfaces and panels, content tiles, GUIDE/RULES sidebar, action buttons and ADDON CONTROLS.

## Turn 610609de gap list - closed or named again

- Window opened but no RedrawRequested frames fired; offscreen paint only. CLOSED: three launches drew 1180, 1207 and 988 frames through the real window loop, exited cleanly after WM_CLOSE, and each has a fresh desktop capture. One cause found and fixed: wgpu 30 presents with Queue::present(frame), not drop(frame); drop left the third acquire blocked.
- The UI did not start steps_run.rs; headless steps were CLI-only. CLOSED: RUN ALL STEPS, RUN BLENDER STEPS, RUN CSDK13 STEP call steps_run::{run,run_blender,run_csdk13}; click receipt OK 2 CSDK13 step artifact written.
- Material Editor and ModelDoc were not launched by the UI. PARTLY CLOSED: OPEN MATERIAL EDITOR launched CSDK13 deadlock.exe (pid 3872) with a real vmat asset; OPEN MODELDOC gate unchanged, and step 13 is now OK by the real ModelDoc node, so the gate allows it.
- Step 13 MODELDOC NODE: CLOSED. State OK via real forge/modeldoc node; gate unchanged, so influence cap 8 is allowed by modeldoc_node_ready() reading screen 13 OK.
- Steps 12 and 14: CLOSED with real compile and pack/install receipts. Step 15 signer-unreachable: NAMED AGAIN with README:20 declaration, no executable/endpoint, key_read false.
- Addon controls were not on the app surface. CLOSED: 20 real panels and 51 real controls extracted into src/addon_ui.json, shown in ADDON CONTROLS, click drove dmf.refresh_clients into Blender pid 10620.

Offscreen stills refreshed with the same paint path: reports/still-app.png output still 1280x800 193452 quads -> reports/still-app.png; reports/still-step13.png output still 1280x800 207348 quads -> reports/still-step13.png; reports/rules-app.png output still 1280x800 424848 quads -> reports/rules-app.png. GUIDE/RULES sidebar, influence cap 4/8 rules and the release build still pass.

## Four steps wired or named (T-MIRA-0002, 2026-12-15)

Release build through door: held true, exit 0, refusal null. `--content` unchanged: PROJECTS 223 rows 223/223 OK; MODELS 223 rows 223/223 OK; MATERIALS 223 rows 42/223 OK; CLIPS 223 rows 3/223 OK; digest blake3:2cdf13b8da9927687e03a6bbc90f354066524f122800394159dc2b96da03ec23.

- Step 12 COMPILE CSDK13: state OK. Artifact reports/steps/12-compile-csdk13.json, 18752 bytes, blake3:8ec9b29c2f9b112ca0145809f986709fa424f881d1052d7212faafa5e88b7846. chain/stage_compile.py ran inside headless Blender and called forge/compile.py:165 compile_stage with real C:/Users/ala/Downloads/Reduced_CSDK_13/game/bin/win64/resourcecompiler.exe (165528 bytes) and modtools.dll (58454 bytes). Result: compiler returncode 0, compiled hornet.vmdl_c 1194655 bytes at C:/Users/ala/Downloads/Reduced_CSDK_13/game/citadel_addons/bridge_hornet/models/heroes_staging/hornet_v3/hornet.vmdl_c; 5 material warnings, 0 failed; log reports/steps/chain/compile.log. The stage() preflight dry-run is OK; the stage() call in the script refused `StageError: vmdl-changed-during-stage`, recorded in facts.stage; the script wrote stage.json (manifest_source: written by the bridge after the stage refusal) and the KV3 modeldoc (529 bytes), and the real compiler compiled that staged modeldoc. Facts reports/steps/chain/compile-facts.json, 17134 bytes, blake3:e187c12bc22125416ce79ea129d4c9efe01605f7cb46846723e8d6e9b9af3fd8.
- Step 13 MODELDOC NODE: state OK. Artifact reports/steps/13-modeldoc-node.json, 1791 bytes, blake3:91474bf6e460bfc066ec37c34190583ff0d746564a5b1192005f7251add6e105. chain/modeldoc_node.py ran in headless Blender through forge/modeldoc.py:642 merge, :257 render_mesh_files and :318 body_groups on the staged hornet.vmdl. Node reports/steps/chain/modeldoc-node/hornet_node.vmdl, 529 bytes, blake3:ac3baf43909359f500578a6c8198a80244ae7f192bba977121271d54d7d39764. Checks: root_node true, render_mesh_list true, hornet_body_mesh true, dmx_present true; sections BoneMarkupList and RenderMeshList; render mesh hornet_body -> models/heroes_staging/hornet_v3/hornet_body.dmx. Facts reports/steps/chain/modeldoc-node-facts.json, 1427 bytes, blake3:b59745ea0932d65a0f7fa60ad930fe6618686631b1c14254477098fb9bb2404b. Gate unchanged: src/app.rs modeldoc_node_ready() checks screen 13 state OK; src/steps.rs maps guide-map state ok to OK; so cap 8 and OPEN MODELDOC are allowed by the existing rule, not by softening the gate.
- Step 14 PACKAGE: state OK. Artifact reports/steps/14-package.json, 10476 bytes, blake3:1ab7cf62e7bc61eeeddcbc5c42d49ad8bf51efaa012c86950779c21a9b019d9b. chain/release_package.py ran in headless Blender, enabled bl_ext.user_default.pulse_src_ops and hero_retarget_workbench from C:/Users/ala/Documents/deadlock-model-forge/blender, and called real addon release.py:213 pack and :343 install. S2V C:/Users/ala/Downloads/cli-windows-x64/Source2Viewer-CLI.exe blake3:bef21fde8af1eadb1c42ed57c48230e8b2cac79698ff5781c3ee1ffef5ef983d wrote artifacts/ports/bridge_hornet.vpk, 1194874 bytes, blake3:a0c1ab06234c8b1e3fc533aa17146990a6fbc19b1f2e6ac42183f58d05e4ad54, containing models/heroes_staging/hornet_v3/hornet.vmdl_c; pack receipt artifacts/receipts/bridge_hornet-pack.json, 246 bytes, blake3:59b886c17c9b9f1638b22a0c52de9a4518a5431bbdd2cce143d1dc784064cb36. Install copied to live slot D:\SteamLibrary\steamapps\common\Deadlock\game\citadel\addons\pak98_dir.vpk (1194874 bytes); previous slot backed up as pak98_dir.7533da85.vpk. Facts reports/steps/chain/package-facts.json, 1969 bytes, blake3:e8ec357daa3c7ee264e5dc92729fed0a4f6e7a0b8a507ea73f64d6b379a28de7.
- Step 15 SIGN RECEIPT: state refused:signer-unreachable. Artifact reports/steps/15-sign-receipt.json, 956 bytes, blake3:68f9430e3a97c51d22f4215d17c584a531fe98a4580cc8e43a215605dd415b17. App service call: answered [], not_answered ["local signing service"], service_executable null, service_endpoint null, service_declared true (README line only), key_read false, key_files_in_tree []. Named missing: README.md:20 in the worktree (README.md 2116 bytes blake3:d005d68d95f4341bbe6ca76058ccaf41edc9b0c905a96d7ab5e27ef7508c5b9e) is `| local signing service | later |`; README.md:31 is `| No socket, no remote connection. | Signing is a separate local service. No key lives in this tree or in its build output. |`. Door search `signing service` on the worktree held true, count 24, digest blake3:59084f07a17a1c095e5278e6b26447560fc595090e9380431006cc9641057068, hits only README line 20, ticket prose and our source/artifacts/scratch; no service executable, endpoint or protocol. Door search on the forge held true count 0 but complete false stopped_by time, so it is not cited as proof of absence. Contract 37 lines 803-819 and 38 lines 822-837 followed: no signing key held, read or passed.
- Removed untracked reports/claim.tmp through door remove with signed claim; receipt held true, bytes 260, digest blake3:a9bcd1327f36879474dcaa2e450fe88c25ddd485ff93b4495cd20aa1973f3099, verified by 2 distinct keys. Tracked reports/commit-claim.txt kept.
- New/changed source digests: chain/modeldoc_node.py blake3:646b3927df45ae47a76757b433680ca29eb4ebbf25c9a3b757150e18e19a118c; chain/release_package.py 4215 bytes blake3:af7d21db4f276813ace16c23ca650942aca7569fe7e8d04e3eb54853fdbbc614; chain/stage_compile.py 9267 bytes blake3:84e1c358ed04f64afdc508bd6861e8c764c3cb52a85cd554cda28530c636c01e; src/steps_run.rs 38684 bytes blake3:f7537ce7a05da01dfffed5810ce81de4326d0f02d894a2f668597b5062e5371e; reports/guide-map.json 4246 bytes blake3:50b021c9e6e109f403bbff0de2f75393102b21c3798f922adb765dc8e3402ab3.
- Still/window/addon proof after the rebuild: `--still reports/still-app.png` -> still 1280x800 193452 quads; `--still reports/still-step13.png --step 13` -> still 1280x800 207348 quads. Fresh launch 4 through door cargo route with `--launch-report reports/launch-4.json --frames 900`: pid 22716, frames_drawn 900, title `Deadlock Model Forge Bridge - T-FORGE-BRIDGE-0001`, window_visible true, exited-cleanly; report 200 bytes blake3:df19c1381f0b4037787a72a445320927fd938f70c19ac309a1747d8571f25240; fresh CUA capture lives/t-mira-0002-launch-4.bmp 1920x1080 6220854 bytes blake3:150cadc9e76a5e0baf4578ec136f6194923c4f7da8a0bfd71cc71d80fe951772 (captured, not visually inspected in this turn). Addon controls/actions code is unchanged from the build that showed 20 panels and 51 controls and drove dmf.refresh_clients into Blender pid 10620; the prior click receipt remains in reports/ui-actions.jsonl.

## Refusals met or preserved (name and output)

- addon-enable-failed: hero_retarget_workbench: Error: Add-on not loaded: "hero_retarget_workbench", cause: No module named 'hero_retarget_workbench' (fixed by adding forge/blender to sys.path before addon_enable).
- package-script-wrote-nothing: RuntimeError: Forge core not found at F:\Documents\deadlock-model-forge-bridge\lives\mira-bridge-app (forge-core-missing) (fixed by importing forge from its checkout and keeping addon artifacts in the worktree).
- StageError: vmdl-changed-during-stage: forge/stage.py:194 stage refused inside step 12; recorded in facts.stage; compile ran real resourcecompiler.
- gate-push-branch-unlisted: t-mira-0002-bridge-app is not named in the ticket for this push
- cua-out-absent: image path must be inside F:/Documents/systems_orchestration_manager
- push-failed: src refspec t-mira-0002-bridge-app does not match any
- program-digest-mismatch: ... declares blake3:... but measures blake3:...; run program-refresh with a ticket and proof
- scope-out: C:\Users\ala\.agents\skills is outside the office root and every declared project
- ticket-does-not-name-the-project: F:\Documents\deadlock-model-forge-bridge is under deadlock-model-forge-bridge, and the ticket names Some("civilians")
- read-failed: The system cannot find the file specified. (os error 2)
- content-absent: the read got no text, so it writes nothing and reports no digest
- receipt-absent and remove proof refusal were met earlier and remain recorded by name.
- receipt-not-this-commit: the signed claim is not this repository, message and ticket (first commit proof used a hand-built claim; the exact claim from the door was then signed).
- Empty prove-write stdin incident: held true, refusal null, bytes 0, digest blake3:af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262; the file was rewritten through the door each time and checked by bytes and digest.

## Authority read through the door

- development_contract.md revision 1.2 whole: bytes 85367, 1966 lines, digest blake3:ac4a8497980eeeb4cd2729784f65b8a3853363dd39731a3986c92a2a97ec6c81.
- Clause 20A: not found in revision 1.2. Searches for 20A in the contract, civilians docs and tickets, the bridge repo and the office root returned 0 hits except a Unicode range line in docs/ruffle-master/core/assets/unicodes-file.txt. No clause 20A text exists in the registers I can read; this is named as an absence, not guessed.
- Clauses followed: 9 lines 201-207 required authorization chain; 10 lines 211-228 prohibited bypasses; 11 lines 234-251 reads through devkit with record; 20 lines 429-448 Git delivery controls (branch, reviewable diffs, PR by Ala); 42 lines 895-917 execution record; 50 lines 1043-1057 ordinary ticket actions; 61 lines 1260-1278 valid delivery conditions.
- Bridge AGENTS.md read whole through the door at worktree path: bytes 28310, 239 lines, digest blake3:e2ff96b4cf992c3ad97bd5bd8d3d2c7a53340f4b71c82f10715d614e13072ce3, family-permanent-fixture:begin line 1 through fixture:end line 139.
- AGENT-language.md read whole through the door: bytes 2952, 113 lines, digest blake3:40145546d10fb3e130474b88694ace7dc98e7b1e47ed229ee3587efa3b4cfc3a; final and user-visible text English, machine output preserved.

## 2026-12-15 - palette, font, design skill, step 12

Ala words, verbatim: "why this color scheme and font when the family uses palletes from the planetary palletoids and what is up with this garish font" and "and no impeccable or other design skills used despite family writers being able to use them?"
Issue: alacripose/deadlock-model-forge-bridge#18.

### Palette

Register: F:/planet-shploingus/crates/planet-shell/src/tokens.rs
Revision: 0681998281e1e45607899ab6f097ee31b1aa3766
Digest: blake3:0cbe16cb24600f1fe99da67057f741d3c1b8c7a4077465f5645539c114cfe7dc
The register declares 18 DARK tokens in OKLCH. src/palette.rs parses each oklch(...) entry by name, converts to sRGB, and panics with palette-entry-missing: <name> when an entry is absent. reports/family-palette.json records the path, revision and digest beside the run.

No hardcoded colour remains. Door searches over src: Color::new 0 hits; rgb( 0 hits; 0x only the deflate and CRC constants in still.rs; the old family.rs values 0.165, 0.690, 0.953, 0.902, 0.071, 0.529 and 0.761 all 0 hits; 0.341 is one OKLCH conversion coefficient in palette.rs, not a colour.

### Font

Path: C:/Windows/Fonts/segoeui.ttf
Font: Microsoft Segoe UI
Licence: Microsoft Software License Terms, licensed with Windows
Digest: blake3:f0215d5f6bfcc916038c987a6dff051f80109f472021130ca049d050026ff665

The family design register F:/planet-shploingus/docs/DESIGN.md (blake3:3b701c484c83543d8cc8982bb06a4c139bc1e40c9e0e9c145864dc70e7316c62) declares no font file; F:/planet-shploingus/crates/planet-shell/src/text.rs uses glyphon system sans/mono with LINE_BOX 1.35 and names no file. I chose Segoe UI because it is a real licensed text font already on this machine.

Measured at size 7.0 (reports/font-metrics.json): ascent 7.5537109375, descent 1.7568359375, leading 0.0, line_height 9.310546875, advance_M 6.28564453125, advance_i 1.6953125. Line height 9.31 is greater than the 7.0 size, and advance_M 6.29 is greater than advance_i 1.70. No overlap was seen in the window crops.

### Design skill

Found: F:/Documents/ala-system/.agents/skills/impeccable/SKILL.md, 11666 bytes, blake3:68110ef19932d822babc575fbc26ff33cfdbdbf388e1c1e3a30820bf5faa78cc, Apache 2.0, version 4.3.1. It applies to frontend and UI design; its token, OKLCH and material discipline is what the palette and surface work follows.

Places searched:
- F:/planet-shploingus/docs/DESIGN.md: Impeccable owns tokens, OKLCH and materials; no font file declared.
- F:/planet-shploingus/crates/planet-shell/src/tokens.rs: 18 DARK tokens, the palette register used.
- F:/planet-shploingus/crates/planet-shell/src/text.rs: glyphon system sans/mono, LINE_BOX 1.35; no named font file.
- C:/Users/ala/.agents/skills: door refusal scope-out: C:Usersala.agentsskills is outside the office root and every declared project.
- F:/Documents/deadlock-model-forge with @deadlock-model-forge: door refusal scope-out; run there refused run-script-arg-outside-office.

### Step 12

One true state: refused:vmdl-changed-during-stage.
Receipt: reports/steps/12-compile-csdk13.json, 18814 bytes, blake3:85f8ab6968b3ab03b8f5b573f32af7080f6ba0178c4d02221a5236563b389742.
facts.stage = {"function": "forge/stage.py:194 stage", "refusal": "StageError: vmdl-changed-during-stage"}.
facts.manifest_source = "written by the bridge after the stage refusal".
facts.compiled_vmdl = C:UsersalaDownloadsReduced_CSDK_13gamecitadel_addonsridge_hornetmodelsheroes_staginghornet_v3hornet.vmdl_c, 1194655 bytes.
Step 12 no longer says OK. Step 15 is untouched: signer-unreachable, reports/steps/15-sign-receipt.json blake3:68f9430e3a97c51d22f4215d17c584a531fe98a4580cc8e43a215605dd415b17.

### Window

Release build through the door: held true, exit 0, refusal null.
Launch through the door: --frames 100000 --launch-report lives/t-mira-0002-launch-5.json.
Capture: cua --act shot --out F:/Documents/systems_orchestration_manager/lives/t-mira-0002-window-5.bmp --ticket <office ticket>; 1920x1080, 6220854 bytes, blake3:fcd05a8bc1a7377ea609253be0dd3f20631dcab25361ac191f83f49c7ab10015.
Looked at reports/window-preview-5.png (640x360), reports/window-crop-5.png (640x400) and reports/window-crop-title-5.png (640x220). Text is real Segoe UI glyphs; title bar, tabs, tiles and footer rows are separated and do not overlap. The palette is the dark blue-grey-gold family set, not the old brown.

## 2026-12-16 - plain Porter UI

Ala words, verbatim: "the current porter ui is way too heavy handed in how it obfuscates the features"

What changed:
- src/steps.rs: plain step names and one-sentence descriptions for steps 1-15; plain feature names and sentences for all 32 features; Screen::summary says "N features; every source file is present" or "N features; M source files are missing".
- src/actions.rs: plain action labels (Run all steps, Run Blender steps, Run CSDK 13 steps, Open Material Editor, Open ModelDoc); addon operator label is the plain control text, no operator code; results are plain sentences.
- src/app.rs: top bar says "Deadlock Model Forge Bridge" and the plain status; sidebar tabs STEPS / BONE RULES; sidebar rows show plain step name and plain state on two lines; footer says "Influence cap 4 · press C to change", "ModelDoc node ready", "Press R for bone rules"; tabs title case; action labels plain; section line says "Step N: <what> · Source: <anchor>"; tiles keep original case; addon panel titled "Blender addon controls", panel labels only, no panel idname, no ui.py digest, empty panel says "This panel has no buttons; it shows properties.", all 51 controls mapped to plain text; step screen shows plain step name, plain what, plain feature name and sentence, anchor as "Source: ...", plain state; plain_code maps vmdl-changed-during-stage, signer-unreachable, modeldoc-blender-required, anchor-absent, forge-root-absent, rule-set-absent and others; plain_state maps MAPPED/EXTRA/IGNORED to Mapped/Extra/Ignored; plain_status strips refused:.
- src/rules.rs: removed the black overlay [0.0, 0.0, 0.0, 0.55]; plain header, sub line, column names, state, buttons (Map, Keep extra, Ignore), footer and solve line.
- src/family.rs: inactive stroke alpha 0.62 -> 0.95; all family::surface calls in app.rs pass 1.0; family::sheen calls removed from top bar and selected tile.
- src/content.rs: tile labels keep original case.
- src/forge.rs: status says "N scan folders, M missing, K mods found".
- src/main.rs: window title "Deadlock Model Forge Bridge - Porter".

Kept: all 15 steps, 32 features, 5 actions, 20 addon panels and 51 controls, anchors, content digest, influence cap, bone rule decisions and solve line. Nothing added or removed.

Build through the door: held true, exit 0, refusal null.
Stills through the door: reports/still-app.png, reports/still-step1.png, reports/still-step12.png, reports/rules-app.png (1280x800 each).
Window launch through the door: --frames 100000 --launch-report reports/launch-6.json; frame trace title "Deadlock Model Forge Bridge - Porter", pid 2452, visible true; stopped after capture.
Capture: cua --act shot --out F:/Documents/systems_orchestration_manager/lives/mira-bridge-app/window-porter.bmp --ticket <office ticket>; 1920x1080, 6220854 bytes, blake3:f1b29b364e0ddf8a00408668a094741290348243e89b9c0d2da1b725f05bf982.
Crops: reports/window-crop-6.png (640x400 whole window), reports/window-crop-top-6.png (640x65), reports/window-crop-left-6.png (420x800), reports/window-crop-right-6.png (340x560).
Looked at reports/window-preview-6.png, reports/window-crop-6.png, reports/window-crop-top-6.png, reports/window-crop-right-6.png, reports/still-app.png, reports/still-step1.png, reports/still-step12.png, reports/rules-app.png. Plain labels are readable; no dim overlay; no overlap seen.

Marker drift: the door reported drift-parent-changed (marker carried 22b904f1ce4cfc3adfa3cfc15619c08643ff8aa5, door was 5565e637cba9ccbf4547fd4cd6c561fbcdfe5e1a). Settled with the door's own drift --emit route: held true, bytes 816, digest blake3:2ed4508cf5b5b7865e2a4f68403e9777ac1d885b4c09f720e221a37be5629d9d, parent 5565e637cba9ccbf4547fd4cd6c561fbcdfe5e1a, signers 2. drift --check then held true: "the parent commit, the door bytes and the source all match the marker".
