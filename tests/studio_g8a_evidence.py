"""Run actual G8A Studio twice; verify controlled evidence gates and local restart."""
import os
from pathlib import Path
from shutil import copytree
from subprocess import run
from tempfile import TemporaryDirectory

studio = Path("build/samples/enjoyclass_studio/Release").resolve()
startup = "        SwitchRoute(0);"
marker = "        _studyDirty = false;\n        StudySummary();"
first = """
        OpenLesson(6); Observe(1); Observe(2); AnswerLesson(2);
        AdvanceLesson();
        if (_phase[6] == 1)
        {
            GoToLessonLab(); RecordBench();
            if (_recordA[6] == "")
            {
                SetBenchPrediction(2); Bench.Seek(2, 0.3333333f); RecordBench();
                Bench.Cycle(); RecordBench();
            }
        }
        OpenLesson(6); StudyReasonInput.Text = "光屏在像的位置也接不到像。"; SaveLessonReason(); AdvanceLesson(); AnswerLesson(2);
        OpenLesson(14); GoToLessonLab(); SetBenchPrediction(1); Bench.Cycle(); RecordBench();
        OpenLesson(18); GoToLessonLab(); SetBenchPrediction(1);
        Bench.Cycle(); Bench.Cycle(); RecordBench(); Bench.Cycle(); RecordBench();
        OpenLesson(19); GoToLessonLab(); ExtraSpeedInput.Text = "2"; CheckSpeedReading(); RecordBench();
        if (_recordA[19] == "")
        {
            ExtraSpeedInput.Text = "3.33"; CheckSpeedReading(); RecordBench();
        }
        int cap = 0;
        while (cap < 9) { OpenCapstone(cap); cap = cap + 1; }
        CapstoneInput.Text = "预测：冷杯先出水滴\\n对照：擦干杯壁";
        RecordCapstone();
        OpenLesson(14);
"""
second = """
        if (_section == 14 && _phase[6] == 3 && _recordB[6].Contains("光屏") &&
            _recordA[14].Contains("实验") && _recordB[18].Contains("十次") &&
            _recordA[19] != "" && _capstoneEvidence[8].Contains("\\n"))
        {
            OpenLesson(18);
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
