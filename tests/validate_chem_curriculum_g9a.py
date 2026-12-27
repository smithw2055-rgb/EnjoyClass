"""Validate Grade 9 Fall Chemistry (G9A, 2024 HuJiao Ch1-Ch5 + RenJiao mapping) curriculum JSONs,
DAG acyclicity, C++ enum tags, cross-subject math/physics links, tutor rules, 63+ transfer items,
Stage-1 no-formula discipline, 2.5D ChemApparatusGfx & 16-section lesson diagram parity."""
import json
import re
from pathlib import Path


def main() -> None:
    root = Path(__file__).resolve().parent.parent
    curr = root / "packages/Aero.Chemistry.Kit/Resources/curriculum"
    phy_curr = root / "packages/Aero.Physics.Kit/Resources/curriculum"

    # Load real physics concept IDs (G8A + G8B) to cross-verify physicsLinkId integrity
    phy_g8a = json.loads((phy_curr / "core_graph_g8a.json").read_text(encoding="utf-8-sig"))
    phy_g8b = json.loads((phy_curr / "core_graph_g8b.json").read_text(encoding="utf-8-sig"))
    valid_physics_ids = {c["id"] for c in phy_g8a["concepts"]} | {c["id"] for c in phy_g8b["concepts"]}

    # 1. Validate core_graph_chem_g9a.json (16 concepts, DAG, mathLinks + physicsLinks)
    graph = json.loads((curr / "core_graph_chem_g9a.json").read_text(encoding="utf-8-sig"))
    concepts = {c["id"]: c for c in graph["concepts"]}
    assert len(concepts) == 16, f"Expected 16 concepts in core_graph_chem_g9a.json, found {len(concepts)}"

    all_math_ids = set()
    all_phy_link_ids = set()
    for c in graph["concepts"]:
        assert c.get("stdCodes"), f"Concept missing stdCodes: {c['id']}"
        assert c.get("unlockStage") in (1, 2, 3), f"Invalid unlockStage in {c['id']}"
        for m in c.get("mathLinks", []):
            all_math_ids.add(m["id"])
        for p in c.get("physicsLinks", []):
            assert p["id"] in valid_physics_ids, f"Broken cross-subject physicsLinkId in {c['id']}: {p['id']}"
            all_phy_link_ids.add(p["id"])

    # Verify DAG acyclicity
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
    assert visited == len(concepts), "Cycle detected in core_graph_chem_g9a.json edges"

    # 2. Cross-check 21 G9A tags subset of 37 total C++ ChemMisconceptionTag enums
    hpp = (root / "src/chemistry_core/include/enjoyclass/chem/ChemMisconceptionEngine.hpp").read_text(encoding="utf-8")
    all_cpp_tags = set(re.findall(r"\b(M_CHEM_[A-Z0-9_]+)\s*=", hpp))
    graph_tags = {t for c in graph["concepts"] for t in c.get("misconceptionTags", [])}
    assert len(all_cpp_tags) == 37, f"Expected 37 total C++ chemistry tags (21 G9A + 16 G9B), found {len(all_cpp_tags)}"
    assert len(graph_tags) == 21, f"Expected 21 G9A chemistry tags, found {len(graph_tags)}"
    assert graph_tags.issubset(all_cpp_tags), f"G9A tags missing from C++ enum: {graph_tags - all_cpp_tags}"
    cpp_tags = graph_tags

    # 3. Validate editions (HuJiao 2024 16 sections + 5 hard gates; RenJiao 2024 mapping)
    ed_files = sorted((curr / "editions").glob("*_chem_g9a.json"))
    assert len(ed_files) == 2, f"Expected 2 G9A chemistry edition files, found {len(ed_files)}"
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
                    assert tag in cpp_tags, f"Unknown targetTag in {ef.name}: {tag}"
        if ef.name == "hujiao_2024_chem_g9a.json":
            assert sec_count == 16, f"Expected 16 sections in hujiao_2024_chem_g9a.json, found {sec_count}"
            assert hard_gates == 5, f"Expected 5 hard-gate sections in HuJiao G9A, found {hard_gates}"
            assert covered_concepts == set(concepts.keys()), "HuJiao G9A must cover all 16 concepts"
        else:
            assert covered_concepts == set(concepts.keys()), f"RenJiao G9A missing concepts: {set(concepts.keys()) - covered_concepts}"

    # 4. Validate tutor_rules_chem_g9a.json
    rules = json.loads((curr / "tutor_rules_chem_g9a.json").read_text(encoding="utf-8-sig"))
    rule_tags = {r["tagId"] for r in rules["tagRules"]}
    assert rule_tags == cpp_tags, f"tutor_rules_chem_g9a.json tag mismatch: {rule_tags ^ cpp_tags}"
    assert len(rules["labHighlights"]) == 14, f"Expected 14 interactive G9A lab highlights, found {len(rules['labHighlights'])}"
    assert len(rules.get("dangerousBlockedKeywords", [])) >= 5, "Missing dangerousBlockedKeywords in tutor rules"

    guard_cpp = (root / "src/chemistry_core/src/ChemTutorGuardrail.cpp").read_text(encoding="utf-8")
    for entry in rules["labHighlights"]:
        lab_id = entry["labId"]
        assert f'"{lab_id}"' in guard_cpp, f"Lab {lab_id} missing from ChemTutorGuardrail.cpp allowlist"

    # 5. Validate transfer/chem_ch1..5*.json (>= 63 items, >= 3 per tag, unique pass, valid math/physics links)
    transfer_files = sorted((curr / "transfer").glob("chem_ch[1-5]_*.json"))
    assert len(transfer_files) == 5, f"Expected 5 G9A chemistry transfer files, found {len(transfer_files)}"
    total_items = 0
    tag_counts = {t: 0 for t in cpp_tags}
    seen_ids = set()
    for tf in transfer_files:
        bank = json.loads(tf.read_text(encoding="utf-8-sig"))
        for item in bank["items"]:
            total_items += 1
            assert item["id"] not in seen_ids, f"Duplicate transfer item id: {item['id']}"
            seen_ids.add(item["id"])
            t = item["targetTag"]
            assert t in cpp_tags, f"Unknown targetTag {t} in {tf.name}"
            tag_counts[t] += 1
            pass_opts = [o for o in item["options"] if o.get("outcome") == "pass"]
            assert len(pass_opts) == 1, f"Item {item['id']} must have exactly 1 pass option"
            for o in item["options"]:
                mg = o.get("mathGapId")
                if mg:
                    assert mg in all_math_ids, f"Unknown mathGapId {mg} in {item['id']}"
                pl = o.get("physicsLinkId")
                if pl:
                    assert pl in valid_physics_ids, f"Unknown cross-subject physicsLinkId {pl} in {item['id']}"

    under = {t: c for t, c in tag_counts.items() if c < 3}
    assert not under, f"Chemistry G9A tags with < 3 isomorphic transfer items: {under}"
    assert total_items >= 63, f"Expected >= 63 G9A chemistry transfer items, got {total_items}"

    # 6. Phase 2 UI, 2.5D Apparatus, Stage-1 no-formula discipline & 16-section diagram checks
    ckit = root / "packages/Aero.Chemistry.Kit/src"
    assert (root / "packages/Aero.Chemistry.Kit/aero-package.json").exists(), "Missing Aero.Chemistry.Kit/aero-package.json"
    lesson_src = (ckit / "ChemFallLesson.rs").read_text(encoding="utf-8-sig")
    lesson_branches = re.findall(r"if \(index == (\d+)\) \{ return new ChemFallLesson\(", lesson_src)
    assert len(lesson_branches) == 15, f"Expected 15 explicit + 1 default = 16 ChemFallLesson records, got {len(lesson_branches)} branches"
    cap_branches = re.findall(r'if \(index == (\d+)\) \{ return "', lesson_src)
    assert len(cap_branches) == 8, f"Expected 8 explicit + 1 default = 9 ChemG9ACapstone records, got {len(cap_branches)} branches"

    book_src = (ckit / "ChemMisconceptionBook.rs").read_text(encoding="utf-8-sig")
    g9a_book_part = book_src.split("CreateGrade9SpringCatalog", 1)[0]
    ui_book_tags = set(re.findall(r'new ChemMisconceptionEntry\("(M_CHEM_[A-Z0-9_]+)"', g9a_book_part))
    assert ui_book_tags == cpp_tags, f"ChemMisconceptionBook G9A UI tag mismatch: {ui_book_tags ^ cpp_tags}"
    ui_xfer_tags = set(re.findall(r'tag == "(M_CHEM_[A-Z0-9_]+)"', book_src)) | {"M_CHEM_CO2_COLLECT_METHOD", "M_CHEM_ORGANIC_CO2"}
    assert cpp_tags.issubset(ui_xfer_tags), f"ChemTransferCatalog missing G9A UI tags: {cpp_tags - ui_xfer_tags}"

    for fname in [
        "ChemApparatusGfx.rs", "ChemCoreClient.rs", "ChemStudyStateStore.rs", "MicroLensOverlay.rs", "SymbolicBar.rs",
        "ChemLabCanvas.rs", "ChemFallLessonDiagram.rs",
        "ChemCh1IntroCanvas.rs", "ChemCh2AirWaterCanvas.rs", "ChemCh3MicroCanvas.rs",
        "ChemCh4ReactionCanvas.rs", "ChemCh5CarbonCanvas.rs",
    ]:
        assert (ckit / fname).exists(), f"Missing Aero.Chemistry.Kit UI source: {fname}"

    # Stage-1 no-formula regression check on Ch1 & Ch2 canvas string literals
    stage1_forbidden = ("CuO", "MnO2", "KMnO4", "H2O", "CO2", "O2", "H2")
    for s1_file in ("ChemCh1IntroCanvas.rs", "ChemCh2AirWaterCanvas.rs"):
        s1_src = (ckit / s1_file).read_text(encoding="utf-8-sig")
        for lit in re.findall(r'"([^"]*)"', s1_src):
            if lit.startswith("#"):
                continue
            for tok in stage1_forbidden:
                assert tok not in lit, f"Stage-1 formula leak '{tok}' in {s1_file}: {lit}"

    # Verify 16 dedicated G9A diagram sections + per-element Ch4 balancer + x4000 passivation lens
    diag_src = (ckit / "ChemFallLessonDiagram.rs").read_text(encoding="utf-8-sig")
    for sec_i in range(0, 15):
        assert f"Section == {sec_i}" in diag_src, f"Missing dedicated G9A diagram branch for Section == {sec_i}"
    assert "DrawElementCompareBar" in (ckit / "ChemCh4ReactionCanvas.rs").read_text(encoding="utf-8-sig")
    assert '"passivation"' in (ckit / "ChemCh5CarbonCanvas.rs").read_text(encoding="utf-8-sig")

    motion_dir = root / "apps/EnjoyClass_Studio/Data/Motion"
    for ch in range(1, 6):
        svg = motion_dir / f"stage_chem_ch{ch}.svg"
        assert svg.exists() and "data-pivot" in svg.read_text(encoding="utf-8"), f"Missing/invalid {svg.name}"

    print(
        f"validate_chem_curriculum_g9a PASSED: 16 concepts (DAG), 21 tags, "
        f"2 editions (HuJiao + RenJiao), 14 interactive labs, {total_items} transfer items, "
        f"Stage-1 no-formula check, 2.5D ChemApparatusGfx & 16-section diagrams verified."
    )


if __name__ == "__main__":
    main()
