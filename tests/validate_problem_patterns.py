#!/usr/bin/env python3
"""Validate unified JSON Schema v2.0: 4-layer knowledge graph, pattern banks,
Zhongkao 4-step capstone models, upgraded 4-option transfer banks, and codegen drift.

Usage:
  python tests/validate_problem_patterns.py
  python tests/validate_problem_patterns.py --g8a
  python tests/validate_problem_patterns.py --g8b --zhongkao --check-codegen
  python tests/validate_problem_patterns.py --pilot-math --pilot-chem
  python tests/validate_problem_patterns.py --file path/to/file.json
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from pathlib import Path
from typing import Any

VALID_SUBJECTS = {"physics", "math", "chem"}
VALID_FREQUENCIES = {"高频", "中频", "压轴"}
VALID_TIERS = {"basic", "medium", "challenge"}
VALID_BOUNDARIES = {"G8_SYNC", "G9_SPECIAL"}
VALID_LINK_KINDS = {"G8_DIRECT", "G8_PREREQ", "G9_TOPIC"}
VALID_OPT_KEYS = ["A", "B", "C", "D"]
VALID_AUX_DISTRACTOR_TAGS = {"CALC_SLIP", "UNIT_ERROR", "READING_TRAP", "LOGIC_REVERSE"}

DIAGRAM_KINDS = {
    # Physics G8A
    "wave_dual", "reflection_ray", "plane_mirror", "pinhole_shadow",
    "refraction_ray", "convex_lens", "tt_curve", "st_vt_graph",
    # Physics G8B
    "mv_plot", "force_body", "force_slope", "liquid_vessel",
    "buoyancy_fh", "boat_stone",
    # Physics Zhongkao / G9 preview
    "pulley_system", "circuit_basic", "sensor_curve", "energy_flow",
    # Math
    "math_triangle", "math_function_graph", "math_quadrilateral",
    # Chemistry
    "chem_apparatus", "chem_curve", "chem_solubility_curve",
}

DIAGRAM_KEYWORDS = ("如图", "下图", "所示", "图像", "曲线", "电路图", "光路图", "装置图", "示意图")

SUBJECT_PATHS = {
    "physics": {
        "curr": "packages/Aero.Physics.Kit/Resources/curriculum",
        "graphs": ["core_graph_g8a.json", "core_graph_g8b.json"],
        "editions": ["suke_2024_g8a.json", "renjiao_2024_g8a.json", "suke_2024_g8b.json", "renjiao_2024_g8b.json"],
        "zhongkao": "phy_zhongkao_models.json",
    },
    "math": {
        "curr": "packages/Aero.Math.Kit/Resources/curriculum",
        "graphs": ["core_graph_math_g8a.json", "core_graph_math_g8b.json"],
        "editions": ["suke_2024_math_g8a.json", "renjiao_2024_math_g8a.json", "suke_2024_math_g8b.json", "renjiao_2024_math_g8b.json"],
        "zhongkao": None,
    },
    "chem": {
        "curr": "packages/Aero.Chemistry.Kit/Resources/curriculum",
        "graphs": ["core_graph_chem_g9a.json", "core_graph_chem_g9b.json"],
        "editions": ["hujiao_2024_chem_g9a.json", "renjiao_2024_chem_g9a.json", "hujiao_2024_chem_g9b.json", "renjiao_2024_chem_g9b.json"],
        "zhongkao": None,
    },
}

QUANT_PHY_UNITS = ("重力", "压强", "浮力", "帕", "Pa", "N", "质量")
QUANT_ASK_WORDS = ("多少", "求", "多大", "等于", "为(", "为 ")


class Report:
    def __init__(self) -> None:
        self.errors: list[str] = []
        self.warnings: list[str] = []
        self.stats: dict[str, int] = {
            "graphs": 0,
            "exam_points": 0,
            "synthesis_nodes": 0,
            "pattern_files": 0,
            "patterns": 0,
            "variants": 0,
            "zhongkao_models": 0,
            "transfer_files": 0,
            "transfer_v2_items": 0,
            "transfer_legacy_files": 0,
        }

    def err(self, msg: str) -> None:
        self.errors.append(msg)

    def warn(self, msg: str) -> None:
        self.warnings.append(msg)


def load_json(path: Path) -> dict[str, Any]:
    return json.loads(path.read_text(encoding="utf-8-sig"))


def check_dag(concepts: dict[str, Any], edges: list[dict[str, Any]], label: str, rep: Report) -> None:
    adj: dict[str, list[str]] = {cid: [] for cid in concepts}
    indeg: dict[str, int] = {cid: 0 for cid in concepts}
    for e in edges:
        u, v = e.get("from"), e.get("to")
        if u not in concepts or v not in concepts:
            rep.err(f"[{label}] broken edge {u} -> {v}")
            continue
        adj[u].append(v)
        indeg[v] += 1
    queue = [cid for cid, d in indeg.items() if d == 0]
    visited = 0
    while queue:
        u = queue.pop()
        visited += 1
        for v in adj[u]:
            indeg[v] -= 1
            if indeg[v] == 0:
                queue.append(v)
    if visited != len(concepts):
        rep.err(f"[{label}] cycle detected in core graph edges ({visited}/{len(concepts)} visited)")


def validate_diagram_spec(spec: Any, stem: str, ctx: str, rep: Report) -> None:
    needs_diag = any(kw in stem for kw in DIAGRAM_KEYWORDS)
    if spec is None:
        if needs_diag:
            rep.err(f"[{ctx}] stem references a diagram keyword but diagramSpec is null")
        return
    if not isinstance(spec, dict):
        rep.err(f"[{ctx}] diagramSpec must be object or null")
        return
    kind = spec.get("kind")
    if kind not in DIAGRAM_KINDS:
        rep.err(f"[{ctx}] invalid diagramSpec.kind={kind!r}")
    if not isinstance(spec.get("params"), dict) or not spec["params"]:
        rep.err(f"[{ctx}] diagramSpec.params must be a non-empty object")
    if not str(spec.get("caption") or "").strip():
        rep.err(f"[{ctx}] diagramSpec.caption must be non-empty")


def requires_explicit_g(subject: str, chapter_id: int, stem: str) -> bool:
    if subject != "physics" or chapter_id not in (6, 7, 8, 9):
        return False
    has_digit = bool(re.search(r"\d", stem))
    has_unit = any(u in stem for u in QUANT_PHY_UNITS)
    has_ask = any(w in stem for w in QUANT_ASK_WORDS) or ("求(" in stem) or ("求：" in stem) or ("(1)" in stem)
    return has_digit and has_unit and has_ask


def check_explicit_g(item: dict[str, Any], stem: str, subject: str, ch_id: int, ctx: str, rep: Report) -> None:
    if not requires_explicit_g(subject, ch_id, stem):
        return
    eg = str(item.get("explicitG") or "").strip()
    if not eg:
        if re.search(r"g\s*=\s*(10|9\.8)", stem):
            rep.warn(f"[{ctx}] explicitG field missing (g value found inline in stem; prefer explicitG field)")
        else:
            rep.err(f"[{ctx}] Physics Ch{ch_id} quantitative question must declare explicitG (e.g. 'g = 10 N/kg')")
    elif "g" not in eg or "N/kg" not in eg:
        rep.err(f"[{ctx}] explicitG={eg!r} must include 'g' and 'N/kg' (e.g. 'g = 10 N/kg')")


def validate_options_4(
    options: Any,
    ctx: str,
    valid_tags: set[str] | None,
    rep: Report,
    allow_retrigger: bool = False,
    opt_diagnostics_map: dict[str, str] | None = None,
) -> None:
    if not isinstance(options, list) or len(options) != 4:
        rep.err(f"[{ctx}] options must have strictly 4 items, got {len(options) if isinstance(options, list) else type(options).__name__}")
        return
    keys = [o.get("key") or o.get("id") for o in options]
    if keys != VALID_OPT_KEYS:
        rep.err(f"[{ctx}] option keys must be strictly {VALID_OPT_KEYS}, got {keys}")
    pass_count = 0
    for o in options:
        k = o.get("key") or o.get("id") or "?"
        if not str(o.get("text") or "").strip():
            rep.err(f"[{ctx} opt {k}] empty text")
        outcome = o.get("outcome")
        if outcome == "pass":
            pass_count += 1
        elif outcome == "fail" or (allow_retrigger and outcome == "retrigger_tag"):
            mtag = str(o.get("misconceptionTag") or "").strip()
            if not allow_retrigger and not mtag:
                rep.err(f"[{ctx} opt {k}] fail option missing misconceptionTag")
            if mtag and valid_tags is not None and mtag not in valid_tags and mtag not in VALID_AUX_DISTRACTOR_TAGS:
                rep.warn(f"[{ctx} opt {k}] misconceptionTag={mtag!r} not in subject graph or standard aux tags")
        else:
            rep.err(f"[{ctx} opt {k}] invalid outcome={outcome!r}")
        diag = str(o.get("diagnostic") or "").strip()
        if not diag and opt_diagnostics_map:
            diag = str(opt_diagnostics_map.get(k) or "").strip()
        if not diag:
            rep.err(f"[{ctx} opt {k}] missing diagnostic explanation")
    if pass_count != 1:
        rep.err(f"[{ctx}] must have strictly 1 'pass' option, found {pass_count}")


def load_subject_context(root: Path, subject: str, rep: Report) -> dict[str, Any]:
    cfg = SUBJECT_PATHS[subject]
    curr = root / cfg["curr"]
    concepts: dict[str, Any] = {}
    tags: set[str] = set()
    exam_points: dict[str, Any] = {}
    synthesis_nodes: dict[str, Any] = {}

    for gname in cfg["graphs"]:
        gpath = curr / gname
        if not gpath.is_file():
            rep.err(f"[{subject}] missing core graph {gpath}")
            continue
        rep.stats["graphs"] += 1
        gdata = load_json(gpath)
        local_concepts: dict[str, Any] = {}
        for c in gdata.get("concepts", []):
            cid = c.get("id")
            if not cid or cid in local_concepts:
                rep.err(f"[{gname}] missing or duplicate concept id={cid!r}")
                continue
            if not c.get("stdCodes"):
                rep.err(f"[{gname}] concept {cid} missing stdCodes")
            local_concepts[cid] = c
            concepts[cid] = c
            tags.update(c.get("misconceptionTags", []))
        check_dag(local_concepts, gdata.get("edges", []), gname, rep)

        for ep in gdata.get("examPoints", []):
            epid = ep.get("id")
            if not epid or epid in exam_points:
                rep.err(f"[{gname}] missing or duplicate examPoint id={epid!r}")
                continue
            if ep.get("conceptId") not in concepts:
                rep.err(f"[{gname}] examPoint {epid} references unknown conceptId={ep.get('conceptId')!r}")
            w = ep.get("examWeight")
            if not isinstance(w, int) or not (1 <= w <= 5):
                rep.err(f"[{gname}] examPoint {epid} examWeight must be int 1..5, got {w!r}")
            if ep.get("frequency") not in VALID_FREQUENCIES:
                rep.err(f"[{gname}] examPoint {epid} invalid frequency={ep.get('frequency')!r}")
            if not str(ep.get("scoreShare") or "").strip():
                rep.err(f"[{gname}] examPoint {epid} missing scoreShare")
            if not isinstance(ep.get("testTypes"), list) or not ep["testTypes"]:
                rep.err(f"[{gname}] examPoint {epid} testTypes must be non-empty list")
            for t in ep.get("misconceptionTags", []):
                if t not in tags:
                    rep.warn(f"[{gname}] examPoint {epid} tag {t!r} not found in loaded concepts so far")
            for lb in ep.get("labBindings", []):
                if not lb.get("labId") or "subMode" not in lb or not lb.get("sceneLabel"):
                    rep.err(f"[{gname}] examPoint {epid} invalid labBinding={lb!r}")
            exam_points[epid] = ep
            rep.stats["exam_points"] += 1

        for sn in gdata.get("synthesisNodes", []):
            snid = sn.get("id")
            if not snid or snid in synthesis_nodes:
                rep.err(f"[{gname}] missing or duplicate synthesisNode id={snid!r}")
                continue
            if not str(sn.get("title") or "").strip():
                rep.err(f"[{gname}] synthesisNode {snid} missing title")
            if not sn.get("chapterIds"):
                rep.err(f"[{gname}] synthesisNode {snid} missing chapterIds")
            if sn.get("gradeBoundary") not in VALID_BOUNDARIES:
                rep.err(f"[{gname}] synthesisNode {snid} invalid gradeBoundary={sn.get('gradeBoundary')!r}")
            synthesis_nodes[snid] = sn
            rep.stats["synthesis_nodes"] += 1

    # Validate textbook editions against merged concepts/tags.
    for ed_name in cfg["editions"]:
        epath = curr / "editions" / ed_name
        if not epath.is_file():
            continue
        edata = load_json(epath)
        for ch in edata.get("chapters", []):
            for sec in ch.get("sections", []):
                cid = sec.get("conceptId")
                if cid and cid not in concepts:
                    rep.err(f"[{ed_name}] broken section conceptId={cid!r}")
                for t in sec.get("targetTags", []):
                    if t not in tags:
                        rep.err(f"[{ed_name}] broken section targetTag={t!r}")
            for exp in ch.get("experiments", []):
                for cid in exp.get("conceptIds", []):
                    if cid not in concepts:
                        rep.err(f"[{ed_name}] broken experiment conceptId={cid!r}")
                for t in exp.get("targetTags", []):
                    if t not in tags:
                        rep.err(f"[{ed_name}] broken experiment targetTag={t!r}")

    return {
        "curr": curr,
        "concepts": concepts,
        "tags": tags,
        "exam_points": exam_points,
        "synthesis_nodes": synthesis_nodes,
    }


def validate_pattern_file(
    pfile: Path,
    ctx_map: dict[str, dict[str, Any]],
    seen_pat_ids: dict[str, str],
    seen_var_ids: set[str],
    loaded_patterns: dict[str, dict[str, Any]],
    rep: Report,
    min_patterns: int = 3,
    max_patterns: int = 5,
) -> None:
    data = load_json(pfile)
    label = pfile.name
    rep.stats["pattern_files"] += 1

    if data.get("schemaVersion") != "2.0":
        rep.err(f"[{label}] schemaVersion must be '2.0', got {data.get('schemaVersion')!r}")
    subject = data.get("subject")
    if subject not in VALID_SUBJECTS:
        rep.err(f"[{label}] invalid subject={subject!r}")
        return
    ch_id = data.get("chapterId")
    if not isinstance(ch_id, int):
        rep.err(f"[{label}] chapterId must be int, got {ch_id!r}")
        return
    if not str(data.get("chapterName") or "").strip():
        rep.err(f"[{label}] missing chapterName")
    if "grade" not in data or not data.get("semester"):
        rep.err(f"[{label}] missing grade or semester")

    sctx = ctx_map[subject]
    patterns = data.get("patterns")
    if not isinstance(patterns, list):
        rep.err(f"[{label}] patterns must be a list")
        return
    if not (min_patterns <= len(patterns) <= max_patterns):
        rep.err(f"[{label}] expected {min_patterns}-{max_patterns} patterns, found {len(patterns)}")

    for pat in patterns:
        pid = str(pat.get("id") or "").strip()
        if not pid:
            rep.err(f"[{label}] pattern missing id")
            continue
        if pid in seen_pat_ids:
            rep.err(f"[{label}] duplicate pattern id={pid!r} (also in {seen_pat_ids[pid]})")
        seen_pat_ids[pid] = label
        loaded_patterns[pid] = pat
        rep.stats["patterns"] += 1

        if pat.get("subject") != subject:
            rep.err(f"[{pid}] subject mismatch ({pat.get('subject')!r} vs {subject!r})")
        if pat.get("chapterId") != ch_id:
            rep.err(f"[{pid}] chapterId mismatch ({pat.get('chapterId')!r} vs {ch_id!r})")
        for field in ("title", "examTag", "scoreRange", "modelStrategy"):
            if not str(pat.get(field) or "").strip():
                rep.err(f"[{pid}] missing required field '{field}'")
        if pat.get("frequency") not in VALID_FREQUENCIES:
            rep.err(f"[{pid}] invalid frequency={pat.get('frequency')!r}")
        for lf in ("conceptIds", "examPointIds", "triggerKeywords", "commonTraps", "scoringPoints"):
            if not isinstance(pat.get(lf), list) or not pat[lf]:
                rep.err(f"[{pid}] field '{lf}' must be a non-empty list")

        for cid in pat.get("conceptIds", []):
            if cid not in sctx["concepts"]:
                rep.err(f"[{pid}] unknown conceptId={cid!r}")
        if sctx["exam_points"]:
            for epid in pat.get("examPointIds", []):
                if epid not in sctx["exam_points"]:
                    rep.err(f"[{pid}] unknown examPointId={epid!r}")
                else:
                    ep_pats = sctx["exam_points"][epid].get("patternIds", [])
                    if pid not in ep_pats:
                        rep.err(f"[{pid}] broken bidirectional link: examPoint {epid} does not list {pid} in patternIds")
        for t in pat.get("misconceptionTags", []):
            if t not in sctx["tags"]:
                rep.err(f"[{pid}] unknown misconceptionTag={t!r}")

        lab = pat.get("labLink")
        if not isinstance(lab, dict):
            rep.err(f"[{pid}] missing labLink object")
        else:
            for k in ("term", "chapterId", "subMode", "labId", "label", "gradeBoundary"):
                if k not in lab or (isinstance(lab[k], str) and not lab[k].strip()):
                    rep.err(f"[{pid}] labLink missing '{k}'")
            if lab.get("gradeBoundary") not in VALID_BOUNDARIES:
                rep.err(f"[{pid}] invalid labLink.gradeBoundary={lab.get('gradeBoundary')!r}")

        variants = pat.get("variants")
        if not isinstance(variants, list) or not variants:
            rep.err(f"[{pid}] variants must be a non-empty list")
            continue
        tiers_seen: set[str] = set()
        for v in variants:
            vid = str(v.get("id") or "").strip()
            vctx = f"{pid}/{vid or '?'}"
            if not vid or vid in seen_var_ids:
                rep.err(f"[{vctx}] missing or duplicate variant id")
            seen_var_ids.add(vid)
            rep.stats["variants"] += 1

            tier = v.get("tier")
            if tier not in VALID_TIERS:
                rep.err(f"[{vctx}] invalid tier={tier!r}")
            else:
                tiers_seen.add(tier)
            stem = str(v.get("stem") or "").strip()
            if not stem:
                rep.err(f"[{vctx}] empty stem")
            if not str(v.get("solutionSummary") or "").strip():
                rep.err(f"[{vctx}] empty solutionSummary")
            if not isinstance(v.get("scoringPoints"), list) or not v["scoringPoints"]:
                rep.err(f"[{vctx}] scoringPoints must be non-empty list")

            validate_diagram_spec(v.get("diagramSpec"), stem, vctx, rep)
            check_explicit_g(v, stem, subject, ch_id, vctx, rep)
            validate_options_4(v.get("options"), vctx, sctx["tags"], rep, allow_retrigger=False)

        missing_tiers = VALID_TIERS - tiers_seen
        if missing_tiers:
            rep.err(f"[{pid}] variants missing required tiers: {sorted(missing_tiers)}")


def validate_zhongkao_file(zfile: Path, phy_ctx: dict[str, Any], rep: Report) -> set[str]:
    data = load_json(zfile)
    label = zfile.name
    if data.get("schemaVersion") != "2.0":
        rep.err(f"[{label}] schemaVersion must be '2.0'")
    models = data.get("models")
    if not isinstance(models, list):
        rep.err(f"[{label}] models must be a list")
        return set()

    codes_seen: set[str] = set()
    for m in models:
        code = str(m.get("code") or m.get("id") or "").strip()
        if not code or code in codes_seen:
            rep.err(f"[{label}] missing or duplicate zhongkao code={code!r}")
            continue
        codes_seen.add(code)
        rep.stats["zhongkao_models"] += 1

        if m.get("gradeBoundary") not in VALID_BOUNDARIES:
            rep.err(f"[{code}] invalid gradeBoundary={m.get('gradeBoundary')!r}")
        if not isinstance(m.get("prereqGrade9Concepts"), list):
            rep.err(f"[{code}] prereqGrade9Concepts must be a list")
        stem = str(m.get("problemStem") or "").strip()
        if not stem:
            rep.err(f"[{code}] empty problemStem")
        validate_diagram_spec(m.get("diagramSpec"), stem, code, rep)
        if m.get("gradeBoundary") == "G8_SYNC" and any(u in stem for u in ("重力", "压强", "浮力", "Pa")):
            if not str(m.get("explicitG") or "").strip():
                rep.err(f"[{code}] quantitative G8_SYNC model must specify explicitG")

        steps = m.get("steps")
        if not isinstance(steps, list) or len(steps) != 4:
            rep.err(f"[{code}] steps must have strictly 4 items, got {len(steps) if isinstance(steps, list) else type(steps).__name__}")
        else:
            for si, st in enumerate(steps):
                sctx = f"{code}/step{si + 1}"
                if not str(st.get("title") or "").strip() or not str(st.get("body") or "").strip():
                    rep.err(f"[{sctx}] missing title or body")
                ic = st.get("interactiveCheck")
                if not isinstance(ic, dict):
                    rep.err(f"[{sctx}] missing interactiveCheck")
                    continue
                mode = ic.get("mode")
                if not str(ic.get("prompt") or "").strip() or not str(ic.get("explanation") or "").strip() or not str(ic.get("scoringPoint") or "").strip():
                    rep.err(f"[{sctx}] interactiveCheck missing prompt/explanation/scoringPoint")
                if mode == "choice4":
                    opts = ic.get("options")
                    if not isinstance(opts, list) or len(opts) != 4:
                        rep.err(f"[{sctx}] choice4 must have strictly 4 options")
                    else:
                        keys = [o.get("key") or o.get("id") for o in opts]
                        if keys != VALID_OPT_KEYS:
                            rep.err(f"[{sctx}] choice4 keys must be {VALID_OPT_KEYS}, got {keys}")
                        for o in opts:
                            if not str(o.get("text") or "").strip():
                                rep.err(f"[{sctx}] choice4 option has empty text")
                    if ic.get("correctKey") not in VALID_OPT_KEYS:
                        rep.err(f"[{sctx}] choice4 correctKey must be in {VALID_OPT_KEYS}")
                elif mode == "fillin":
                    acc = ic.get("accepted")
                    ok = (isinstance(acc, str) and bool(acc.strip())) or (isinstance(acc, list) and bool(acc))
                    if not ok:
                        rep.err(f"[{sctx}] fillin requires non-empty 'accepted'")
                else:
                    rep.err(f"[{sctx}] invalid interactiveCheck.mode={mode!r}")

        quizzes = m.get("variantQuizzes")
        if not isinstance(quizzes, list) or len(quizzes) < 2:
            rep.err(f"[{code}] variantQuizzes must have >= 2 items")
        else:
            for qi, q in enumerate(quizzes):
                qctx = f"{code}/quiz{qi + 1}"
                qstem = str(q.get("stem") or "").strip()
                if not qstem:
                    rep.err(f"[{qctx}] empty stem")
                validate_diagram_spec(q.get("diagramSpec"), qstem, qctx, rep)
                validate_options_4(q.get("options"), qctx, phy_ctx["tags"], rep, allow_retrigger=False)

        rel = m.get("relatedLab")
        if not isinstance(rel, dict):
            rep.err(f"[{code}] missing relatedLab")
        else:
            for k in ("term", "chapterId", "subMode", "label", "linkKind"):
                if k not in rel:
                    rep.err(f"[{code}] relatedLab missing '{k}'")
            if rel.get("linkKind") not in VALID_LINK_KINDS:
                rep.err(f"[{code}] invalid relatedLab.linkKind={rel.get('linkKind')!r}")

    expected = {f"ZK-P0{i}" for i in range(1, 9)}
    missing = expected - codes_seen
    if missing:
        rep.err(f"[{label}] missing required Zhongkao models: {sorted(missing)}")
    return codes_seen


def validate_transfer_file(
    tfile: Path,
    subject: str,
    sctx: dict[str, Any],
    strict_v2: bool,
    rep: Report,
) -> None:
    data = load_json(tfile)
    label = tfile.name
    rep.stats["transfer_files"] += 1
    items = data.get("items", [])
    is_v2 = data.get("schemaVersion") == "2.0" or any(len(it.get("options", [])) == 4 for it in items)
    if not is_v2:
        rep.stats["transfer_legacy_files"] += 1
        if strict_v2:
            rep.err(f"[{label}] legacy v1.0 3-option transfer file (upgrade to v2.0 4-option required)")
        else:
            rep.warn(f"[{label}] legacy v1.0 transfer format ({len(items)} items, pending v2.0 4-option upgrade)")
        return

    ch_id = int(data.get("chapterId", 0))
    if not ch_id and isinstance(data.get("chapter"), str):
        m = re.search(r"(\d+)", data["chapter"])
        if m:
            ch_id = int(m.group(1))
    seen_ids: set[str] = set()
    for it in items:
        iid = str(it.get("id") or "").strip()
        ictx = f"{label}/{iid or '?'}"
        if not iid or iid in seen_ids:
            rep.err(f"[{ictx}] missing or duplicate item id")
        seen_ids.add(iid)
        rep.stats["transfer_v2_items"] += 1

        ttag = it.get("targetTag")
        if ttag not in sctx["tags"]:
            rep.err(f"[{ictx}] unknown targetTag={ttag!r}")
        stem = str(it.get("prompt") or it.get("stem") or "").strip()
        if not stem:
            rep.err(f"[{ictx}] missing prompt/stem")
        validate_diagram_spec(it.get("diagramSpec"), stem, ictx, rep)
        check_explicit_g(it, stem, subject, ch_id, ictx, rep)
        if it.get("difficulty") not in VALID_TIERS:
            rep.err(f"[{ictx}] invalid difficulty={it.get('difficulty')!r}")
        for req in ("patternId", "examPointId"):
            if not str(it.get(req) or "").strip():
                rep.err(f"[{ictx}] missing v2.0 field '{req}'")
        opt_diag_map = it.get("optionDiagnostics") if isinstance(it.get("optionDiagnostics"), dict) else None
        validate_options_4(
            it.get("options"),
            ictx,
            sctx["tags"],
            rep,
            allow_retrigger=True,
            opt_diagnostics_map=opt_diag_map,
        )


def check_graph_closures(
    subject: str,
    sctx: dict[str, Any],
    loaded_patterns: dict[str, dict[str, Any]],
    zk_codes: set[str],
    rep: Report,
) -> None:
    if loaded_patterns:
        for epid, ep in sctx["exam_points"].items():
            for pid in ep.get("patternIds", []):
                if pid not in loaded_patterns:
                    rep.err(f"[{subject}] examPoint {epid} references missing patternId={pid!r}")
        for snid, sn in sctx["synthesis_nodes"].items():
            for cid in sn.get("conceptIds", []):
                if cid not in sctx["concepts"]:
                    rep.err(f"[{subject}] synthesisNode {snid} unknown conceptId={cid!r}")
            for epid in sn.get("examPointIds", []):
                if epid not in sctx["exam_points"]:
                    rep.err(f"[{subject}] synthesisNode {snid} unknown examPointId={epid!r}")
            for pid in sn.get("patternIds", []):
                if pid not in loaded_patterns:
                    rep.err(f"[{subject}] synthesisNode {snid} unknown patternId={pid!r}")
            if subject == "physics" and zk_codes:
                for zkid in sn.get("zhongkaoModelIds", []):
                    if zkid not in zk_codes:
                        rep.err(f"[{subject}] synthesisNode {snid} unknown zhongkaoModelId={zkid!r}")


def run_codegen_check(root: Path, rep: Report) -> None:
    script = root / "tools" / "generate_problem_bank_rs.py"
    proc = subprocess.run(
        [sys.executable, str(script), "--subject", "physics", "--check"],
        cwd=str(root),
        capture_output=True,
        text=True,
        encoding="utf-8",
    )
    if proc.stdout.strip():
        print(proc.stdout.strip())
    if proc.stderr.strip():
        print(proc.stderr.strip(), file=sys.stderr)
    if proc.returncode != 0:
        rep.err(f"[codegen] generate_problem_bank_rs.py --check failed (exit {proc.returncode})")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Validate Schema v2.0 graphs, patterns, Zhongkao, and transfer banks.")
    parser.add_argument("--g8a", action="store_true", help="Validate Physics G8A (Ch1-5).")
    parser.add_argument("--g8b", action="store_true", help="Validate Physics G8B (Ch6-10).")
    parser.add_argument("--zhongkao", action="store_true", help="Validate Physics Zhongkao ZK-P01..P08.")
    parser.add_argument("--pilot-math", action="store_true", help="Validate Math pilot chapter(s) (>=4 patterns).")
    parser.add_argument("--pilot-chem", action="store_true", help="Validate Chem pilot chapter(s) (>=4 patterns).")
    parser.add_argument("--check-codegen", action="store_true", help="Verify zero-drift RS codegen.")
    parser.add_argument("--strict-transfer-v2", action="store_true", help="Fail on legacy 3-option transfer files.")
    parser.add_argument("--allow-missing", action="store_true", help="Do not fail if explicitly requested pattern files do not exist yet.")
    parser.add_argument("--file", type=Path, default=None, help="Validate a single JSON file.")
    args = parser.parse_args(argv)

    root = Path(__file__).resolve().parent.parent
    rep = Report()

    ctx_map: dict[str, dict[str, Any]] = {
        subj: load_subject_context(root, subj, rep) for subj in ("physics", "math", "chem")
    }

    seen_pat_ids: dict[str, str] = {}
    seen_var_ids: set[str] = set()
    loaded_by_subj: dict[str, dict[str, dict[str, Any]]] = {"physics": {}, "math": {}, "chem": {}}
    zk_codes: set[str] = set()

    if args.file:
        fpath = args.file if args.file.is_absolute() else (Path.cwd() / args.file)
        if not fpath.is_file():
            rep.err(f"[file] not found: {fpath}")
        else:
            data = load_json(fpath)
            if "models" in data:
                zk_codes = validate_zhongkao_file(fpath, ctx_map["physics"], rep)
            elif "patterns" in data:
                subj = data.get("subject", "physics")
                min_p = 4 if subj in ("math", "chem") else 3
                validate_pattern_file(
                    fpath, ctx_map, seen_pat_ids, seen_var_ids,
                    loaded_by_subj.get(subj, {}), rep, min_patterns=min_p,
                )
            elif "items" in data:
                name = fpath.name
                subj = "math" if name.startswith("math_") else ("chem" if name.startswith("chem_") else "physics")
                validate_transfer_file(fpath, subj, ctx_map[subj], args.strict_transfer_v2, rep)
            elif "concepts" in data:
                check_dag({c["id"]: c for c in data["concepts"]}, data.get("edges", []), fpath.name, rep)
            else:
                rep.err(f"[file] unrecognized Schema v2.0 JSON shape: {fpath.name}")
    else:
        any_filter = any((args.g8a, args.g8b, args.zhongkao, args.pilot_math, args.pilot_chem))
        run_all = not any_filter

        # Physics G8A patterns & transfer.
        if run_all or args.g8a:
            pdir = ctx_map["physics"]["curr"] / "patterns"
            files = sorted(pdir.glob("phy_ch0[1-5]_*.json")) if pdir.is_dir() else []
            if args.g8a and not files and not args.allow_missing:
                rep.err("[g8a] no pattern files found under patterns/phy_ch0[1-5]_*.json")
            for pf in files:
                validate_pattern_file(pf, ctx_map, seen_pat_ids, seen_var_ids, loaded_by_subj["physics"], rep)
            tdir = ctx_map["physics"]["curr"] / "transfer"
            for tf in sorted(tdir.glob("ch[1-5]_*.json")) if tdir.is_dir() else []:
                validate_transfer_file(tf, "physics", ctx_map["physics"], args.strict_transfer_v2, rep)

        # Physics G8B patterns & transfer.
        if run_all or args.g8b:
            pdir = ctx_map["physics"]["curr"] / "patterns"
            files = (
                sorted(pdir.glob("phy_ch0[6-9]_*.json")) + sorted(pdir.glob("phy_ch10_*.json"))
                if pdir.is_dir() else []
            )
            if args.g8b and not files and not args.allow_missing:
                rep.err("[g8b] no pattern files found under patterns/phy_ch0[6-9]_*.json or phy_ch10_*.json")
            for pf in files:
                validate_pattern_file(pf, ctx_map, seen_pat_ids, seen_var_ids, loaded_by_subj["physics"], rep)
            tdir = ctx_map["physics"]["curr"] / "transfer"
            tfiles = (
                sorted(tdir.glob("ch[6-9]_*.json")) + sorted(tdir.glob("ch10_*.json"))
                if tdir.is_dir() else []
            )
            for tf in tfiles:
                validate_transfer_file(tf, "physics", ctx_map["physics"], args.strict_transfer_v2, rep)

        # Physics Zhongkao models.
        if run_all or args.zhongkao:
            zfile = ctx_map["physics"]["curr"] / "patterns" / "phy_zhongkao_models.json"
            if zfile.is_file():
                zk_codes = validate_zhongkao_file(zfile, ctx_map["physics"], rep)
            elif args.zhongkao and not args.allow_missing:
                rep.err(f"[zhongkao] missing {zfile}")

        # Math pilot patterns.
        if run_all or args.pilot_math:
            pdir = ctx_map["math"]["curr"] / "patterns"
            files = sorted(pdir.glob("math_ch*.json")) if pdir.is_dir() else []
            if args.pilot_math and not files and not args.allow_missing:
                rep.err("[pilot-math] no pattern files found under Aero.Math.Kit/.../patterns/math_ch*.json")
            for pf in files:
                validate_pattern_file(pf, ctx_map, seen_pat_ids, seen_var_ids, loaded_by_subj["math"], rep, min_patterns=4)
            tdir = ctx_map["math"]["curr"] / "transfer"
            for tf in sorted(tdir.glob("math_ch*.json")) if tdir.is_dir() else []:
                validate_transfer_file(tf, "math", ctx_map["math"], args.strict_transfer_v2, rep)

        # Chem pilot patterns.
        if run_all or args.pilot_chem:
            pdir = ctx_map["chem"]["curr"] / "patterns"
            files = sorted(pdir.glob("chem_ch*.json")) if pdir.is_dir() else []
            if args.pilot_chem and not files and not args.allow_missing:
                rep.err("[pilot-chem] no pattern files found under Aero.Chemistry.Kit/.../patterns/chem_ch*.json")
            for pf in files:
                validate_pattern_file(pf, ctx_map, seen_pat_ids, seen_var_ids, loaded_by_subj["chem"], rep, min_patterns=4)
            tdir = ctx_map["chem"]["curr"] / "transfer"
            for tf in sorted(tdir.glob("chem_ch*.json")) if tdir.is_dir() else []:
                validate_transfer_file(tf, "chem", ctx_map["chem"], args.strict_transfer_v2, rep)

        if run_all:
            for subj in ("physics", "math", "chem"):
                check_graph_closures(subj, ctx_map[subj], loaded_by_subj[subj], zk_codes, rep)

    if args.check_codegen:
        run_codegen_check(root, rep)

    for w in rep.warnings:
        print(f"WARN: {w}")
    for e in rep.errors:
        print(f"ERROR: {e}")

    s = rep.stats
    print(
        f"SUMMARY: graphs={s['graphs']} examPoints={s['exam_points']} synthesisNodes={s['synthesis_nodes']} "
        f"patternFiles={s['pattern_files']} patterns={s['patterns']} variants={s['variants']} "
        f"zhongkao={s['zhongkao_models']} transferFiles={s['transfer_files']} "
        f"(v2Items={s['transfer_v2_items']}, legacyFiles={s['transfer_legacy_files']}) "
        f"warnings={len(rep.warnings)} errors={len(rep.errors)}"
    )
    return 1 if rep.errors else 0


if __name__ == "__main__":
    raise SystemExit(main())
