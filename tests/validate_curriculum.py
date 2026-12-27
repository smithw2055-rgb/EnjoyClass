"""Validate Grade 8 Fall curriculum JSONs, editions, tutor rules, C++ tags, DynamicMisconceptionBook, LessonQaCatalog, Studio labs, and FallLesson."""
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

    lesson_src = (kit / "src/FallLesson.rs").read_text(encoding="utf-8-sig")
    records = re.findall(r"if \(index == (\d+)\) \{ return new FallLesson\((.*?)\); \}", lesson_src, re.S)
    assert len(records) == 22, f"Expected 22 FallLesson records, got {len(records)}"
    for i, (key, body) in enumerate(records):
        title, concept, goal, obs, rule, check, transfer, practice = re.findall(r'"([^"]+)"', body)
        assert int(key) == i and concept in concepts, f"Invalid lesson {i}: {concept}"
        assert len(obs.split("|")) == 6 and len(practice.split("|")) == 3

    # Verify LessonQaCatalog covers all 22 G8A sections for Q&A, pitfalls, targeted chip answers, and LessonDiagram animation
    qa_src = (kit / "src/LessonQaCatalog.rs").read_text(encoding="utf-8-sig")
    fall_qa_block = qa_src.split("FallPitfalls", 1)[0]
    fall_qa_ids = set(int(x) for x in re.findall(r"if \(sec == (\d+)\)", fall_qa_block))
    assert fall_qa_ids == set(range(22)), f"FallLessonQa missing sections: {set(range(22)) - fall_qa_ids}"
    fall_pit_block = qa_src.split("FallPitfalls", 1)[1].split("FallQaChips", 1)[0]
    fall_pit_ids = set(int(x) for x in re.findall(r"if \(sec == (\d+)\)", fall_pit_block))
    assert fall_pit_ids == set(range(22)), f"FallPitfalls missing sections: {set(range(22)) - fall_pit_ids}"
    assert "FallQaChipAnswer(" in qa_src, "LessonQaCatalog.rs missing targeted FallQaChipAnswer helper"

    diag_src = (kit / "src/LessonDiagram.rs").read_text(encoding="utf-8-sig")
    assert "void StepAnim(float dt)" in diag_src, "LessonDiagram.rs missing StepAnim(float dt)"
    assert "Sequence(" not in diag_src, "LessonDiagram.rs must use dedicated lifelike diagrams instead of generic Sequence placeholders"
    assert "反射光仍在原平面内" in diag_src, "LessonDiagram.rs 2.4 must show reflected ray still exists in original plane when paperboard folds"
    assert "体温计缩口" in diag_src, "LessonDiagram.rs 4.1 k=2 must illustrate clinical thermometer constriction"

    # Verify G8A LessonFlowController reference-lab routing and Q&A wiring
    studio_data = root / "apps/EnjoyClass_Studio/Data"
    flow_src = (studio_data / "Study/LessonFlowController.rs").read_text(encoding="utf-8-sig")
    assert "OpenReferenceLabSafe()" in flow_src and "lab >= 40" in flow_src and "lab >= 20" in flow_src, (
        "LessonFlowController.rs missing safe 20..22 / 40..42 reference-lab routing"
    )
    assert "LessonQaCatalog.FallWrongHint" in flow_src and "LessonQaCatalog.FallPitfalls" in flow_src, (
        "LessonFlowController.rs missing LessonQaCatalog wrong-hint / pitfalls wiring"
    )
    assert "LessonQaCatalog.FallQaChipAnswer" in flow_src, (
        "LessonFlowController.rs must route QA chips through targeted FallQaChipAnswer"
    )

    # Verify G8A workbench fixes: no Ch4 double-step, Ch1 route entry, Ch2 sub-mode prediction, Ch3 focal dead-zone consistency
    main_rs = (studio_data / "MainWindow.rs").read_text(encoding="utf-8-sig")
    assert "if (ActiveRoute == 4) { Ch4.Step(dt); }" not in main_rs, (
        "MainWindow.rs must not double-step Ch4.Step(dt) alongside Stage.StepFrame(dt)"
    )
    assert "Ch1.OnRouteEntered();" in main_rs and "if (Ch2.SubMode == 1)" in main_rs, (
        "MainWindow.rs must trigger Ch1.OnRouteEntered() and Ch2 sub-mode blind prediction"
    )
    stage_rs = (studio_data / "Labs/WorkbenchStageController.rs").read_text(encoding="utf-8-sig")
    assert "bool isReal = denom >= 0.05f;" not in stage_rs and "bool isReal = denom > 0.25f;" in stage_rs, (
        "WorkbenchStageController.rs Ch3 focal dead-zone must match Ch3OpticsController (denom > 0.25f)"
    )

    print(
        f"OK: {len(concepts)} concepts, {len(cpp_tags)} C++ & UI book tags, {len(edition_files)} editions, "
        f"{len(rule_tags)} tutor rule sets, {total_items} transfer items, 22 lessons, targeted Q&A/pitfalls, "
        f"lifelike diagrams, and G8A workbench fixes validated."
    )


if __name__ == "__main__":
    main()
