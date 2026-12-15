# T-PROSE-0006

Ticket for adding devkit-marker.json to the bridge repository on its own branch and worktree, naming the previous unpushed bridge commits as waiting on the marker, and pushing through the door.

Ticket stamp: agents=blake3:b115d41e3b6f2c902e24c745df1a1345375539a738a71fa07e586c517c0d99c9

## Branch

t-prose-0006-bridge-marker

Waiting branch: t-forge-bridge-0005-landing-page-and-prose-gate commits 56adea16fa03fea90b429ab0311d7b4788441db4 and c67e67612fe4d69b73c19d54f93ca406b120a2d8 are unpushed and wait on this marker. The marker is landed first through the door push route, then that waiting branch is pushed through the door.

## Owner words, verbatim

Buffy, orchestrating civilian: "The answer is a real fix, not a workaround: put a `devkit-marker.json` in the bridge repo that declares it as a family root, on its own branch with its own ticket, and then the door's push route can target it from your life worktree. Do not push it around the door and do not leave the commit unpushed and unexplained: name it in the ticket as waiting on the marker, then land the marker first."

## Clause 17 table

| Clause 17 item | Value |
| --- | --- |
| 1. Ticket ID and project | T-PROSE-0006 in deadlock-model-forge-bridge |
| 2. Owner instruction or originating decision | Buffy, orchestrating civilian, verbatim: "The answer is a real fix, not a workaround: put a `devkit-marker.json` in the bridge repo that declares it as a family root, on its own branch with its own ticket, and then the door's push route can target it from your life worktree. Do not push it around the door and do not leave the commit unpushed and unexplained: name it in the ticket as waiting on the marker, then land the marker first." |
| 3. Governing contract clause | development_contract revision 1.0 blake3:2997933a83240246928cad917362b2704ff517ff1ac9fe6d2eec9dbd43a75060 clauses 11, 16, 17, 20, 41, 42, 45 |
| 4. Exact objective | Put a signed devkit-marker.json at `F:/Documents/deadlock-model-forge-bridge/devkit-marker.json` on its own branch t-prose-0006-bridge-marker with this ticket T-PROSE-0006, naming prior commits 56adea16fa03fea90b429ab0311d7b4788441db4 and c67e67612fe4d69b73c19d54f93ca406b120a2d8 as waiting on the marker, push the marker branch first through the door push route, then push the waiting branch through the door. |
| 5. Authorized repositories and workspace roots | `F:/Documents/deadlock-model-forge-bridge`, `F:/Documents/deadlock-model-forge-bridge/lives/buffy/t-prose-0006`, `F:/Documents/deadlock-model-forge-bridge/tickets/T-PROSE-0006.md`, `F:/Documents/deadlock-model-forge-bridge/devkit-marker.json`, `F:/Documents/systems_orchestration_manager` |
| 6. Permitted tools and capabilities | `read`, `list`, `search`, `prove-write`, `ticket`, `worktree`, `commit`, `push`, `hash`, `envelope`, `drift` |
| 7. Relevant source material | bridge AGENTS.md blake3:b115d41e3b6f2c902e24c745df1a1345375539a738a71fa07e586c517c0d99c9; development contract blake3:2997933a83240246928cad917362b2704ff517ff1ac9fe6d2eec9dbd43a75060; bridge ticket `F:/Documents/deadlock-model-forge-bridge/tickets/T-PROSE-0005.md`; branch t-forge-bridge-0005-landing-page-and-prose-gate head c67e67612fe4d69b73c19d54f93ca406b120a2d8; remote origin/main e74da2e0b948c8c2e01e41c81e0f147023c9f35e |
| 8. Dependencies | this ticket exists before the branch; devkit-marker.json allows the door to run with DEVKIT_ROOT=F:/Documents/deadlock-model-forge-bridge; previous bridge commits wait on the marker |
| 9. Expected changes | add `F:/Documents/deadlock-model-forge-bridge/devkit-marker.json` on branch t-prose-0006-bridge-marker at worktree `F:/Documents/deadlock-model-forge-bridge/lives/buffy/t-prose-0006/tree`; add `F:/Documents/deadlock-model-forge-bridge/tickets/T-PROSE-0006.md`; commit marker and ticket on the branch; push t-prose-0006-bridge-marker first; push t-forge-bridge-0005-landing-page-and-prose-gate second; preserve unrelated dirty and untracked bridge files |
| 10. Acceptance criteria | marker exists committed on t-prose-0006-bridge-marker and drift check is held; door runs with DEVKIT_ROOT=F:/Documents/deadlock-model-forge-bridge; ticket digest recorded; prior commits named as waiting; marker branch pushed first through door; waiting branch pushed through door; no direct git push; no commit on main |
| 11. Tests and probes | drift --check on bridge devkit-marker.json; door list with DEVKIT_ROOT=F:/Documents/deadlock-model-forge-bridge; git show and git status read-only checks; push outputs recorded |
| 12. Evidence requirements | ticket path and digest; marker path bytes digest; branch and commit hashes; drift check output; door push outputs for both branches; exact command output |
| 13. External side effects | push branch t-prose-0006-bridge-marker and branch t-forge-bridge-0005-landing-page-and-prose-gate to origin; no merge, no release, no main push |
| 14. Required human approvals | none beyond Buffy instruction; no merge to main without owner approval |
| 15. Delegation permissions | none; no subagent writes |
| 16. Known risks and unresolved matters | bridge main checkout has unrelated modified and untracked files preserved; bootstrap marker at bridge root is intermediate until the marker branch commit lands; remote rejection if any is recorded not bypassed |
| 17. Completion and refusal conditions | complete when marker branch is committed and pushed through door first and waiting branch is named and pushed through door; refuse own shell git push, commit on main, edit of unrelated bridge files, local gate edits, invented evidence |

## Evidence-surface answer recorded

Pinned family prose gate at 3dc3ae0b5bb1da5a71da1271f092dbda640a4cd4 has evidence_surface only for names matching [.-](line|out|ocr|session).txt. No ticket file rule exists. Ticket table evidence remains scanned and this gap is raised in prose-fundamentals.
