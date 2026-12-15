"""Validate the 22 lesson records and exercise the actual Studio controller headlessly."""
import json
import re
from pathlib import Path
from shutil import copytree
from subprocess import run
from tempfile import TemporaryDirectory

from PIL import Image

kit = Path("packages/Aero.Physics.Kit")
graph = json.loads((kit / "Resources/curriculum/core_graph_g8a.json").read_text(encoding="utf-8-sig"))
concepts = {c["id"] for c in graph["concepts"]}
assert len(concepts) == len(graph["concepts"])
for edge in graph["edges"]:
    assert edge["from"] in concepts and edge["to"] in concepts

data = (kit / "src/FallLesson.rs").read_text(encoding="utf-8-sig")
records = re.findall(r"if \(index == (\d+)\) \{ return new FallLesson\((.*?)\); \}", data, re.S)
expected = [f"{ch}.{n+1}" for ch, size in enumerate([4, 4, 5, 5, 4], 1) for n in range(size)]
assert len(records) == len(expected)
for i, (key, body) in enumerate(records):
    title, concept, goal, observations, rule, check, transfer, practice = re.findall(r'"([^"]+)"', body)
    assert len(practice.split("|")) == 3 and all(practice.split("|"))
    assert int(key) == i and title.split()[0] == expected[i]
    assert concept in concepts and goal and rule
    assert len(observations.split("|")) == 6 and all(observations.split("|"))
    for question in (check, transfer):
        prompt, a, b, c, correct, hint = question.split("|")
        assert prompt and hint and len({a, b, c}) == 3 and correct in ("0", "1", "2")
print("22 sections, 66 observations and 44 questions validated.")

build = Path("build").resolve()
studio = build / "samples/enjoyclass_studio/Release"
# Execute all transitions in the real controller. A failed condition hides the
# reader. The screenshot must contain the cyan progress sentinel at the end.
exercise = """
        bool passedAll = true;
        int sectionTest = 0;
        while (sectionTest < 22)
        {
            Lessons.OpenLesson(sectionTest);
            int first = Study.CurrentLesson.Check[4] == "0" ? 0 : (Study.CurrentLesson.Check[4] == "1" ? 1 : 2);
            int second = Study.CurrentLesson.Transfer[4] == "0" ? 0 : (Study.CurrentLesson.Transfer[4] == "1" ? 1 : 2);
            Lessons.AnswerLesson((first + 1) % 3);
            if (Study.Phase[sectionTest] != 0 || Study.Misses[sectionTest] != 1) { passedAll = false; }
            Lessons.AnswerLesson(first);
            Lessons.AdvanceLesson();
            if (Study.Phase[sectionTest] != 1) { passedAll = false; }
            Lessons.Observe(1);
            Lessons.Observe(2);
            if (Study.RequiresEvidence())
            {
                Lessons.AdvanceLesson();
                if (Study.Phase[sectionTest] != 1) { passedAll = false; }
                Lessons.GoToLessonLab();
                Capstones.RecordBench();
                if (Study.HasLessonEvidence()) { passedAll = false; }
                Capstones.SetBenchPrediction(1);
                if (sectionTest == 6)
                {
                    Bench.Seek(2, 0.3333333f);
                    Capstones.RecordBench();
                    if (Study.HasLessonEvidence()) { passedAll = false; }
                    Bench.Cycle();
                    Capstones.RecordBench();
                }
                if (sectionTest == 14) { Bench.Cycle(); Capstones.RecordBench(); }
                if (sectionTest == 18)
                {
                    Bench.Cycle(); Bench.Cycle();
                    Capstones.RecordBench();
                    if (Study.HasLessonEvidence()) { passedAll = false; }
                    Bench.Cycle();
                    Capstones.RecordBench();
                }
                if (!Study.HasLessonEvidence()) { passedAll = false; }
                Lessons.OpenLesson(sectionTest);
                Lessons.AdvanceLesson();
                if (Study.Phase[sectionTest] != 1) { passedAll = false; }
                StudyReasonInput.Text = "由对照记录判断，只改变一个条件。";
                Lessons.SaveLessonReason();
            }
            Lessons.AdvanceLesson();
            Lessons.AnswerLesson((second + 1) % 3);
            if (Study.Phase[sectionTest] != 2) { passedAll = false; }
            Lessons.AnswerLesson(second);
            if (Study.Phase[sectionTest] != 3) { passedAll = false; }
            if (Study.CurrentLesson.Lab > 0)
            {
                Lessons.GoToLessonLab();
                if (Study.LessonLabId() >= 100)
                {
                    if (ActiveRoute != 7 || Bench.Id != Study.LessonLabId()) { passedAll = false; }
                }
                else if (ActiveRoute < 1 || ActiveRoute > 5) { passedAll = false; }
                Lessons.OpenLesson(sectionTest);
                if (Study.Phase[sectionTest] != 3) { passedAll = false; }
            }
            sectionTest = sectionTest + 1;
        }
        Lessons.OpenLesson(8);
        Lessons.Observe(1);
        Lessons.ShowSolution = true;
        Lessons.DisplaySolution();
        if (!passedAll || Study.Phase[8] != 3) { PanelLessons.Visibility = Visibility.Collapsed; }
"""
with TemporaryDirectory(dir=build) as root:
    app = copytree(studio, Path(root) / "studio")
    code = app / "Data/MainWindow.rs"
    source = code.read_text(encoding="utf-8-sig")
    startup = "        SwitchRoute(0);"
    assert source.count(startup) == 1
    cases = {"map": startup, "complete": exercise}
    for i in range(22):
        cases[f"{i+1:02}"] = f"Lessons.OpenLesson({i}); Lessons.Observe(1); Lessons.Observe(2); Lessons.Observe({i % 3});"
    sheet = Image.new("RGB", (1200, 8*237), "#102030")
    for idx, (name, commands) in enumerate(cases.items()):
        code.write_text(source.replace(startup, commands), encoding="utf-8")
        out = app / "view.ppm"
        result = run([app / "enjoyclass_studio.exe", "--headless", "--frames", "3", "--no-cache",
                      "--width", "1520", "--height", "900", "--out", out], cwd=app,
                     capture_output=True, timeout=60)
        if result.returncode or not out.exists():
            raise RuntimeError((result.stdout + result.stderr).decode(errors="replace")[:1500])
        with Image.open(out) as frame:
            if name != "map":
                pixels = frame.crop((28, 116, 235, 154))
                assert any(g > 155 and b > 160 and r < 120 for r, g, b in
                           (pixels.getpixel((x, y)) for x in range(pixels.width)
                            for y in range(pixels.height))), name
            frame.save(build / f"lesson-{name}.png")
            sheet.paste(frame.resize((400, 237)), (idx % 3 * 400, idx // 3 * 237))
        print(f"Rendered {name}", flush=True)
    sheet.save(build / "lessons.png")
