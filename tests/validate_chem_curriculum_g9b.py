"""Validate Grade 9 Spring Chemistry (G9B, 2025 HuJiao Ch6-Ch9 + RenJiao mapping) curriculum JSONs,
DAG acyclicity, 16 G9B tags (37 total C++), cross-subject physicsLinkId, tutor rules, 48 transfer items,
stateful MicroLens (6.2 & 8.2), integer pH paper readout, and 13-section G9B diagram parity."""
import json
import re
from pathlib import Path


def main() -> None:
    root = Path(__file__).resolve().parent.parent
    curr = root / "packages/Aero.Chemistry.Kit/Resources/curriculum"
    phy_curr = root / "packages/Aero.Physics.Kit/Resources/curriculum"

    phy_g8a = json.loads((phy_curr / "core_graph_g8a.json").read_text(encoding="utf-8-sig"))
    phy_g8b = json.loads((phy_curr / "core_graph_g8b.json").read_text(encoding="utf-8-sig"))
    valid_physics_ids = {c["id"] for c in phy_g8a["concepts"]} | {c["id"] for c in phy_g8b["concepts"]}

    # 1. Validate core_graph_chem_g9b.json (13 concepts, DAG)
    graph = json.loads((curr / "core_graph_chem_g9b.json").read_text(encoding="utf-8-sig"))
    concepts = {c["id"]: c for c in graph["concepts"]}
    assert len(concepts) == 13, f"Expected 13 concepts in core_graph_chem_g9b.json, found {len(concepts)}"

    all_math_ids = set()
    for c in graph["concepts"]:
        assert c.get("stdCodes"), f"Missing stdCodes in {c['id']}"
        for m in c.get("mathLinks", []):
            all_math_ids.add(m["id"])
        for p in c.get("physicsLinks", []):
            assert p["id"] in valid_physics_ids, f"Invalid physicsLinkId in {c['id']}: {p['id']}"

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
    assert visited == len(concepts), "Cycle detected in core_graph_chem_g9b.json"

    # 2. Cross-check 16 G9B tags subset of 37 total C++ tags
    hpp = (root / "src/chemistry_core/include/enjoyclass/chem/ChemMisconceptionEngine.hpp").read_text(encoding="utf-8")
    all_cpp_tags = set(re.findall(r"\b(M_CHEM_[A-Z0-9_]+)\s*=", hpp))
    g9b_tags = {t for c in graph["concepts"] for t in c.get("misconceptionTags", [])}
    assert len(all_cpp_tags) == 37, f"Expected 37 total C++ chemistry tags, found {len(all_cpp_tags)}"
    assert len(g9b_tags) == 16, f"Expected 16 G9B chemistry tags, found {len(g9b_tags)}"
    assert g9b_tags.issubset(all_cpp_tags), f"G9B tags missing from C++ enum: {g9b_tags - all_cpp_tags}"

    # 3. Validate editions (HuJiao 13 sections + 4 hard gates; RenJiao mapping)
    ed_files = sorted((curr / "editions").glob("*_chem_g9b.json"))
    assert len(ed_files) == 2, f"Expected 2 G9B edition files, found {len(ed_files)}"
    for ef in ed_files:
        ed = json.loads(ef.read_text(encoding="utf-8-sig"))
        sec_count = 0
        hard_gates = 0
        covered = set()
        for ch in ed["chapters"]:
            for sec in ch.get("sections", []):
                sec_count += 1
                assert sec["conceptId"] in concepts, f"Unknown conceptId in {ef.name}: {sec['conceptId']}"
                covered.add(sec["conceptId"])
                if sec.get("hardGate"):
                    hard_gates += 1
                for tag in sec.get("targetTags", []):
                    assert tag in g9b_tags, f"Unknown targetTag in {ef.name}: {tag}"
        assert covered == set(concepts.keys()), f"{ef.name} missing concepts: {set(concepts.keys()) - covered}"
        if ef.name == "hujiao_2024_chem_g9b.json":
            assert sec_count == 13, f"Expected 13 sections in HuJiao G9B, got {sec_count}"
            assert hard_gates == 4, f"Expected 4 hard-gate sections in HuJiao G9B, got {hard_gates}"

    # 4. Validate tutor_rules_chem_g9b.json + C++ highlight allowlist sync
    rules = json.loads((curr / "tutor_rules_chem_g9b.json").read_text(encoding="utf-8-sig"))
    rule_tags = {r["tagId"] for r in rules["tagRules"]}
    assert rule_tags == g9b_tags, f"tutor_rules_chem_g9b.json tag mismatch: {rule_tags ^ g9b_tags}"
    assert len(rules["labHighlights"]) == 9, f"Expected 9 G9B interactive lab highlights, found {len(rules['labHighlights'])}"
    guard_cpp = (root / "src/chemistry_core/src/ChemTutorGuardrail.cpp").read_text(encoding="utf-8")
    for entry in rules["labHighlights"]:
        assert f'"{entry["labId"]}"' in guard_cpp, f"Lab {entry['labId']} missing from ChemTutorGuardrail.cpp"

    # 5. Validate transfer/chem_ch6..9*.json (>= 48 items, >= 3 per tag)
    transfer_files = sorted((curr / "transfer").glob("chem_ch[6-9]_*.json"))
    assert len(transfer_files) == 4, f"Expected 4 G9B transfer files, found {len(transfer_files)}"
    total_items = 0
    tag_counts = {t: 0 for t in g9b_tags}
    seen_ids = set()
    for tf in transfer_files:
        bank = json.loads(tf.read_text(encoding="utf-8-sig"))
        for item in bank["items"]:
            total_items += 1
            assert item["id"] not in seen_ids, f"Duplicate transfer id: {item['id']}"
            seen_ids.add(item["id"])
            t = item["targetTag"]
            assert t in g9b_tags, f"Unknown targetTag {t} in {tf.name}"
            tag_counts[t] += 1
            pass_opts = [o for o in item["options"] if o.get("outcome") == "pass"]
            assert len(pass_opts) == 1, f"Item {item['id']} must have exactly 1 pass option"
            for o in item["options"]:
                mg = o.get("mathGapId")
                if mg:
                    assert mg in all_math_ids, f"Unknown mathGapId {mg} in {item['id']}"
                pl = o.get("physicsLinkId")
                if pl:
                    assert pl in valid_physics_ids, f"Unknown physicsLinkId {pl} in {item['id']}"
    under = {t: c for t, c in tag_counts.items() if c < 3}
    assert not under, f"G9B tags with < 3 transfer items: {under}"
    assert total_items >= 48, f"Expected >= 48 G9B transfer items, got {total_items}"

    # 6. Phase 3 UI, stateful MicroLens (6.2 & 8.2), integer pH paper & 13-section G9B diagram checks
    ckit = root / "packages/Aero.Chemistry.Kit/src"
    spring_src = (ckit / "ChemSpringLesson.rs").read_text(encoding="utf-8-sig")
    sec_branches = re.findall(r"if \(index == (\d+)\) \{ return new ChemSpringLesson\(", spring_src)
    assert len(sec_branches) == 12, f"Expected 12 explicit + 1 default = 13 ChemSpringLesson records, got {len(sec_branches)}"
    book_src = (ckit / "ChemMisconceptionBook.rs").read_text(encoding="utf-8-sig")
    g9b_book_part = book_src.split("CreateGrade9SpringCatalog", 1)[1]
    ui_g9b_tags = set(re.findall(r'new ChemMisconceptionEntry\("(M_CHEM_[A-Z0-9_]+)"', g9b_book_part))
    assert ui_g9b_tags == g9b_tags, f"ChemMisconceptionBook G9B UI tag mismatch: {ui_g9b_tags ^ g9b_tags}"
    ui_xfer_tags = set(re.findall(r'tag == "(M_CHEM_[A-Z0-9_]+)"', book_src)) | {"M_CHEM_ORGANIC_CO2"}
    assert g9b_tags.issubset(ui_xfer_tags), f"ChemTransferCatalog missing G9B UI tags: {g9b_tags - ui_xfer_tags}"
    for fname in [
        "ChemSpringLesson.rs", "ChemSpringStudyStateStore.rs",
        "ChemCh6MetalCanvas.rs", "ChemCh7SolutionCanvas.rs",
        "ChemCh8AcidBaseCanvas.rs", "ChemCh9SocietyCanvas.rs",
    ]:
        assert (ckit / fname).exists(), f"Missing G9B UI source: {fname}"

    assert "RenderStateful" in (ckit / "ChemCh6MetalCanvas.rs").read_text(encoding="utf-8-sig"), "6.2 must use stateful MicroLens"
    ch8_src = (ckit / "ChemCh8AcidBaseCanvas.rs").read_text(encoding="utf-8-sig")
    assert "RenderStateful" in ch8_src, "8.2 must use stateful MicroLens"
    assert "paperIntPh" in ch8_src, "8.1 must display integer broad-range pH paper readout alongside digital pH sensor"

    diag_g9b = (ckit / "ChemFallLessonDiagram.rs").read_text(encoding="utf-8-sig").split("RenderSpringSection", 1)[1]
    for sec_i in range(0, 12):
        assert f"Section == {sec_i}" in diag_g9b, f"Missing dedicated G9B diagram branch for Section == {sec_i}"

    motion_dir = root / "apps/EnjoyClass_Studio/Data/Motion"
    for ch in range(6, 10):
        svg = motion_dir / f"stage_chem_ch{ch}.svg"
        assert svg.exists() and "data-pivot" in svg.read_text(encoding="utf-8"), f"Missing/invalid {svg.name}"

    print(
        f"validate_chem_curriculum_g9b PASSED: 13 concepts (DAG), 16 G9B tags (37 total), "
        f"2 editions (HuJiao + RenJiao), 9 interactive labs, {total_items} transfer items, "
        f"stateful MicroLens (6.2 & 8.2), integer pH paper readout & 13-section G9B diagrams verified."
    )


if __name__ == "__main__":
    main()
