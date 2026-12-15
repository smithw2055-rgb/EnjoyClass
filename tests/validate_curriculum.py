"""Validate Grade 8 Fall curriculum JSONs, C++ misconception tags, and FallLesson mapping (no Pillow required)."""
import json
import re
from pathlib import Path


def main() -> None:
    root = Path(__file__).resolve().parent.parent
    kit = root / "packages/Aero.Physics.Kit"

    graph = json.loads((kit / "Resources/curriculum/core_graph_g8a.json").read_text(encoding="utf-8-sig"))
    concepts = {c["id"]: c for c in graph["concepts"]}
    assert len(concepts) == len(graph["concepts"]), "Duplicate concept IDs in core_graph_g8a.json"
    for c in graph["concepts"]:
        assert c.get("stdCodes"), f"Concept missing stdCodes: {c['id']}"
    for edge in graph["edges"]:
        assert edge["from"] in concepts and edge["to"] in concepts, f"Broken graph edge: {edge}"

    hpp = (root / "src/physics_core/include/enjoyclass/MisconceptionEngine.hpp").read_text(encoding="utf-8")
    cpp_tags = set(re.findall(r"\b(M_[A-Z0-9_]+)\s*=", hpp))
    assert len(cpp_tags) >= 15, f"Expected >= 15 C++ misconception tags, found {len(cpp_tags)}"

    edition = json.loads((kit / "Resources/curriculum/editions/suke_2024_g8a.json").read_text(encoding="utf-8-sig"))
    for ch in edition["chapters"]:
        for exp in ch["experiments"]:
            for cid in exp["conceptIds"]:
                assert cid in concepts, f"Unknown conceptId in suke_2024_g8a.json: {cid}"
            for tag in exp["targetTags"]:
                assert tag in cpp_tags, f"Unknown targetTag in suke_2024_g8a.json: {tag}"

    transfer_dir = kit / "Resources/curriculum/transfer"
    transfer_files = sorted(transfer_dir.glob("*.json"))
    assert len(transfer_files) == 5, f"Expected 5 chapter transfer files, found {len(transfer_files)}"
    total_items = 0
    for tf in transfer_files:
        bank = json.loads(tf.read_text(encoding="utf-8-sig"))
        items = bank["items"]
        assert len(items) >= 5, f"Transfer bank too small ({len(items)} items): {tf.name}"
        total_items += len(items)
        for item in items:
            assert item["targetTag"] in cpp_tags, f"Unknown targetTag {item['targetTag']} in {tf.name}"
            pass_opts = [o for o in item["options"] if o.get("outcome") == "pass"]
            assert len(pass_opts) == 1, f"Item {item['id']} must have exactly 1 pass option"

    lesson_src = (kit / "src/FallLesson.rs").read_text(encoding="utf-8-sig")
    records = re.findall(r"if \(index == (\d+)\) \{ return new FallLesson\((.*?)\); \}", lesson_src, re.S)
    assert len(records) == 22, f"Expected 22 FallLesson records, got {len(records)}"
    for i, (key, body) in enumerate(records):
        title, concept, goal, obs, rule, check, transfer, practice = re.findall(r'"([^"]+)"', body)
        assert int(key) == i and concept in concepts, f"Invalid lesson {i}: {concept}"
        assert len(obs.split("|")) == 6 and len(practice.split("|")) == 3

    print(
        f"OK: {len(concepts)} concepts, {len(cpp_tags)} C++ tags, "
        f"{total_items} transfer items across 5 chapters, and 22 lessons validated."
    )


if __name__ == "__main__":
    main()
