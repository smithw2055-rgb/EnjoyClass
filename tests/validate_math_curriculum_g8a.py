"""Validate Grade 8 Fall Math (G8A, 2024 SuKe Ch1-Ch5 + RenJiao NanTong mapping) curriculum JSONs,
19-concept DAG acyclicity, 24 G8A / 40 total C++ misconception tags, cross-subject physics/chem links,
tutor rules & 28 coach highlight allowlists, 72+ isomorphic transfer items, and Phase 2 Aero.Math.Kit parity."""
import json
import re
from pathlib import Path


def main() -> None:
    root = Path(__file__).resolve().parent.parent
    curr = root / "packages/Aero.Math.Kit/Resources/curriculum"
    phy_curr = root / "packages/Aero.Physics.Kit/Resources/curriculum"
    chem_curr = root / "packages/Aero.Chemistry.Kit/Resources/curriculum"

    # Cross-subject valid concept IDs from Physics (G8A+G8B) and Chemistry (G9A+G9B)
    phy_g8a = json.loads((phy_curr / "core_graph_g8a.json").read_text(encoding="utf-8-sig"))
    phy_g8b = json.loads((phy_curr / "core_graph_g8b.json").read_text(encoding="utf-8-sig"))
    chem_g9a = json.loads((chem_curr / "core_graph_chem_g9a.json").read_text(encoding="utf-8-sig"))
    valid_physics_ids = {c["id"] for c in phy_g8a["concepts"]} | {c["id"] for c in phy_g8b["concepts"]}
    valid_chem_ids = {c["id"] for c in chem_g9a["concepts"]}

    # 1. Validate core_graph_math_g8a.json (19 concepts, DAG, physicsLinks + chemLinks)
    graph = json.loads((curr / "core_graph_math_g8a.json").read_text(encoding="utf-8-sig"))
    concepts = {c["id"]: c for c in graph["concepts"]}
    assert len(concepts) == 19, f"Expected 19 concepts in core_graph_math_g8a.json, found {len(concepts)}"

    for c in graph["concepts"]:
        assert c.get("stdCodes"), f"Concept missing stdCodes: {c['id']}"
        assert c.get("unlockStage") in (1, 2, 3, 4, 5), f"Invalid unlockStage in {c['id']}"
        assert c.get("coachId"), f"Concept missing coachId: {c['id']}"
        for p in c.get("physicsLinks", []):
            assert p["id"] in valid_physics_ids, f"Broken physicsLinkId in {c['id']}: {p['id']}"
        for ch in c.get("chemLinks", []):
            assert ch["id"] in valid_chem_ids, f"Broken chemLinkId in {c['id']}: {ch['id']}"

    # Verify DAG acyclicity via Kahn's algorithm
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
    assert visited == len(concepts), "Cycle detected in core_graph_math_g8a.json edges"

    # 2. Cross-check 24 G8A tags subset of 40 total C++ MathMisconceptionTag enums
    hpp = (root / "src/math_core/include/enjoyclass/math/MathMisconceptionEngine.hpp").read_text(encoding="utf-8")
    all_cpp_tags = set(re.findall(r"\b(M_MATH_[A-Z0-9_]+)\s*=", hpp))
    graph_tags = {t for c in graph["concepts"] for t in c.get("misconceptionTags", [])}
    assert len(all_cpp_tags) == 40, f"Expected 40 total C++ math tags (24 G8A + 16 G8B), found {len(all_cpp_tags)}"
    assert len(graph_tags) == 24, f"Expected 24 G8A math tags, found {len(graph_tags)}"
    assert graph_tags.issubset(all_cpp_tags), f"G8A tags missing from C++ enum: {graph_tags - all_cpp_tags}"
    g8a_tags = graph_tags

    # 3. Validate editions (SuKe 2024 19 sections + 5 hard gates; RenJiao 2024 NanTong mapping)
    ed_files = sorted((curr / "editions").glob("*_math_g8a.json"))
    assert len(ed_files) == 2, f"Expected 2 G8A math edition files, found {len(ed_files)}"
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
                    assert tag in g8a_tags, f"Unknown targetTag in {ef.name}: {tag}"
        if ef.name == "suke_2024_math_g8a.json":
            assert sec_count == 19, f"Expected 19 sections in suke_2024_math_g8a.json, found {sec_count}"
            assert hard_gates == 5, f"Expected 5 hard-gate sections in SuKe G8A, found {hard_gates}"
            assert covered_concepts == set(concepts.keys()), "SuKe G8A must cover all 19 concepts"
        else:
            assert covered_concepts == set(concepts.keys()), f"RenJiao G8A missing concepts: {set(concepts.keys()) - covered_concepts}"

    # 4. Validate tutor_rules_math_g8a.json & C++ guardrail allowlist parity
    rules = json.loads((curr / "tutor_rules_math_g8a.json").read_text(encoding="utf-8-sig"))
    rule_tags = {r["tagId"] for r in rules["tagRules"]}
    assert rule_tags == g8a_tags, f"tutor_rules_math_g8a.json tag mismatch: {rule_tags ^ g8a_tags}"
    assert len(rules["coachHighlights"]) == 28, f"Expected 28 G8A coach highlight allowlists (19 lessons + 9 models), found {len(rules['coachHighlights'])}"
    assert len(rules.get("outOfScopeSyllabusKeywords", [])) >= 10, "Missing outOfScopeSyllabusKeywords"

    guard_cpp = (root / "src/math_core/src/MathTutorGuardrail.cpp").read_text(encoding="utf-8")
    for entry in rules["coachHighlights"]:
        cid = entry["coachId"]
        assert f'"{cid}"' in guard_cpp, f"Coach {cid} missing from MathTutorGuardrail.cpp allowlist"

    # 5. Validate transfer/math_ch1..5*.json (>= 72 items, >= 3 per tag, unique pass, valid cross-subject links)
    transfer_files = sorted((curr / "transfer").glob("math_ch[1-5]_*.json"))
    assert len(transfer_files) == 5, f"Expected 5 G8A math transfer files, found {len(transfer_files)}"
    total_items = 0
    tag_counts = {t: 0 for t in g8a_tags}
    seen_ids = set()
    for tf in transfer_files:
        bank = json.loads(tf.read_text(encoding="utf-8-sig"))
        for item in bank["items"]:
            total_items += 1
            assert item["id"] not in seen_ids, f"Duplicate transfer item id: {item['id']}"
            seen_ids.add(item["id"])
            t = item["targetTag"]
            assert t in g8a_tags, f"Unknown targetTag {t} in {tf.name}"
            tag_counts[t] += 1
            pass_opts = [o for o in item["options"] if o.get("outcome") == "pass"]
            assert len(pass_opts) == 1, f"Item {item['id']} must have exactly 1 pass option"
            for o in item["options"]:
                mt = o.get("misconceptionTag")
                if mt:
                    assert mt in g8a_tags, f"Unknown misconceptionTag {mt} in {item['id']}"
                pl = o.get("physicsLinkId")
                if pl:
                    assert pl in valid_physics_ids, f"Unknown physicsLinkId {pl} in {item['id']}"
                cl = o.get("chemLinkId")
                if cl:
                    assert cl in valid_chem_ids, f"Unknown chemLinkId {cl} in {item['id']}"

    under = {t: c for t, c in tag_counts.items() if c < 3}
    assert not under, f"Math G8A tags with < 3 isomorphic transfer items: {under}"
    assert total_items >= 72, f"Expected >= 72 G8A math transfer items, got {total_items}"

    # 6. Optional Phase 2 UI parity check once Aero.Math.Kit/aero-package.json exists
    mkit_pkg = root / "packages/Aero.Math.Kit/aero-package.json"
    phase2_msg = "Phase 1 data & C++ core verified"
    if mkit_pkg.exists():
        mkit = root / "packages/Aero.Math.Kit/src"
        lesson_src = (mkit / "MathFallLesson.rs").read_text(encoding="utf-8-sig")
        lesson_branches = re.findall(r"if \(index == (\d+)\) \{ return new MathFallLesson\(", lesson_src)
        assert len(lesson_branches) == 18, f"Expected 18 explicit + 1 default = 19 MathFallLesson records, got {len(lesson_branches)}"
        cap_branches = re.findall(r'if \(index == (\d+)\) \{ return "', lesson_src)
        assert len(cap_branches) >= 8, f"Expected >= 8 explicit + 1 default = 9 MathG8ACapstone records, got {len(cap_branches)}"

        book_src = (mkit / "MathMisconceptionBook.rs").read_text(encoding="utf-8-sig")
        g8a_book_part = book_src.split("CreateGrade8SpringCatalog", 1)[0]
        ui_book_tags = set(re.findall(r'new MathMisconceptionEntry\("(M_MATH_[A-Z0-9_]+)"', g8a_book_part))
        assert ui_book_tags == g8a_tags, f"MathMisconceptionBook G8A UI tag mismatch: {ui_book_tags ^ g8a_tags}"

        for fname in [
            "MathCoreClient.rs", "MathStudyStateStore.rs", "MathFallLesson.rs",
            "MathMisconceptionBook.rs", "MathDiagramStage.rs", "StepReasoningPanel.rs",
            "MathCh1TriangleCanvas.rs", "MathCh2RealCanvas.rs", "MathCh3PythagorasCanvas.rs",
            "MathCh4CoordCanvas.rs", "MathCh5LinearFuncCanvas.rs",
        ]:
            assert (mkit / fname).exists(), f"Missing Aero.Math.Kit UI source: {fname}"
        phase2_msg = "Phase 1 + Phase 2 Aero.Math.Kit UI parity verified"

    print(
        f"validate_math_curriculum_g8a PASSED: 19 concepts (DAG), 24 G8A / 40 total tags, "
        f"2 editions (SuKe + RenJiao), 28 coach highlight allowlists, {total_items} transfer items ({phase2_msg})."
    )


if __name__ == "__main__":
    main()
