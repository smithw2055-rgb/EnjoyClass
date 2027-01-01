#!/usr/bin/env python3
"""Build-time generator: Curriculum JSON Schema v2.0 -> RealScript (.rs) pattern bank.

Generates compact, strongly-typed RealScript catalogs (AeroGUI2 C#-like subset,
NOT Rust) so runtime UI needs zero JSON parsing and stays strictly under the
compiled .rsb < 6.5 MB ceiling.

Usage:
  python tools/generate_problem_bank_rs.py --subject physics
  python tools/generate_problem_bank_rs.py --subject physics --check
  python tools/generate_problem_bank_rs.py --subject physics --dry-run
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path
from typing import Any

SUBJECT_CONFIG: dict[str, dict[str, Any]] = {
    "physics": {
        "module": "Aero.Physics.Kit",
        "kit_dir": "packages/Aero.Physics.Kit",
        "out_file": "src/GeneratedPhysicsPatternBank.rs",
        "graphs": ["core_graph_g8a.json", "core_graph_g8b.json"],
        "zhongkao_file": "phy_zhongkao_models.json",
        "class_prefix": "GeneratedPhysicsPatternBank",
    },
    "math": {
        "module": "Aero.Math.Kit",
        "kit_dir": "packages/Aero.Math.Kit",
        "out_file": "src/GeneratedMathPatternBank.rs",
        "graphs": ["core_graph_math_g8a.json", "core_graph_math_g8b.json"],
        "zhongkao_file": None,
        "class_prefix": "GeneratedMathPatternBank",
    },
    "chem": {
        "module": "Aero.Chemistry.Kit",
        "kit_dir": "packages/Aero.Chemistry.Kit",
        "out_file": "src/GeneratedChemPatternBank.rs",
        "graphs": ["core_graph_chem_g9a.json", "core_graph_chem_g9b.json"],
        "zhongkao_file": None,
        "class_prefix": "GeneratedChemPatternBank",
    },
}

WARN_SOURCE_BYTES = int(2.5 * 1024 * 1024)


def rs_str(value: Any) -> str:
    """Escape a Python value into a RealScript double-quoted string literal."""
    if value is None:
        s = ""
    else:
        s = str(value)
    s = s.replace("\ufeff", "").replace("\u2028", "\\n").replace("\u2029", "\\n")
    s = s.replace("\\", "\\\\")
    s = s.replace('"', '\\"')
    s = s.replace("\r", "\\r")
    s = s.replace("\n", "\\n")
    s = s.replace("\t", "\\t")
    return '"' + s + '"'


def pack_list(values: Any, sep: str) -> str:
    """Pack a JSON string/int list into a single delimited RealScript string."""
    if not values:
        return ""
    out: list[str] = []
    for item in values:
        text = str(item).replace(sep, " " if sep == "\n" else "/")
        out.append(text)
    return sep.join(out)


def load_json(path: Path) -> dict[str, Any]:
    return json.loads(path.read_text(encoding="utf-8-sig"))


def encode_diagram(spec: Any) -> tuple[str, str, str]:
    if not isinstance(spec, dict):
        return "", "", ""
    kind = str(spec.get("kind") or "")
    params = spec.get("params")
    params_json = json.dumps(params if isinstance(params, dict) else {}, ensure_ascii=False, separators=(",", ":"))
    caption = str(spec.get("caption") or "")
    return kind, params_json, caption


def collect_sources(
    root: Path,
    subject: str,
    curriculum_dir_override: Path | None,
    patterns_dir_override: Path | None,
) -> tuple[list[dict[str, Any]], list[dict[str, Any]], list[dict[str, Any]], list[dict[str, Any]]]:
    cfg = SUBJECT_CONFIG[subject]
    curr_dir = curriculum_dir_override if curriculum_dir_override else (root / cfg["kit_dir"] / "Resources" / "curriculum")
    pat_dir = patterns_dir_override if patterns_dir_override else (curr_dir / "patterns")

    exam_points: list[dict[str, Any]] = []
    synthesis_nodes: list[dict[str, Any]] = []
    for gname in cfg["graphs"]:
        gpath = curr_dir / gname
        if gpath.is_file():
            gdata = load_json(gpath)
            exam_points.extend(gdata.get("examPoints", []))
            synthesis_nodes.extend(gdata.get("synthesisNodes", []))

    chapter_banks: list[dict[str, Any]] = []
    zhongkao_models: list[dict[str, Any]] = []
    zk_name = cfg["zhongkao_file"]

    if pat_dir.is_dir():
        for pfile in sorted(pat_dir.glob("*.json")):
            if zk_name and pfile.name == zk_name:
                zdata = load_json(pfile)
                zhongkao_models.extend(zdata.get("models", []))
                continue
            pdata = load_json(pfile)
            if "patterns" in pdata:
                chapter_banks.append(pdata)

    chapter_banks.sort(key=lambda b: (int(b.get("chapterId", 0)), str(b.get("chapterName", ""))))
    zhongkao_models.sort(key=lambda m: str(m.get("code", m.get("id", ""))))
    return chapter_banks, exam_points, synthesis_nodes, zhongkao_models


def emit_option_call(opt: dict[str, Any]) -> str:
    key = opt.get("key") or opt.get("id") or ""
    text = opt.get("text") or ""
    outcome = opt.get("outcome") or "fail"
    is_pass = "true" if outcome == "pass" else "false"
    tag = opt.get("misconceptionTag") or ""
    diag = opt.get("diagnostic") or ""
    return (
        f"PatternBankOption.Make({rs_str(key)}, {rs_str(text)}, {is_pass}, "
        f"{rs_str(tag)}, {rs_str(diag)})"
    )


def emit_variant_lines(var_name: str, v: dict[str, Any], indent: str) -> list[str]:
    lines: list[str] = []
    opts = v.get("options", [])
    opt_var = f"{var_name}_opts"
    lines.append(f"{indent}PatternBankOption[] {opt_var} = new PatternBankOption[{len(opts)}];")
    for oi, opt in enumerate(opts):
        lines.append(f"{indent}{opt_var}[{oi}] = {emit_option_call(opt)};")
    d_kind, d_params, d_cap = encode_diagram(v.get("diagramSpec"))
    scoring = pack_list(v.get("scoringPoints", []), "\n")
    lines.append(
        f"{indent}PatternBankVariant {var_name} = PatternBankVariant.Make("
        f"{rs_str(v.get('id', ''))}, {rs_str(v.get('tier', ''))}, {rs_str(v.get('stem', ''))}, "
        f"{rs_str(v.get('explicitG', ''))}, {rs_str(d_kind)}, {rs_str(d_params)}, {rs_str(d_cap)}, "
        f"{opt_var}, {rs_str(v.get('solutionSummary', ''))}, {rs_str(scoring)});"
    )
    return lines


def generate_rs(
    subject: str,
    chapter_banks: list[dict[str, Any]],
    exam_points: list[dict[str, Any]],
    synthesis_nodes: list[dict[str, Any]],
    zhongkao_models: list[dict[str, Any]],
) -> tuple[str, dict[str, int]]:
    cfg = SUBJECT_CONFIG[subject]
    mod = cfg["module"]
    cls = cfg["class_prefix"]

    lines: list[str] = []
    lines.append("// AUTO-GENERATED by tools/generate_problem_bank_rs.py — DO NOT EDIT MANUALLY.")
    lines.append(f"// Source: {subject} Curriculum JSON Schema v2.0 (SSOT).")
    lines.append(f"module {mod};")
    lines.append("")

    # Compact data model classes (RealScript C#-like subset, explicit while loops only).
    lines.extend([
        "public class PatternBankOption",
        "{",
        '    public string Key { get; set; } = "";',
        '    public string Text { get; set; } = "";',
        "    public bool IsPass { get; set; } = false;",
        '    public string MisconceptionTag { get; set; } = "";',
        '    public string Diagnostic { get; set; } = "";',
        "",
        "    public static PatternBankOption Make(string key, string text, bool isPass, string tag, string diag)",
        "    {",
        "        PatternBankOption o = new PatternBankOption();",
        "        o.Key = key;",
        "        o.Text = text;",
        "        o.IsPass = isPass;",
        "        o.MisconceptionTag = tag;",
        "        o.Diagnostic = diag;",
        "        return o;",
        "    }",
        "}",
        "",
        "public class PatternBankVariant",
        "{",
        '    public string Id { get; set; } = "";',
        '    public string Tier { get; set; } = "";',
        '    public string Stem { get; set; } = "";',
        '    public string ExplicitG { get; set; } = "";',
        '    public string DiagramKind { get; set; } = "";',
        '    public string DiagramParamsJson { get; set; } = "";',
        '    public string DiagramCaption { get; set; } = "";',
        "    public PatternBankOption[] Options { get; set; }",
        '    public string SolutionSummary { get; set; } = "";',
        '    public string ScoringPointsPacked { get; set; } = "";',
        "",
        "    public static PatternBankVariant Make(",
        "        string id, string tier, string stem, string explicitG,",
        "        string diagKind, string diagParams, string diagCaption,",
        "        PatternBankOption[] options, string summary, string scoringPacked)",
        "    {",
        "        PatternBankVariant v = new PatternBankVariant();",
        "        v.Id = id;",
        "        v.Tier = tier;",
        "        v.Stem = stem;",
        "        v.ExplicitG = explicitG;",
        "        v.DiagramKind = diagKind;",
        "        v.DiagramParamsJson = diagParams;",
        "        v.DiagramCaption = diagCaption;",
        "        v.Options = options;",
        "        v.SolutionSummary = summary;",
        "        v.ScoringPointsPacked = scoringPacked;",
        "        return v;",
        "    }",
        "}",
        "",
        "public class PatternBankEntry",
        "{",
        '    public string Id { get; set; } = "";',
        '    public string Subject { get; set; } = "";',
        "    public int ChapterId { get; set; } = 0;",
        '    public string Title { get; set; } = "";',
        '    public string ExamTag { get; set; } = "";',
        '    public string Frequency { get; set; } = "";',
        '    public string ScoreRange { get; set; } = "";',
        '    public string ConceptIdsCsv { get; set; } = "";',
        '    public string ExamPointIdsCsv { get; set; } = "";',
        '    public string MisconceptionTagsCsv { get; set; } = "";',
        '    public string TriggerKeywordsPacked { get; set; } = "";',
        '    public string ModelStrategy { get; set; } = "";',
        '    public string CommonTrapsPacked { get; set; } = "";',
        '    public string ScoringPointsPacked { get; set; } = "";',
        "    public int LabTerm { get; set; } = 0;",
        "    public int LabChapterId { get; set; } = 0;",
        "    public int LabSubMode { get; set; } = 0;",
        '    public string LabId { get; set; } = "";',
        '    public string LabLabel { get; set; } = "";',
        '    public string LabGradeBoundary { get; set; } = "";',
        "    public PatternBankVariant[] Variants { get; set; }",
        "",
        "    public static PatternBankEntry Make(",
        "        string id, string subject, int chId, string title, string examTag,",
        "        string freq, string scoreRange, string conceptCsv, string epCsv,",
        "        string tagsCsv, string triggersPacked, string strategy,",
        "        string trapsPacked, string scoringPacked,",
        "        int labTerm, int labCh, int labSub, string labId, string labLabel, string labBound,",
        "        PatternBankVariant[] variants)",
        "    {",
        "        PatternBankEntry p = new PatternBankEntry();",
        "        p.Id = id;",
        "        p.Subject = subject;",
        "        p.ChapterId = chId;",
        "        p.Title = title;",
        "        p.ExamTag = examTag;",
        "        p.Frequency = freq;",
        "        p.ScoreRange = scoreRange;",
        "        p.ConceptIdsCsv = conceptCsv;",
        "        p.ExamPointIdsCsv = epCsv;",
        "        p.MisconceptionTagsCsv = tagsCsv;",
        "        p.TriggerKeywordsPacked = triggersPacked;",
        "        p.ModelStrategy = strategy;",
        "        p.CommonTrapsPacked = trapsPacked;",
        "        p.ScoringPointsPacked = scoringPacked;",
        "        p.LabTerm = labTerm;",
        "        p.LabChapterId = labCh;",
        "        p.LabSubMode = labSub;",
        "        p.LabId = labId;",
        "        p.LabLabel = labLabel;",
        "        p.LabGradeBoundary = labBound;",
        "        p.Variants = variants;",
        "        return p;",
        "    }",
        "}",
        "",
        "public class ExamPointBankEntry",
        "{",
        '    public string Id { get; set; } = "";',
        '    public string ConceptId { get; set; } = "";',
        '    public string Name { get; set; } = "";',
        "    public int ExamWeight { get; set; } = 0;",
        '    public string Frequency { get; set; } = "";',
        '    public string ScoreShare { get; set; } = "";',
        '    public string TestTypesCsv { get; set; } = "";',
        '    public string MisconceptionTagsCsv { get; set; } = "";',
        '    public string LabBindingsPacked { get; set; } = "";',
        '    public string PatternIdsCsv { get; set; } = "";',
        "",
        "    public static ExamPointBankEntry Make(",
        "        string id, string conceptId, string name, int weight, string freq,",
        "        string scoreShare, string testTypesCsv, string tagsCsv,",
        "        string labBindingsPacked, string patternIdsCsv)",
        "    {",
        "        ExamPointBankEntry e = new ExamPointBankEntry();",
        "        e.Id = id;",
        "        e.ConceptId = conceptId;",
        "        e.Name = name;",
        "        e.ExamWeight = weight;",
        "        e.Frequency = freq;",
        "        e.ScoreShare = scoreShare;",
        "        e.TestTypesCsv = testTypesCsv;",
        "        e.MisconceptionTagsCsv = tagsCsv;",
        "        e.LabBindingsPacked = labBindingsPacked;",
        "        e.PatternIdsCsv = patternIdsCsv;",
        "        return e;",
        "    }",
        "}",
        "",
        "public class SynthesisNodeBankEntry",
        "{",
        '    public string Id { get; set; } = "";',
        '    public string Title { get; set; } = "";',
        '    public string ChapterIdsCsv { get; set; } = "";',
        '    public string ConceptIdsCsv { get; set; } = "";',
        '    public string ExamPointIdsCsv { get; set; } = "";',
        '    public string PatternIdsCsv { get; set; } = "";',
        '    public string ZhongkaoModelIdsCsv { get; set; } = "";',
        '    public string GradeBoundary { get; set; } = "";',
        "",
        "    public static SynthesisNodeBankEntry Make(",
        "        string id, string title, string chCsv, string cCsv,",
        "        string epCsv, string pCsv, string zkCsv, string bound)",
        "    {",
        "        SynthesisNodeBankEntry s = new SynthesisNodeBankEntry();",
        "        s.Id = id;",
        "        s.Title = title;",
        "        s.ChapterIdsCsv = chCsv;",
        "        s.ConceptIdsCsv = cCsv;",
        "        s.ExamPointIdsCsv = epCsv;",
        "        s.PatternIdsCsv = pCsv;",
        "        s.ZhongkaoModelIdsCsv = zkCsv;",
        "        s.GradeBoundary = bound;",
        "        return s;",
        "    }",
        "}",
        "",
        "public class ZhongkaoStepEntry",
        "{",
        '    public string Title { get; set; } = "";',
        '    public string Body { get; set; } = "";',
        '    public string CheckMode { get; set; } = "";',
        '    public string CheckPrompt { get; set; } = "";',
        "    public PatternBankOption[] CheckOptions { get; set; }",
        '    public string CorrectKey { get; set; } = "";',
        '    public string Accepted { get; set; } = "";',
        '    public string Explanation { get; set; } = "";',
        '    public string ScoringPoint { get; set; } = "";',
        "",
        "    public static ZhongkaoStepEntry Make(",
        "        string title, string body, string mode, string prompt,",
        "        PatternBankOption[] options, string correctKey, string accepted,",
        "        string explanation, string scoringPoint)",
        "    {",
        "        ZhongkaoStepEntry st = new ZhongkaoStepEntry();",
        "        st.Title = title;",
        "        st.Body = body;",
        "        st.CheckMode = mode;",
        "        st.CheckPrompt = prompt;",
        "        st.CheckOptions = options;",
        "        st.CorrectKey = correctKey;",
        "        st.Accepted = accepted;",
        "        st.Explanation = explanation;",
        "        st.ScoringPoint = scoringPoint;",
        "        return st;",
        "    }",
        "}",
        "",
        "public class ZhongkaoModelV2Entry",
        "{",
        '    public string Id { get; set; } = "";',
        '    public string Code { get; set; } = "";',
        '    public string Title { get; set; } = "";',
        '    public string ExamTag { get; set; } = "";',
        '    public string GradeBoundary { get; set; } = "";',
        '    public string PrereqG9Csv { get; set; } = "";',
        '    public string ProblemStem { get; set; } = "";',
        '    public string ExplicitG { get; set; } = "";',
        '    public string DiagramKind { get; set; } = "";',
        '    public string DiagramParamsJson { get; set; } = "";',
        '    public string DiagramCaption { get; set; } = "";',
        "    public ZhongkaoStepEntry[] Steps { get; set; }",
        "    public PatternBankVariant[] VariantQuizzes { get; set; }",
        "    public int LabTerm { get; set; } = 0;",
        "    public int LabChapterId { get; set; } = 0;",
        "    public int LabSubMode { get; set; } = 0;",
        '    public string LabLabel { get; set; } = "";',
        '    public string LabLinkKind { get; set; } = "";',
        "",
        "    public static ZhongkaoModelV2Entry Make(",
        "        string id, string code, string title, string examTag, string bound,",
        "        string prereqCsv, string stem, string explicitG,",
        "        string diagKind, string diagParams, string diagCaption,",
        "        ZhongkaoStepEntry[] steps, PatternBankVariant[] quizzes,",
        "        int labTerm, int labCh, int labSub, string labLabel, string labKind)",
        "    {",
        "        ZhongkaoModelV2Entry m = new ZhongkaoModelV2Entry();",
        "        m.Id = id;",
        "        m.Code = code;",
        "        m.Title = title;",
        "        m.ExamTag = examTag;",
        "        m.GradeBoundary = bound;",
        "        m.PrereqG9Csv = prereqCsv;",
        "        m.ProblemStem = stem;",
        "        m.ExplicitG = explicitG;",
        "        m.DiagramKind = diagKind;",
        "        m.DiagramParamsJson = diagParams;",
        "        m.DiagramCaption = diagCaption;",
        "        m.Steps = steps;",
        "        m.VariantQuizzes = quizzes;",
        "        m.LabTerm = labTerm;",
        "        m.LabChapterId = labCh;",
        "        m.LabSubMode = labSub;",
        "        m.LabLabel = labLabel;",
        "        m.LabLinkKind = labKind;",
        "        return m;",
        "    }",
        "}",
        "",
    ])

    lines.append(f"public class {cls}")
    lines.append("{")

    total_patterns = 0
    total_variants = 0
    chapter_ids: list[int] = []
    method_count = 0

    lines.append("    public static string[] SplitPacked(string packed, string sep)")
    lines.append("    {")
    lines.append('        if (packed == null || packed == "") { return new string[0]; }')
    lines.append("        return packed.Split(sep);")
    lines.append("    }")
    lines.append("")
    method_count += 1

    # Emit per-chapter pattern builder methods to avoid giant function bodies.
    for bank in chapter_banks:
        ch_id = int(bank.get("chapterId", 0))
        chapter_ids.append(ch_id)
        pats = bank.get("patterns", [])
        total_patterns += len(pats)

        helper_names: list[str] = []
        for pi, pat in enumerate(pats):
            hname = f"Ch{ch_id:02d}Pat{pi:02d}"
            helper_names.append(hname)
            variants = pat.get("variants", [])
            total_variants += len(variants)
            lab = pat.get("labLink") or {}

            lines.append(f"    private static PatternBankEntry {hname}()")
            lines.append("    {")
            lines.append(f"        PatternBankVariant[] vs = new PatternBankVariant[{len(variants)}];")
            for vi, v in enumerate(variants):
                vvar = f"v{vi}"
                lines.extend(emit_variant_lines(vvar, v, "        "))
                lines.append(f"        vs[{vi}] = {vvar};")

            lines.append(
                "        return PatternBankEntry.Make("
                f"{rs_str(pat.get('id', ''))}, {rs_str(pat.get('subject', subject))}, {int(pat.get('chapterId', ch_id))}, "
                f"{rs_str(pat.get('title', ''))}, {rs_str(pat.get('examTag', ''))}, "
                f"{rs_str(pat.get('frequency', ''))}, {rs_str(pat.get('scoreRange', ''))}, "
                f"{rs_str(pack_list(pat.get('conceptIds', []), ','))}, "
                f"{rs_str(pack_list(pat.get('examPointIds', []), ','))}, "
                f"{rs_str(pack_list(pat.get('misconceptionTags', []), ','))}, "
                f"{rs_str(pack_list(pat.get('triggerKeywords', []), chr(10)))}, "
                f"{rs_str(pat.get('modelStrategy', ''))}, "
                f"{rs_str(pack_list(pat.get('commonTraps', []), chr(10)))}, "
                f"{rs_str(pack_list(pat.get('scoringPoints', []), chr(10)))}, "
                f"{int(lab.get('term', 0))}, {int(lab.get('chapterId', ch_id))}, {int(lab.get('subMode', 0))}, "
                f"{rs_str(lab.get('labId', ''))}, {rs_str(lab.get('label', ''))}, {rs_str(lab.get('gradeBoundary', 'G8_SYNC'))}, vs);"
            )
            lines.append("    }")
            lines.append("")
            method_count += 1

        lines.append(f"    public static PatternBankEntry[] Ch{ch_id:02d}Patterns()")
        lines.append("    {")
        lines.append(f"        PatternBankEntry[] arr = new PatternBankEntry[{len(helper_names)}];")
        for idx, hname in enumerate(helper_names):
            lines.append(f"        arr[{idx}] = {hname}();")
        lines.append("        return arr;")
        lines.append("    }")
        lines.append("")
        method_count += 1

    # Chapter dispatcher.
    lines.append("    public static PatternBankEntry[] GetPatternsForChapter(int ch)")
    lines.append("    {")
    for ch_id in chapter_ids:
        lines.append(f"        if (ch == {ch_id}) {{ return Ch{ch_id:02d}Patterns(); }}")
    lines.append("        return new PatternBankEntry[0];")
    lines.append("    }")
    lines.append("")
    method_count += 1

    lines.append("    public static int[] GetChapterIds()")
    lines.append("    {")
    lines.append(f"        int[] ids = new int[{len(chapter_ids)}];")
    for idx, ch_id in enumerate(chapter_ids):
        lines.append(f"        ids[{idx}] = {ch_id};")
    lines.append("        return ids;")
    lines.append("    }")
    lines.append("")
    method_count += 1

    lines.append("    public static PatternBankEntry FindPatternById(string patternId)")
    lines.append("    {")
    lines.append('        if (patternId == null || patternId == "") { return null; }')
    lines.append("        int[] chs = GetChapterIds();")
    lines.append("        int ci = 0;")
    lines.append("        while (ci < chs.Length)")
    lines.append("        {")
    lines.append("            PatternBankEntry[] pats = GetPatternsForChapter(chs[ci]);")
    lines.append("            int pi = 0;")
    lines.append("            while (pi < pats.Length)")
    lines.append("            {")
    lines.append("                if (pats[pi].Id == patternId) { return pats[pi]; }")
    lines.append("                pi = pi + 1;")
    lines.append("            }")
    lines.append("            ci = ci + 1;")
    lines.append("        }")
    lines.append("        return null;")
    lines.append("    }")
    lines.append("")
    method_count += 1

    # Exam points & synthesis nodes from core_graph_*.json.
    lines.append("    public static ExamPointBankEntry[] GetExamPoints()")
    lines.append("    {")
    lines.append(f"        ExamPointBankEntry[] arr = new ExamPointBankEntry[{len(exam_points)}];")
    for idx, ep in enumerate(exam_points):
        bindings_packed = pack_list(
            [f"{b.get('labId', '')}:{b.get('subMode', '')}:{b.get('sceneLabel', '')}" for b in ep.get("labBindings", [])],
            "\n",
        )
        lines.append(
            f"        arr[{idx}] = ExamPointBankEntry.Make("
            f"{rs_str(ep.get('id', ''))}, {rs_str(ep.get('conceptId', ''))}, {rs_str(ep.get('name', ''))}, "
            f"{int(ep.get('examWeight', 0))}, {rs_str(ep.get('frequency', ''))}, {rs_str(ep.get('scoreShare', ''))}, "
            f"{rs_str(pack_list(ep.get('testTypes', []), ','))}, "
            f"{rs_str(pack_list(ep.get('misconceptionTags', []), ','))}, "
            f"{rs_str(bindings_packed)}, "
            f"{rs_str(pack_list(ep.get('patternIds', []), ','))});"
        )
    lines.append("        return arr;")
    lines.append("    }")
    lines.append("")
    method_count += 1

    lines.append("    public static SynthesisNodeBankEntry[] GetSynthesisNodes()")
    lines.append("    {")
    lines.append(f"        SynthesisNodeBankEntry[] arr = new SynthesisNodeBankEntry[{len(synthesis_nodes)}];")
    for idx, sn in enumerate(synthesis_nodes):
        lines.append(
            f"        arr[{idx}] = SynthesisNodeBankEntry.Make("
            f"{rs_str(sn.get('id', ''))}, {rs_str(sn.get('title', ''))}, "
            f"{rs_str(pack_list(sn.get('chapterIds', []), ','))}, "
            f"{rs_str(pack_list(sn.get('conceptIds', []), ','))}, "
            f"{rs_str(pack_list(sn.get('examPointIds', []), ','))}, "
            f"{rs_str(pack_list(sn.get('patternIds', []), ','))}, "
            f"{rs_str(pack_list(sn.get('zhongkaoModelIds', []), ','))}, "
            f"{rs_str(sn.get('gradeBoundary', 'G8_SYNC'))});"
        )
    lines.append("        return arr;")
    lines.append("    }")
    lines.append("")
    method_count += 1

    # Zhongkao capstone models (per-model helper methods).
    zk_helpers: list[str] = []
    for zi, zm in enumerate(zhongkao_models):
        zh = f"ZkModel{zi:02d}"
        zk_helpers.append(zh)
        steps = zm.get("steps", [])
        quizzes = zm.get("variantQuizzes", [])
        d_kind, d_params, d_cap = encode_diagram(zm.get("diagramSpec"))
        rel = zm.get("relatedLab") or {}

        lines.append(f"    private static ZhongkaoModelV2Entry {zh}()")
        lines.append("    {")
        lines.append(f"        ZhongkaoStepEntry[] steps = new ZhongkaoStepEntry[{len(steps)}];")
        for si, st in enumerate(steps):
            ic = st.get("interactiveCheck") or {}
            ic_opts = ic.get("options") or []
            sopt_var = f"s{si}_opts"
            lines.append(f"        PatternBankOption[] {sopt_var} = new PatternBankOption[{len(ic_opts)}];")
            for oi, opt in enumerate(ic_opts):
                lines.append(f"        {sopt_var}[{oi}] = {emit_option_call(opt)};")
            acc_raw = ic.get("accepted", "")
            acc_str = pack_list(acc_raw, "|") if isinstance(acc_raw, list) else str(acc_raw or "")
            lines.append(
                f"        steps[{si}] = ZhongkaoStepEntry.Make("
                f"{rs_str(st.get('title', ''))}, {rs_str(st.get('body', ''))}, "
                f"{rs_str(ic.get('mode', 'choice4'))}, {rs_str(ic.get('prompt', ''))}, "
                f"{sopt_var}, {rs_str(ic.get('correctKey', ''))}, {rs_str(acc_str)}, "
                f"{rs_str(ic.get('explanation', ''))}, {rs_str(ic.get('scoringPoint', ''))});"
            )

        lines.append(f"        PatternBankVariant[] quizzes = new PatternBankVariant[{len(quizzes)}];")
        for qi, q in enumerate(quizzes):
            qvar = f"q{qi}"
            lines.extend(emit_variant_lines(qvar, q, "        "))
            lines.append(f"        quizzes[{qi}] = {qvar};")

        lines.append(
            "        return ZhongkaoModelV2Entry.Make("
            f"{rs_str(zm.get('id', ''))}, {rs_str(zm.get('code', ''))}, {rs_str(zm.get('title', ''))}, "
            f"{rs_str(zm.get('examTag', ''))}, {rs_str(zm.get('gradeBoundary', 'G9_SPECIAL'))}, "
            f"{rs_str(pack_list(zm.get('prereqGrade9Concepts', []), chr(10)))}, "
            f"{rs_str(zm.get('problemStem', ''))}, {rs_str(zm.get('explicitG', ''))}, "
            f"{rs_str(d_kind)}, {rs_str(d_params)}, {rs_str(d_cap)}, "
            f"steps, quizzes, {int(rel.get('term', 1))}, {int(rel.get('chapterId', 9))}, "
            f"{int(rel.get('subMode', 0))}, {rs_str(rel.get('label', ''))}, {rs_str(rel.get('linkKind', 'G9_TOPIC'))});"
        )
        lines.append("    }")
        lines.append("")
        method_count += 1

    lines.append("    public static ZhongkaoModelV2Entry[] GetZhongkaoModels()")
    lines.append("    {")
    lines.append(f"        ZhongkaoModelV2Entry[] arr = new ZhongkaoModelV2Entry[{len(zk_helpers)}];")
    for idx, zh in enumerate(zk_helpers):
        lines.append(f"        arr[{idx}] = {zh}();")
    lines.append("        return arr;")
    lines.append("    }")
    lines.append("")
    method_count += 1

    # Summary accessors.
    has_content = "true" if (total_patterns > 0 or len(zhongkao_models) > 0 or len(exam_points) > 0) else "false"
    lines.extend([
        f"    public static int ChapterCount() {{ return {len(chapter_ids)}; }}",
        f"    public static int PatternCount() {{ return {total_patterns}; }}",
        f"    public static int VariantCount() {{ return {total_variants}; }}",
        f"    public static int ExamPointCount() {{ return {len(exam_points)}; }}",
        f"    public static int SynthesisNodeCount() {{ return {len(synthesis_nodes)}; }}",
        f"    public static int ZhongkaoModelCount() {{ return {len(zhongkao_models)}; }}",
        f"    public static bool HasContent() {{ return {has_content}; }}",
        "}",
        "",
    ])
    method_count += 7

    stats = {
        "chapters": len(chapter_ids),
        "patterns": total_patterns,
        "variants": total_variants,
        "exam_points": len(exam_points),
        "synthesis_nodes": len(synthesis_nodes),
        "zhongkao_models": len(zhongkao_models),
        "methods": method_count,
    }
    return "\n".join(lines), stats


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Generate RealScript pattern bank from JSON Schema v2.0.")
    parser.add_argument("--subject", choices=sorted(SUBJECT_CONFIG.keys()), default="physics")
    parser.add_argument("--check", action="store_true", help="Zero-drift check against existing generated .rs file.")
    parser.add_argument("--dry-run", action="store_true", help="Preview stats without writing output.")
    parser.add_argument("--write-empty", action="store_true", help="Write stub .rs even when 0 pattern files exist.")
    parser.add_argument("--curriculum-dir", type=Path, default=None, help="Override curriculum root directory.")
    parser.add_argument("--patterns-dir", type=Path, default=None, help="Override patterns directory.")
    parser.add_argument("--output", type=Path, default=None, help="Override output .rs file path.")
    args = parser.parse_args(argv)

    root = Path(__file__).resolve().parent.parent
    cfg = SUBJECT_CONFIG[args.subject]
    out_path = args.output if args.output else (root / cfg["kit_dir"] / cfg["out_file"])

    chapter_banks, exam_points, synthesis_nodes, zhongkao_models = collect_sources(
        root, args.subject, args.curriculum_dir, args.patterns_dir
    )

    has_any = bool(chapter_banks or zhongkao_models or exam_points or synthesis_nodes)
    source, stats = generate_rs(args.subject, chapter_banks, exam_points, synthesis_nodes, zhongkao_models)
    source_bytes = len(source.encode("utf-8"))
    stats["source_bytes"] = source_bytes

    summary = (
        f"[{args.subject}] chapters={stats['chapters']} patterns={stats['patterns']} "
        f"variants={stats['variants']} examPoints={stats['exam_points']} "
        f"synthesisNodes={stats['synthesis_nodes']} zhongkao={stats['zhongkao_models']} "
        f"methods={stats['methods']} size={source_bytes}B"
    )

    if source_bytes > WARN_SOURCE_BYTES:
        print(f"[WARN] Generated source exceeds 2.5 MB ({source_bytes} B); verify compiled .rsb < 6.5 MB!")

    if args.dry_run:
        print(f"DRY-RUN OK: {summary} -> {out_path}")
        return 0

    if args.check:
        if not has_any and not out_path.is_file():
            print(f"CHECK OK (empty/pending Wave 2): {summary}")
            return 0
        if not out_path.is_file():
            print(f"CHECK FAIL: Missing generated file {out_path}. Run without --check to generate.")
            return 1
        existing = out_path.read_text(encoding="utf-8")
        if existing.replace("\r\n", "\n") != source.replace("\r\n", "\n"):
            print(f"CHECK FAIL: Drift detected between JSON sources and {out_path}.")
            return 1
        print(f"CHECK OK (zero drift): {summary}")
        return 0

    if not has_any and not args.write_empty:
        print(f"SKIP (no v2.0 patterns/examPoints yet; use --write-empty to emit stub): {summary}")
        return 0

    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text(source, encoding="utf-8", newline="\n")
    print(f"GENERATED OK: {summary} -> {out_path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
