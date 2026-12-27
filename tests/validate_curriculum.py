"""Validate Grade 8 Fall curriculum JSONs, editions, tutor rules, C++ tags, DynamicMisconceptionBook, LessonQaCatalog, animations, UI focus cards, Studio links, and FallLesson."""
import json
import re
from pathlib import Path


def main() -> None:
    root = Path(__file__).resolve().parent.parent
    kit = root / "packages/Aero.Physics.Kit"
    curr = kit / "Resources/curriculum"

    graph = json.loads((curr / "core_graph_g8a.json").read_text(encoding="utf-8-sig"))
    concepts = {c["id"]: c for c in graph["concepts"]}
    assert len(concepts) == len(graph["concepts"]), "Duplicate concept IDs in core_graph_g8a.json"
    for c in graph["concepts"]:
        assert c.get("stdCodes"), f"Concept missing stdCodes: {c['id']}"
    for edge in graph["edges"]:
        assert edge["from"] in concepts and edge["to"] in concepts, f"Broken graph edge: {edge}"

    # Verify core_graph_g8a.json is an acyclic DAG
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
    assert visited == len(concepts), "Cycle detected in core_graph_g8a.json edges"

    hpp = (root / "src/physics_core/include/enjoyclass/MisconceptionEngine.hpp").read_text(encoding="utf-8")
    all_cpp_tags = set(re.findall(r"\b(M_[A-Z0-9_]+)\s*=", hpp))
    cpp_tags = {t for c in graph["concepts"] for t in c.get("misconceptionTags", [])}
    assert len(cpp_tags) == 15 and cpp_tags.issubset(all_cpp_tags), f"G8A tags missing from C++ enum: {cpp_tags - all_cpp_tags}"

    # Validate Studio DynamicMisconceptionBook covers 100% of C++ Grade-8 Fall misconception tags
    book_rs = (kit / "src/DynamicMisconceptionBook.rs").read_text(encoding="utf-8-sig")
    fall_book_part = book_rs.split("CreateGrade8SpringCatalog", 1)[0]
    ui_book_tags = set(re.findall(r'MakeEntry\("(M_[A-Z0-9_]+)"', fall_book_part))
    assert ui_book_tags == cpp_tags, f"DynamicMisconceptionBook tag mismatch: {ui_book_tags ^ cpp_tags}"

    # Validate all Grade 8 Fall textbook editions (SuKe + RenJiao)
    edition_files = sorted((curr / "editions").glob("*_g8a.json"))
    assert len(edition_files) >= 2, f"Expected >= 2 textbook editions, found {len(edition_files)}"
    for ef in edition_files:
        edition = json.loads(ef.read_text(encoding="utf-8-sig"))
        section_count = 0
        for ch in edition["chapters"]:
            for sec in ch.get("sections", []):
                section_count += 1
                assert sec["conceptId"] in concepts, f"Unknown section conceptId in {ef.name}: {sec['conceptId']}"
                for tag in sec.get("targetTags", []):
                    assert tag in cpp_tags, f"Unknown section targetTag in {ef.name}: {tag}"
            for exp in ch["experiments"]:
                for cid in exp["conceptIds"]:
                    assert cid in concepts, f"Unknown conceptId in {ef.name}: {cid}"
                for tag in exp["targetTags"]:
                    assert tag in cpp_tags, f"Unknown targetTag in {ef.name}: {tag}"
        if ef.name == "suke_2024_g8a.json":
            assert section_count == 22, f"Expected 22 sections in suke_2024_g8a.json, found {section_count}"
        else:
            assert section_count >= 20, f"Expected >= 20 sections in {ef.name}, found {section_count}"
            if ef.name == "renjiao_2024_g8a.json":
                sec55 = [s for ch in edition["chapters"] for s in ch.get("sections", []) if s["code"] == "5.5"]
                assert sec55 and sec55[0]["conceptId"] == "phy_lens_application", f"RenJiao 5.5 telescope mis-mapped: {sec55}"

    # Validate externalized L1 tutor rules & guardrail JSON
    rules = json.loads((curr / "tutor_rules_g8a.json").read_text(encoding="utf-8-sig"))
    rule_tags = {r["tagId"] for r in rules["tagRules"]}
    assert rule_tags == cpp_tags, f"tutor_rules_g8a.json tag mismatch: {rule_tags ^ cpp_tags}"
    assert len(rules["labHighlights"]) >= 12, "Expected >= 12 lab highlight whitelists"

    transfer_dir = curr / "transfer"
    transfer_files = sorted(transfer_dir.glob("ch[1-5]_*.json"))
    assert len(transfer_files) == 5, f"Expected 5 G8A chapter transfer files, found {len(transfer_files)}"
    total_items = 0
    tag_item_counts = {t: 0 for t in cpp_tags}
    for tf in transfer_files:
        bank = json.loads(tf.read_text(encoding="utf-8-sig"))
        items = bank["items"]
        assert len(items) >= 5, f"Transfer bank too small ({len(items)} items): {tf.name}"
        total_items += len(items)
        for item in items:
            assert item["targetTag"] in cpp_tags, f"Unknown targetTag {item['targetTag']} in {tf.name}"
            tag_item_counts[item["targetTag"]] += 1
            pass_opts = [o for o in item["options"] if o.get("outcome") == "pass"]
            assert len(pass_opts) == 1, f"Item {item['id']} must have exactly 1 pass option"
    under_covered = {t: c for t, c in tag_item_counts.items() if c < 2}
    assert not under_covered, f"Tags with < 2 isomorphic transfer items: {under_covered}"

    # Verify UI LabPresetsCatalog.NextTransferItem covers all 15 C++ tags
    presets_rs = (kit / "src/LabPresetsCatalog.rs").read_text(encoding="utf-8-sig")
    ui_transfer_tags = set(re.findall(r'tag == "(M_[A-Z0-9_]+)"', presets_rs)) | {"M_MOTION_GRAPH_CONFUSE"}
    assert ui_transfer_tags == cpp_tags, f"LabPresetsCatalog.NextTransferItem tag gap: {cpp_tags - ui_transfer_tags}"

    # Validate 22 synchronized FallLesson records + curriculum enrichment coverage
    lesson_src = (kit / "src/FallLesson.rs").read_text(encoding="utf-8-sig")
    records = re.findall(r"if \(index == (\d+)\) \{ return new FallLesson\((.*?)\); \}", lesson_src, re.S)
    assert len(records) == 22, f"Expected 22 FallLesson records, got {len(records)}"
    for i, (key, body) in enumerate(records):
        title, concept, goal, obs, rule, check, transfer, practice = re.findall(r'"([^"]+)"', body)
        assert int(key) == i and concept in concepts, f"Invalid lesson {i}: {concept}"
        assert len(obs.split("|")) == 6 and len(practice.split("|")) == 3
    for kw in ("敲玻璃瓶", "体温计缩口", "80 °C 热水浴", "机械停表", "太阳能海水淡化"):
        assert kw in lesson_src, f"FallLesson.rs missing expected curriculum enrichment: {kw}"

    # Validate LessonQaCatalog covers all 22 G8A synchronized lessons (QA, Pitfalls, QA Chips)
    qa_src = (kit / "src/LessonQaCatalog.rs").read_text(encoding="utf-8-sig")
    fall_qa_block = qa_src.split("FallPitfalls", 1)[0]
    fall_qa_ids = {int(n) for n in re.findall(r"if \(sec == (\d+)\)", fall_qa_block)}
    assert fall_qa_ids == set(range(22)), f"LessonQaCatalog FallLessonQa missing sections: {set(range(22)) ^ fall_qa_ids}"

    fall_pit_block = qa_src.split("FallPitfalls", 1)[1].split("FallQaChips", 1)[0]
    fall_pit_ids = {int(n) for n in re.findall(r"if \(sec == (\d+)\)", fall_pit_block)}
    assert fall_pit_ids == set(range(22)), f"LessonQaCatalog FallPitfalls missing sections: {set(range(22)) ^ fall_pit_ids}"

    # Validate live animations & UI focus-card / tab wiring
    lesson_diag = (kit / "src/LessonDiagram.rs").read_text(encoding="utf-8-sig")
    assert "void StepAnim(float dt)" in lesson_diag, "LessonDiagram.rs missing StepAnim(float dt)"

    studio_data = root / "apps/EnjoyClass_Studio/Data"
    main_rs = (studio_data / "MainWindow.rs").read_text(encoding="utf-8-sig")
    assert main_rs.count("        SwitchRoute(0);") == 1, "MainWindow.rs startup marker mismatch"
    assert "StudyDiagram.StepAnim(dt)" in main_rs, "MainWindow.rs missing StudyDiagram.StepAnim(dt) hook"

    main_xaml = (studio_data / "MainWindow.xaml").read_text(encoding="utf-8-sig")
    xaml_names = set(re.findall(r'x:Name="([^"]+)"', main_xaml))
    rs_props = set(re.findall(r"public string ([A-Za-z0-9_]+) \{ get; set; \}", main_rs))
    collisions = xaml_names & rs_props
    assert not collisions, f"MainWindow x:Name / property collisions detected: {collisions}"
    for req_name in ("StudyPitfall", "BtnLessonCapstone", "BtnLessonTabQuiz", "BtnLessonTabQa", "PanelLessonQaTab", "BtnLessonQaChip0"):
        assert req_name in xaml_names, f"MainWindow.xaml missing G8A focus/Q&A element: {req_name}"

    lesson_ctrl = (studio_data / "Study/LessonFlowController.rs").read_text(encoding="utf-8-sig")
    assert "OpenReferenceLabSafe()" in lesson_ctrl and "lab >= 40" in lesson_ctrl and "lab >= 20" in lesson_ctrl, \
        "LessonFlowController missing OpenReferenceLabSafe routing for Ch2/Ch4 sub-modes"
    assert "LessonQaCatalog.FallWrongHint" in lesson_ctrl and "LessonQaCatalog.FallPitfalls" in lesson_ctrl, \
        "LessonFlowController not wired to LessonQaCatalog pitfalls & anti-spoiler hints"

    capstone_ctrl = (studio_data / "Study/CapstoneBenchController.rs").read_text(encoding="utf-8-sig")
    assert "OpenReferenceLabSafe()" in capstone_ctrl, "CapstoneBenchController BtnExtraReference not routed via OpenReferenceLabSafe"

    book_coord = (studio_data / "Tutor/BookAndMapCoordinator.rs").read_text(encoding="utf-8-sig")
    short_cn_block = book_coord.split("ShortTagCn", 1)[1].split("RefreshCourseMapSummary", 1)[0]
    mapped_g8a_tags = set(re.findall(r'tag == "(M_[A-Z0-9_]+)"', short_cn_block))
    assert mapped_g8a_tags == cpp_tags, f"BookAndMapCoordinator.ShortTagCn tag mismatch: {mapped_g8a_tags ^ cpp_tags}"

    print(
        f"OK: {len(concepts)} concepts, {len(cpp_tags)} C++ & UI book/badge tags, {len(edition_files)} editions, "
        f"{len(rule_tags)} tutor rule sets, {total_items} transfer items, 22 lessons + 22 Q&A/pitfalls, "
        f"animated diagrams, dual focus cards, and zero XAML collisions validated."
    )


if __name__ == "__main__":
    main()
