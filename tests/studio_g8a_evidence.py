"""Run actual G8A Studio twice; verify controlled evidence gates and local restart."""
import os
from pathlib import Path
from shutil import copytree
from subprocess import run
from tempfile import TemporaryDirectory

studio = Path("build/samples/enjoyclass_studio/Release").resolve()
startup = "        SwitchRoute(0);"
marker = "            StudySummary();"
first = """
        Lessons.OpenLesson(6); Lessons.Observe(1); Lessons.Observe(2); Lessons.AnswerLesson(2);
        Lessons.AdvanceLesson();
        if (Study.Phase[6] == 1)
        {
            Lessons.GoToLessonLab(); Capstones.RecordBench();
            if (Study.RecordA[6] == "")
            {
                Capstones.SetBenchPrediction(2); Bench.Seek(2, 0.3333333f); Capstones.RecordBench();
                Bench.Cycle(); Capstones.RecordBench();
            }
        }
        Lessons.OpenLesson(6); StudyReasonInput.Text = "光屏在像的位置也接不到像。"; Lessons.SaveLessonReason(); Lessons.AdvanceLesson(); Lessons.AnswerLesson(2);
        Lessons.OpenLesson(14); Lessons.GoToLessonLab(); Capstones.SetBenchPrediction(1); Bench.Cycle(); Capstones.RecordBench();
        Lessons.OpenLesson(18); Lessons.GoToLessonLab(); Capstones.SetBenchPrediction(1);
        Bench.Cycle(); Bench.Cycle(); Capstones.RecordBench(); Bench.Cycle(); Capstones.RecordBench();
        Lessons.OpenLesson(19); Lessons.GoToLessonLab(); ExtraSpeedInput.Text = "2"; Capstones.CheckSpeedReading(); Capstones.RecordBench();
        if (Study.RecordA[19] == "")
        {
            ExtraSpeedInput.Text = "3.33"; Capstones.CheckSpeedReading(); Capstones.RecordBench();
        }
        int cap = 0;
        while (cap < 9) { Capstones.OpenCapstone(cap); cap = cap + 1; }
        CapstoneInput.Text = "预测：冷杯先出水滴\\n对照：擦干杯壁";
        Capstones.RecordCapstone();
        Lessons.OpenLesson(14);
"""
second = """
        if (Study.Section == 14 && Study.Phase[6] == 3 && Study.RecordB[6].Contains("光屏") &&
            Study.RecordA[14].Contains("实验") && Study.RecordB[18].Contains("十次") &&
            Study.RecordA[19] != "" && Study.CapstoneEvidence[8].Contains("\\n"))
        {
            Lessons.OpenLesson(18);
        }
"""
with TemporaryDirectory(dir=studio.parents[2], prefix="g8a-integrated-") as folder:
    root = Path(folder)
    app = copytree(studio, root / "studio")
    script = app / "Data/MainWindow.rs"
    original = script.read_text(encoding="utf-8-sig")
    assert original.count(startup) == original.count(marker) == 1
    state = root / "progress.txt"
    env = {**os.environ, "ENJOYCLASS_STUDY_FILE": str(state)}

    def launch(src, name):
        script.write_text(src, encoding="utf-8")
        result = run([app / "enjoyclass_studio.exe", "--headless", "--no-cache",
                      "--frames", "3", "--width", "1520", "--height", "900",
                      "--out", root / f"{name}.ppm"], cwd=app, env=env,
                     capture_output=True, timeout=100)
        assert result.returncode == 0, (result.stdout + result.stderr).decode(errors="replace")

    launch(original.replace(startup, first), "records")
    rows = state.read_text(encoding="utf-8").splitlines()
    assert len(rows) == 32, rows
    assert rows[0].endswith("\t14"), rows[0]
    assert rows[7].startswith("3\t") and "替代物" in rows[7] and "光屏" in rows[7], rows[7]
    assert "对照" in rows[15] and "实验" in rows[15], rows[15]
    assert "一次" in rows[19] and "十次" in rows[19], rows[19]
    assert "3.33" in rows[20], rows[20]
    assert "冷杯" in rows[-1] and "%n" in rows[-1], rows[-1]
    launch(original.replace(marker, marker + second), "restored")
    assert state.read_text(encoding="utf-8").splitlines()[0].endswith("\t18"), "restore gate failed"
    print("Mirror, evaporation, stopwatch, speed calculation and capstone records passed; restart restored them.")
