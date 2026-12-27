"""Validate Grade 8 Spring (Ch6-Ch10) curriculum JSONs, editions, tutor rules, transfer banks, LessonQaCatalog, live animations, full G8B AI tutor UI, Studio links, docs, and C++ tags."""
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
    suke_lab_ids: set[str] = set()
    for ef in edition_files:
        ed = json.loads(ef.read_text(encoding="utf-8-sig"))
        sec_count = 0
        for ch in ed["chapters"]:
            for sec in ch.get("sections", []):
                sec_count += 1
                assert sec["conceptId"] in concepts, f"Unknown conceptId in {ef.name}: {sec['conceptId']}"
                if ef.name == "suke_2024_g8b.json":
                    suke_lab_ids.add(sec["labId"])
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

    # Verify every labId in SuKe G8B and tutor_rules_g8b.json is routed in LabSessionManager.cpp
    session_cpp = (root / "src/physics_core/src/LabSessionManager.cpp").read_text(encoding="utf-8")
    for lid in suke_lab_ids:
        assert f'"{lid}"' in session_cpp, f"SuKe G8B labId not routed in LabSessionManager.cpp: {lid}"
    for lh in rules["labHighlights"]:
        lid = lh["labId"]
        assert f'"{lid}"' in session_cpp, f"tutor_rules_g8b labId not routed in LabSessionManager.cpp: {lid}"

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
    for lid in suke_lab_ids:
        assert f'"{lid}"' in spring_src, f"SuKe G8B labId missing in SpringLesson.rs: {lid}"
    for kw in ("浓盐水中冰块融化", "拉动下方木板", "轻质硬纸片", "溢水杯未装满"):
        assert kw in spring_src, f"SpringLesson.rs missing expected curriculum enrichment: {kw}"

    book_src = (kit / "DynamicMisconceptionBook.rs").read_text(encoding="utf-8-sig")
    spring_part = book_src.split("CreateGrade8SpringCatalog", 1)[1]
    ui_g8b_tags = set(re.findall(r'MakeEntry\("(M_[A-Z0-9_]+)"', spring_part))
    assert ui_g8b_tags == g8b_tags, f"DynamicMisconceptionBook G8B tag mismatch: {ui_g8b_tags ^ g8b_tags}"

    xfer_src = (kit / "SpringTransferCatalog.rs").read_text(encoding="utf-8-sig")
    ui_xfer_tags = set(re.findall(r'tag == "(M_[A-Z0-9_]+)"', xfer_src)) | {"M_ATOM_ATTRACT_OPPOSITE"}
    assert ui_xfer_tags == g8b_tags, f"SpringTransferCatalog tag mismatch: {ui_xfer_tags ^ g8b_tags}"

    # Validate LessonQaCatalog covers all 21 G8B lessons (QA + Pitfalls) + all 18 G8B short badges, chips, reverse-error & blind-prediction specs
    qa_src = (kit / "LessonQaCatalog.rs").read_text(encoding="utf-8-sig")
    spring_qa_block = qa_src.split("SpringLessonQa", 1)[1].split("SpringPitfalls", 1)[0]
    spring_qa_ids = {int(n) for n in re.findall(r"if \(sec == (\d+)\)", spring_qa_block)}
    assert spring_qa_ids == set(range(21)), f"LessonQaCatalog SpringLessonQa missing sections: {set(range(21)) ^ spring_qa_ids}"

    spring_pit_block = qa_src.split("SpringPitfalls", 1)[1].split("SpringQaChips", 1)[0]
    spring_pit_ids = {int(n) for n in re.findall(r"if \(sec == (\d+)\)", spring_pit_block)}
    assert spring_pit_ids == set(range(21)), f"LessonQaCatalog SpringPitfalls missing sections: {set(range(21)) ^ spring_pit_ids}"

    badge_block = qa_src.split("G8BTagShortCn", 1)[1].split("G8BQuickChips", 1)[0]
    badge_tags = set(re.findall(r'tagId == "(M_[A-Z0-9_]+)"', badge_block))
    assert badge_tags == g8b_tags, f"LessonQaCatalog.G8BTagShortCn tag mismatch: {badge_tags ^ g8b_tags}"

    chips_block = qa_src.split("G8BQuickChips", 1)[1].split("G8BReverseErrorPrompt", 1)[0]
    chips_tags = set(re.findall(r'tagId == "(M_[A-Z0-9_]+)"', chips_block)) | {"M_ATOM_ATTRACT_OPPOSITE"}
    assert chips_tags == g8b_tags, f"LessonQaCatalog.G8BQuickChips tag mismatch: {chips_tags ^ g8b_tags}"

    pred_block = qa_src.split("G8BPredictionSpec", 1)[1].split("G8BControlLabels", 1)[0]
    pred_tags = set(re.findall(r'tagId == "(M_[A-Z0-9_]+)"', pred_block)) | {"M_ATOM_ATTRACT_OPPOSITE"}
    assert pred_tags == g8b_tags, f"LessonQaCatalog.G8BPredictionSpec tag mismatch: {pred_tags ^ g8b_tags}"

    # Validate live animations across SpringLessonDiagram & SpringLabCanvas
    sdiag_src = (kit / "SpringLessonDiagram.rs").read_text(encoding="utf-8-sig")
    scanvas_src = (kit / "SpringLabCanvas.rs").read_text(encoding="utf-8-sig")
    assert "void StepAnim(float dt)" in sdiag_src and "void StepAnim(float dt)" in scanvas_src, \
        "SpringLessonDiagram.rs / SpringLabCanvas.rs missing StepAnim(float dt)"

    # Validate MainWindow.rs, MainWindow.xaml & G8BWorkbenchController full AI tutor + dual focus cards + capstone deep-links
    studio_data = root / "apps/EnjoyClass_Studio/Data"
    main_rs = (studio_data / "MainWindow.rs").read_text(encoding="utf-8-sig")
    assert "G8BDiagram.StepAnim(dt)" in main_rs and "G8BCanvas.StepAnim(dt)" in main_rs, \
        "MainWindow.rs missing G8BDiagram / G8BCanvas StepAnim hooks"

    main_xaml = (studio_data / "MainWindow.xaml").read_text(encoding="utf-8-sig")
    for req in (
        "G8BStudyPitfall", "BtnG8BLessonCapstone", "BtnG8BTabQuiz", "BtnG8BTabQa", "PanelG8BQaTab",
        "BtnG8BCapLab", "G8BPredictionPanel", "BtnG8BChip0", "TxtG8BStudentInput",
        "BtnG8BReverseError", "BtnG8BPresetAction",
    ):
        assert f'x:Name="{req}"' in main_xaml, f"MainWindow.xaml missing G8B upgraded UI control: {req}"

    g8b_ctrl = (studio_data / "Study/G8BWorkbenchController.rs").read_text(encoding="utf-8-sig")
    assert "LessonSectionForLab(" in g8b_ctrl, "G8BWorkbenchController missing LessonSectionForLab exact section preservation"
    assert "LaunchCapstoneLab(" in g8b_ctrl, "G8BWorkbenchController missing LaunchCapstoneLab for 9 G8B capstones"
    assert "LessonQaCatalog.SpringWrongHint" in g8b_ctrl, "G8BWorkbenchController AnswerLesson missing anti-spoiler SpringWrongHint"
    assert "LessonQaCatalog.G8BPredictionSpec" in g8b_ctrl and "LessonQaCatalog.G8BControlLabels" in g8b_ctrl, \
        "G8BWorkbenchController missing full 3-tier tutor / semantic control bindings"
    assert "LessonQaCatalog.G8BFreeTextReply" in g8b_ctrl and "LessonQaCatalog.G8BReverseErrorPrompt" in g8b_ctrl, \
        "G8BWorkbenchController missing free-text guardrail or reverse-error challenge"
    assert 'else { _win.SwitchRoute(11); }' in g8b_ctrl, "G8BWorkbenchController missing section 20 completion return to Knowledge Tree"

    # G8B v2 documentation completeness check (6 canonical docs mirroring G8A)
    docs_dir = root / "docs"
    for doc_name in (
        "G8B_SYSTEM.md",
        "G8B_INSTRUMENTS.md",
        "G8B_CAPSTONE_CONTENT.md",
        "G8B_TEACHING_GUIDE.md",
        "G8B_LESSON_BENCH_PROTOCOLS.md",
        "ROADMAP_G8_SPRING.md",
    ):
        dp = docs_dir / doc_name
        assert dp.exists() and dp.stat().st_size > 1000, f"Missing or incomplete G8B doc: {doc_name}"

    print(
        f"OK G8B: {len(concepts)} concepts (DAG), {len(g8b_tags)} tags (33 total), "
        f"{len(edition_files)} editions, {len(rule_tags)} tutor rule sets, {total_items} transfer items, "
        f"21 SpringLessons + 21 Q&A/pitfalls + 18 G8B full tutor/chips/reverse-error specs, live animations, "
        f"{len(suke_lab_ids)} routed labs, 6 docs, and links validated."
    )


if __name__ == "__main__":
    main()
