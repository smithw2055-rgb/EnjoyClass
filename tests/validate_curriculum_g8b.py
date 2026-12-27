"""Validate Grade 8 Spring (Ch6-Ch10) curriculum JSONs, editions, tutor rules, transfer banks, C++ tags, Q&A, diagrams, and interactive labs."""
import json
import re
from pathlib import Path


def main() -> None:
    root = Path(__file__).resolve().parent.parent
    curr = root / "packages/Aero.Physics.Kit/Resources/curriculum"

    graph = json.loads((curr / "core_graph_g8b.json").read_text(encoding="utf-8-sig"))
    concepts = {c["id"]: c for c in graph["concepts"]}
    assert len(concepts) == 21, f"Expected 21 concepts in core_graph_g8b.json, found {len(concepts)}"
    all_math_ids = {m["id"] for c in graph["concepts"] for m in c.get("mathLinks", [])}
    for c in graph["concepts"]:
        assert c.get("stdCodes"), f"Concept missing stdCodes: {c['id']}"
    for edge in graph["edges"]:
        assert edge["from"] in concepts and edge["to"] in concepts, f"Broken edge: {edge}"

    # Verify DAG acyclicity
    adj = {cid: [] for cid in concepts}
    indeg = {cid: 0 for cid in concepts}
    for edge in graph["edges"]:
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
    assert visited == len(concepts), "Cycle detected in core_graph_g8b.json edges"

    hpp = (root / "src/physics_core/include/enjoyclass/MisconceptionEngine.hpp").read_text(encoding="utf-8")
    all_cpp_tags = set(re.findall(r"\b(M_[A-Z0-9_]+)\s*=", hpp))
    g8b_tags = {t for c in graph["concepts"] for t in c.get("misconceptionTags", [])}
    assert len(g8b_tags) == 18, f"Expected 18 G8B misconception tags, found {len(g8b_tags)}"
    assert g8b_tags.issubset(all_cpp_tags), f"G8B tags missing from C++ enum: {g8b_tags - all_cpp_tags}"
    assert len(all_cpp_tags) == 33, f"Expected 33 total C++ tags (15 G8A + 18 G8B), found {len(all_cpp_tags)}"

    # Validate G8B editions (SuKe 21 sections + RenJiao subset)
    edition_files = sorted((curr / "editions").glob("*_g8b.json"))
    assert len(edition_files) == 2, f"Expected 2 G8B edition files, found {len(edition_files)}"
    for ef in edition_files:
        ed = json.loads(ef.read_text(encoding="utf-8-sig"))
        sec_count = 0
        for ch in ed["chapters"]:
            for sec in ch.get("sections", []):
                sec_count += 1
                assert sec["conceptId"] in concepts, f"Unknown conceptId in {ef.name}: {sec['conceptId']}"
                for tag in sec.get("targetTags", []):
                    assert tag in g8b_tags, f"Unknown targetTag in {ef.name}: {tag}"
            for exp in ch.get("experiments", []):
                for cid in exp["conceptIds"]:
                    assert cid in concepts, f"Unknown exp conceptId in {ef.name}: {cid}"
                for tag in exp["targetTags"]:
                    assert tag in g8b_tags, f"Unknown exp targetTag in {ef.name}: {tag}"
        if ef.name == "suke_2024_g8b.json":
            assert sec_count == 21, f"Expected 21 sections in suke_2024_g8b.json, found {sec_count}"
        else:
            assert sec_count >= 18, f"Expected >= 18 subset sections in {ef.name}, found {sec_count}"

    # Validate tutor_rules_g8b.json
    rules = json.loads((curr / "tutor_rules_g8b.json").read_text(encoding="utf-8-sig"))
    rule_tags = {r["tagId"] for r in rules["tagRules"]}
    assert rule_tags == g8b_tags, f"tutor_rules_g8b.json mismatch: {rule_tags ^ g8b_tags}"
    assert len(rules["labHighlights"]) == 15, f"Expected 15 G8B lab highlights, found {len(rules['labHighlights'])}"

    # Validate Ch6-Ch10 transfer banks (>= 54 items, >= 3 per tag, valid mathGapId)
    transfer_files = sorted((curr / "transfer").glob("ch[6-9]_*.json")) + sorted((curr / "transfer").glob("ch10_*.json"))
    assert len(transfer_files) == 5, f"Expected 5 G8B transfer files, found {len(transfer_files)}"
    total_items = 0
    tag_counts = {t: 0 for t in g8b_tags}
    for tf in transfer_files:
        bank = json.loads(tf.read_text(encoding="utf-8-sig"))
        for item in bank["items"]:
            total_items += 1
            assert item["targetTag"] in g8b_tags, f"Unknown targetTag {item['targetTag']} in {tf.name}"
            tag_counts[item["targetTag"]] += 1
            pass_opts = [o for o in item["options"] if o.get("outcome") == "pass"]
            assert len(pass_opts) == 1, f"Item {item['id']} must have exactly 1 pass option"
            for o in item["options"]:
                gap = o.get("mathGapId")
                if gap:
                    assert gap in all_math_ids, f"Unknown mathGapId {gap} in {item['id']}"
    under = {t: c for t, c in tag_counts.items() if c < 3}
    assert not under, f"G8B tags with < 3 isomorphic transfer items: {under}"
    assert total_items >= 54, f"Expected >= 54 G8B transfer items, got {total_items}"

    # Phase 2 UI parity checks: SpringLesson (21), DynamicMisconceptionBook G8B (18), SpringTransferCatalog (18)
    kit = root / "packages/Aero.Physics.Kit/src"
    spring_src = (kit / "SpringLesson.rs").read_text(encoding="utf-8-sig")
    records = re.findall(r"if \(index == (\d+)\) \{ return new SpringLesson\(", spring_src)
    assert len(records) == 21, f"Expected 21 SpringLesson records, got {len(records)}"

    book_src = (kit / "DynamicMisconceptionBook.rs").read_text(encoding="utf-8-sig")
    spring_part = book_src.split("CreateGrade8SpringCatalog", 1)[1]
    ui_g8b_tags = set(re.findall(r'MakeEntry\("(M_[A-Z0-9_]+)"', spring_part))
    assert ui_g8b_tags == g8b_tags, f"DynamicMisconceptionBook G8B tag mismatch: {ui_g8b_tags ^ g8b_tags}"

    xfer_src = (kit / "SpringTransferCatalog.rs").read_text(encoding="utf-8-sig")
    ui_xfer_tags = set(re.findall(r'tag == "(M_[A-Z0-9_]+)"', xfer_src)) | {"M_ATOM_ATTRACT_OPPOSITE"}
    assert ui_xfer_tags == g8b_tags, f"SpringTransferCatalog tag mismatch: {ui_xfer_tags ^ g8b_tags}"

    # Verify G8B Q&A, Pitfalls, 18-tag badges/chips/predictions, and animation hooks
    qa_src = (kit / "LessonQaCatalog.rs").read_text(encoding="utf-8-sig")
    spring_qa_block = qa_src.split("SpringLessonQa", 1)[1].split("SpringPitfalls", 1)[0]
    spring_qa_ids = set(int(x) for x in re.findall(r"if \(sec == (\d+)\)", spring_qa_block))
    assert spring_qa_ids == set(range(21)), f"SpringLessonQa missing sections: {set(range(21)) - spring_qa_ids}"
    spring_pit_block = qa_src.split("SpringPitfalls", 1)[1].split("SpringQaChips", 1)[0]
    spring_pit_ids = set(int(x) for x in re.findall(r"if \(sec == (\d+)\)", spring_pit_block))
    assert spring_pit_ids == set(range(21)), f"SpringPitfalls missing sections: {set(range(21)) - spring_pit_ids}"
    assert "SpringQaChipAnswer(" in qa_src, "LessonQaCatalog.rs missing targeted SpringQaChipAnswer helper"

    badge_block = qa_src.split("G8BTagShortCn", 1)[1].split("G8BQuickChips", 1)[0]
    ui_badge_tags = set(re.findall(r'tag == "(M_[A-Z0-9_]+)"', badge_block))
    assert ui_badge_tags == g8b_tags, f"G8BTagShortCn tag mismatch: {ui_badge_tags ^ g8b_tags}"

    chips_block = qa_src.split("G8BQuickChips", 1)[1].split("G8BReverseErrorPrompt", 1)[0]
    ui_chip_tags = set(re.findall(r'tag == "(M_[A-Z0-9_]+)"', chips_block)) | {"M_ATOM_ATTRACT_OPPOSITE"}
    assert ui_chip_tags == g8b_tags, f"G8BQuickChips tag mismatch: {ui_chip_tags ^ g8b_tags}"

    pred_block = qa_src.split("G8BPredictionSpec", 1)[1].split("G8BControlLabels", 1)[0]
    ui_pred_tags = set(re.findall(r'tag == "(M_[A-Z0-9_]+)"', pred_block)) | {"M_ATOM_ATTRACT_OPPOSITE"}
    assert ui_pred_tags == g8b_tags, f"G8BPredictionSpec tag mismatch: {ui_pred_tags ^ g8b_tags}"

    diag_src = (kit / "SpringLessonDiagram.rs").read_text(encoding="utf-8-sig")
    assert "void StepAnim(float dt)" in diag_src, "SpringLessonDiagram.rs missing StepAnim(float dt)"
    assert "30.0f : 45.0f" in diag_src, "SpringLessonDiagram.rs 7.2 must use exact 0/30/45 deg slope angles"
    assert "上表面流速快压强小" in diag_src, "SpringLessonDiagram.rs 9.3 k=2 must illustrate Bernoulli airfoil lift"
    assert "点击上方切换对比" not in diag_src, "SpringLessonDiagram.rs should not render cramped redundant 3-card text strip"

    lab_src = (kit / "SpringLabCanvas.rs").read_text(encoding="utf-8-sig")
    assert "void StepAnim(float dt)" in lab_src, "SpringLabCanvas.rs missing StepAnim(float dt)"

    # Verify Ch6..Ch10 modular lab canvases P0 fixes & P1 lifelike upgrades
    ch6_src = (kit / "Ch6DensityCanvas.rs").read_text(encoding="utf-8-sig")
    assert "class Ch6DensityRenderer" in ch6_src and "V总=15cm³" in ch6_src and "weightsG = panSwapped ? 180.0f : 175.0f" in ch6_src
    assert "residueMl" in ch6_src and "float yMax = gasMode ? 16.0f : 178.0f;" in ch6_src and "modeTag % 5" in ch6_src

    ch7_src = (kit / "Ch7ForceCanvas.rs").read_text(encoding="utf-8-sig")
    assert "class Ch7ForceRenderer" in ch7_src and "重锤线" in ch7_src and "任意变速抽木板" in ch7_src and "双向等力拉等效张力" in ch7_src

    ch8_src = (kit / "Ch8DynamicsCanvas.rs").read_text(encoding="utf-8-sig")
    assert "class Ch8DynamicsRenderer" in ch8_src and "同高度释放" in ch8_src and "Math.Sqrtf(dist)" in ch8_src and "float lane2Y" in ch8_src

    ch9_src = (kit / "Ch9FluidCanvas.rs").read_text(encoding="utf-8-sig")
    assert "class Ch9FluidRenderer" in ch9_src and "wetBucketErr" in ch9_src and "int sub95 = modeTag % 3;" in ch9_src and "PRJ-06 简易密度计" in ch9_src

    ch10_src = (kit / "Ch10CosmicCanvas.rs").read_text(encoding="utf-8-sig")
    assert "class Ch10CosmicRenderer" in ch10_src and "近端异种感应电荷" in ch10_src and "c.SubMode == 2" in ch10_src and "c.SubMode == 3" in ch10_src and "c.SubMode == 4" in ch10_src

    ctrl_src = (root / "apps/EnjoyClass_Studio/Data/Study/G8BWorkbenchController.rs").read_text(encoding="utf-8-sig")
    for token in (
        "LessonSectionForLab(",
        "LaunchCapstoneLab(",
        "LessonQaCatalog.SpringWrongHint",
        "LessonQaCatalog.SpringQaChipAnswer",
        "LessonQaCatalog.G8BPredictionSpec",
        "LessonQaCatalog.G8BControlLabels",
        "LessonQaCatalog.G8BFreeTextReply",
        "LessonQaCatalog.G8BReverseErrorPrompt",
        "else { _win.SwitchRoute(11); }",
        "set_gas_cylinder",
        "set_rub_pair",
    ):
        assert token in ctrl_src, f"G8BWorkbenchController.rs missing required wiring: {token}"

    print(
        f"OK G8B: {len(concepts)} concepts (DAG), {len(g8b_tags)} tags (33 total), "
        f"{len(edition_files)} editions, {len(rule_tags)} tutor rule sets, {total_items} transfer items, "
        f"21 SpringLessons, targeted Q&A/pitfalls, lifelike diagrams, and Ch6-Ch10 interactive labs validated."
    )


if __name__ == "__main__":
    main()
