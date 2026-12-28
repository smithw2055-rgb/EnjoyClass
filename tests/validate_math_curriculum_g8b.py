"""Validate Grade 8 Spring Math (G8B, 2024/2026 SuKe Ch6-Ch11 + RenJiao NanTong mapping) curriculum JSONs,
23-concept DAG acyclicity, 16 G8B / 40 total C++ misconception tags, cross-subject physics/chem links,
tutor rules & 23 G8B coach highlight allowlists, 48+ isomorphic transfer items, and Phase 3 Aero.Math.Kit parity."""
import json
import re
from pathlib import Path


def main() -> None:
    root = Path(__file__).resolve().parent.parent
    curr = root / "packages/Aero.Math.Kit/Resources/curriculum"
    phy_curr = root / "packages/Aero.Physics.Kit/Resources/curriculum"
    chem_curr = root / "packages/Aero.Chemistry.Kit/Resources/curriculum"

    phy_g8a = json.loads((phy_curr / "core_graph_g8a.json").read_text(encoding="utf-8-sig"))
    phy_g8b = json.loads((phy_curr / "core_graph_g8b.json").read_text(encoding="utf-8-sig"))
    chem_g9a = json.loads((chem_curr / "core_graph_chem_g9a.json").read_text(encoding="utf-8-sig"))
    chem_g9b = json.loads((chem_curr / "core_graph_chem_g9b.json").read_text(encoding="utf-8-sig"))
    valid_physics_ids = {c["id"] for c in phy_g8a["concepts"]} | {c["id"] for c in phy_g8b["concepts"]}
    valid_chem_ids = {c["id"] for c in chem_g9a["concepts"]} | {c["id"] for c in chem_g9b["concepts"]}

    # 1. Validate core_graph_math_g8b.json (23 concepts, DAG, physicsLinks + chemLinks)
    graph = json.loads((curr / "core_graph_math_g8b.json").read_text(encoding="utf-8-sig"))
    concepts = {c["id"]: c for c in graph["concepts"]}
    assert len(concepts) == 23, f"Expected 23 concepts in core_graph_math_g8b.json, found {len(concepts)}"

    for c in graph["concepts"]:
        assert c.get("stdCodes"), f"Concept missing stdCodes: {c['id']}"
        assert c.get("unlockStage") in (6, 7, 8, 9, 10, 11), f"Invalid unlockStage in {c['id']}"
        assert c.get("coachId"), f"Concept missing coachId: {c['id']}"
        for p in c.get("physicsLinks", []):
            assert p["id"] in valid_physics_ids, f"Broken physicsLinkId in {c['id']}: {p['id']}"
        for ch in c.get("chemLinks", []):
            assert ch["id"] in valid_chem_ids, f"Broken chemLinkId in {c['id']}: {ch['id']}"

    adj = {cid: [] for cid in concepts}
    indeg = {cid: 0 for cid in concepts}
    for edge in graph["edges"]:
        assert edge["from"] in concepts and edge["to"] in concepts, f"Broken edge: {edge}"
        adj[edge["from"]].append(edge["to"])
        indeg[edge["to"]] += 1
    queue = [cid for cid, d in indeg.items() if d == 0]
    visited = 0
    while queue:
        u = queue.pop()
        visited += 1
        for v in adj[u]:
            indeg[v] -= 1
            if indeg[v] == 0:
                queue.append(v)
    assert visited == len(concepts), "Cycle detected in core_graph_math_g8b.json edges"

    # 2. Cross-check 16 G8B tags + 24 G8A tags == 40 total C++ MathMisconceptionTag enums
    hpp = (root / "src/math_core/include/enjoyclass/math/MathMisconceptionEngine.hpp").read_text(encoding="utf-8")
    all_cpp_tags = set(re.findall(r"\b(M_MATH_[A-Z0-9_]+)\s*=", hpp))
    g8a_graph = json.loads((curr / "core_graph_math_g8a.json").read_text(encoding="utf-8-sig"))
    g8a_tags = {t for c in g8a_graph["concepts"] for t in c.get("misconceptionTags", [])}
    g8b_tags = {t for c in graph["concepts"] for t in c.get("misconceptionTags", [])}
    assert len(g8b_tags) == 16, f"Expected 16 G8B math tags, found {len(g8b_tags)}"
    assert (g8a_tags | g8b_tags) == all_cpp_tags, f"Full-year tag mismatch: {(g8a_tags | g8b_tags) ^ all_cpp_tags}"
    assert not (g8a_tags & g8b_tags), "Overlap between G8A and G8B tags"

    # 3. Validate editions (SuKe 2024 23 sections + 4 hard gates; RenJiao 2024 NanTong mapping)
    ed_files = sorted((curr / "editions").glob("*_math_g8b.json"))
    assert len(ed_files) == 2, f"Expected 2 G8B math edition files, found {len(ed_files)}"
    for ef in ed_files:
        ed = json.loads(ef.read_text(encoding="utf-8-sig"))
        sec_count = 0
        hard_gates = 0
        covered_concepts = set()
        for ch in ed["chapters"]:
            for sec in ch.get("sections", []):
                sec_count += 1
                assert sec["conceptId"] in concepts, f"Unknown conceptId in {ef.name}: {sec['conceptId']}"
                covered_concepts.add(sec["conceptId"])
                if sec.get("hardGate"):
                    hard_gates += 1
                for tag in sec.get("targetTags", []):
                    assert tag in g8b_tags, f"Unknown targetTag in {ef.name}: {tag}"
        if ef.name == "suke_2024_math_g8b.json":
            assert sec_count == 23, f"Expected 23 sections in suke_2024_math_g8b.json, found {sec_count}"
            assert hard_gates == 4, f"Expected 4 hard-gate sections in SuKe G8B, found {hard_gates}"
            assert covered_concepts == set(concepts.keys()), "SuKe G8B must cover all 23 concepts"
        else:
            assert covered_concepts == set(concepts.keys()), f"RenJiao G8B missing concepts: {set(concepts.keys()) - covered_concepts}"

    # 4. Validate tutor_rules_math_g8b.json & C++ guardrail allowlist parity
    rules = json.loads((curr / "tutor_rules_math_g8b.json").read_text(encoding="utf-8-sig"))
    rule_tags = {r["tagId"] for r in rules["tagRules"]}
    assert rule_tags == g8b_tags, f"tutor_rules_math_g8b.json tag mismatch: {rule_tags ^ g8b_tags}"
    assert len(rules["coachHighlights"]) == 29, f"Expected 29 G8B coach highlight allowlists (23 lessons + 6 capstones), found {len(rules['coachHighlights'])}"

    guard_cpp = (root / "src/math_core/src/MathTutorGuardrail.cpp").read_text(encoding="utf-8")
    for entry in rules["coachHighlights"]:
        cid = entry["coachId"]
        assert f'"{cid}"' in guard_cpp, f"Coach {cid} missing from MathTutorGuardrail.cpp allowlist"

    # 5. Validate transfer/math_ch6..11*.json (>= 48 items, >= 3 per tag, unique pass)
    transfer_files = sorted((curr / "transfer").glob("math_ch[689]*_*.json")) + sorted((curr / "transfer").glob("math_ch1[01]_*.json"))
    assert len(transfer_files) == 5, f"Expected 5 G8B math transfer files, found {len(transfer_files)}"
    total_items = 0
    tag_counts = {t: 0 for t in g8b_tags}
    seen_ids = set()
    for tf in transfer_files:
        bank = json.loads(tf.read_text(encoding="utf-8-sig"))
        for item in bank["items"]:
            total_items += 1
            assert item["id"] not in seen_ids, f"Duplicate transfer item id: {item['id']}"
            seen_ids.add(item["id"])
            t = item["targetTag"]
            assert t in g8b_tags, f"Unknown targetTag {t} in {tf.name}"
            tag_counts[t] += 1
            pass_opts = [o for o in item["options"] if o.get("outcome") == "pass"]
            assert len(pass_opts) == 1, f"Item {item['id']} must have exactly 1 pass option"
            for o in item["options"]:
                mt = o.get("misconceptionTag")
                if mt:
                    assert mt in g8b_tags, f"Unknown misconceptionTag {mt} in {item['id']}"
                pl = o.get("physicsLinkId")
                if pl:
                    assert pl in valid_physics_ids, f"Unknown physicsLinkId {pl} in {item['id']}"
                cl = o.get("chemLinkId")
                if cl:
                    assert cl in valid_chem_ids, f"Unknown chemLinkId {cl} in {item['id']}"

    under = {t: c for t, c in tag_counts.items() if c < 3}
    assert not under, f"Math G8B tags with < 3 isomorphic transfer items: {under}"
    assert total_items >= 48, f"Expected >= 48 G8B math transfer items, got {total_items}"

    # 6. Optional Phase 3 UI parity check once MathSpringLesson.rs exists
    mkit = root / "packages/Aero.Math.Kit/src"
    phase3_msg = "G8B C++ core & JSON data verified"
    if (mkit / "MathSpringLesson.rs").exists():
        lesson_src = (mkit / "MathSpringLesson.rs").read_text(encoding="utf-8-sig")
        lesson_branches = re.findall(r"if \(index == (\d+)\) \{ return new MathSpringLesson\(", lesson_src)
        assert len(lesson_branches) == 22, f"Expected 22 explicit + 1 default = 23 MathSpringLesson records, got {len(lesson_branches)}"

        book_src = (mkit / "MathMisconceptionBook.rs").read_text(encoding="utf-8-sig")
        assert "CreateGrade8SpringCatalog" in book_src, "Missing CreateGrade8SpringCatalog in MathMisconceptionBook.rs"
        g8b_part = book_src.split("CreateGrade8SpringCatalog", 1)[1]
        ui_g8b_tags = set(re.findall(r'new MathMisconceptionEntry\("(M_MATH_[A-Z0-9_]+)"', g8b_part))
        assert ui_g8b_tags == g8b_tags, f"MathMisconceptionBook G8B UI tag mismatch: {ui_g8b_tags ^ g8b_tags}"

        for fname in [
            "MathSpringLesson.rs", "MathSpringStudyStateStore.rs",
            "MathCh6StatsProbCanvas.rs", "MathCh8ParallelogramCanvas.rs",
            "MathCh9FractionCanvas.rs", "MathCh10InverseFuncCanvas.rs", "MathCh11RadicalCanvas.rs",
        ]:
            assert (mkit / fname).exists(), f"Missing G8B Aero.Math.Kit UI source: {fname}"
        phase3_msg = "Phase 3 G8B C++, JSON & UI parity verified"

    print(
        f"validate_math_curriculum_g8b PASSED: 23 concepts (DAG), 16 G8B tags (40 total), "
        f"2 editions (SuKe + RenJiao), 29 coach highlights, {total_items} transfer items ({phase3_msg})."
    )


if __name__ == "__main__":
    main()
