"""Derive the bones no rule answers, and write them as a rule set the porter can show as a decision.

The decision set is the two-side bind: the mod rig's bones (`werewolf_werewolf_model.dmx`, 209 of them) offered to
the hero rig's bones (`hornet`, 63), by `forge.bonerules.learn` over the identity mapping and then
`forge.bonerules.suggest`. The counts must match `reports/steps/chain/bind-facts.json` (209 sources, 35 MAPPED,
174 unmatched); a mismatch is a refusal, not a rewritten file.
"""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path

FORGE = Path("C:/Users/ala/Documents/deadlock-model-forge")

# A side or a version suffix on a mod bone is not identity: `hand_L` on one rig and `hand_L` on the other are the
# same bone, and `spine_0` carries its number on both. A rule that strips those tokens is named in the evidence,
# so an offer never appears without the sentence that produced it.
SIDE = re.compile(r"_(L|R|l|r)$")
VERSION = re.compile(r"(_\d+)+$")


def offer(name: str, targets: list[str], sources: int, rules: int) -> dict:
    """The hero bone a row offers, with the sentence that produced it. No offer is invented."""
    held = set(targets)
    if name in held:
        return {
            "bone": name,
            "target": name,
            "offer_rule": "same-name",
            "proposed_state": "MAPPED",
            "evidence": (
                f"mod side ({sources} bones) and hero rig ({len(targets)} bones) both carry a bone named `{name}`; "
                f"the learned table's {rules} rules did not carry it, the name itself does"
            ),
        }
    for rule, strip in (("side-stripped", SIDE), ("version-stripped", VERSION)):
        base = strip.sub("", name)
        if base != name and base in held:
            return {
                "bone": name,
                "target": base,
                "offer_rule": rule,
                "proposed_state": "MAPPED",
                "evidence": (
                    f"`{name}` on the mod side reduces to `{base}` by {rule} below, and the hero rig carries "
                    f"`{base}`; the learned table's {rules} rules did not carry it"
                ),
            }
    return {
        "bone": name,
        "target": "",
        "offer_rule": "none",
        "proposed_state": "EXTRA",
        "evidence": (
            f"mod side ({sources} bones) offered to the hero rig ({len(targets)} bones): no same-name and no "
            f"side- or version-stripped match, and none of {rules} learned rules matched it, so its weights "
            "would fold onto a mapped parent (extra_policy FOLD) unless you mark it IGNORED"
        ),
    }
BRIDGE = Path("F:/Documents/deadlock-model-forge-bridge")
HERO = BRIDGE / "reports/steps/chain/hornet/models/heroes_staging/hornet_v3/hornet.vmdl"
MOD = Path("F:/mods/weref_content/models/heroes_wip/werewolf/werewolf.vmdl")
FACTS = BRIDGE / "reports/steps/chain/bind-facts.json"
OUT = BRIDGE / "reports/steps/chain/unmapped-rules.json"


def main() -> int:
    sys.path.insert(0, str(FORGE))
    from forge import bonerules, live

    facts = json.loads(FACTS.read_text(encoding="utf-8"))
    expected = facts["map"]["states"]
    targets = live.model_bone_names(HERO.read_text(encoding="utf-8", errors="replace"))
    sources = live.model_bone_names(MOD.read_text(encoding="utf-8", errors="replace"))
    rules = bonerules.learn({name: name for name in targets})
    suggestions = bonerules.suggest(rules, sources, list(targets))
    mapped = [name for name in sources if name in suggestions]
    unmapped = [name for name in sources if name not in suggestions]
    if len(sources) != facts["map"]["sources"] or len(mapped) != expected["MAPPED"]:
        print(
            "REFUSED rule-set-counts-differ:",
            len(sources),
            len(mapped),
            "against",
            facts["map"]["sources"],
            expected["MAPPED"],
        )
        return 1
    rows = [offer(name, targets, len(sources), len(rules)) for name in unmapped]
    payload = {
        "schema": "bridge.rule-set/2",
        "hero": "hero_hornet",
        "mod": "weref_content/werewolf",
        "source": "reports/steps/chain/bind-facts.json",
        "model": "F:/mods/weref_content/models/heroes_wip/werewolf/werewolf.vmdl",
        "rules": len(rules),
        "sources": len(sources),
        "targets": len(targets),
        "mapped": len(mapped),
        "count": len(rows),
        "code": "OK",
        "rows": rows,
    }
    OUT.write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8")
    print("rule-set", len(rows), "rows of", len(sources), "mod bones; mapped", len(mapped))
    print("offers", sum(1 for row in rows if row["target"]), "of", len(rows), "rows")
    print("first:", [row["bone"] for row in rows[:5]])
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
