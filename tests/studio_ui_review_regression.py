"""Run the actual Studio scripts against a temporary profile and capture review screens."""
import os
from pathlib import Path
from shutil import copytree
from subprocess import run
from tempfile import TemporaryDirectory

from PIL import Image


START = "        SwitchRoute(0);"
CHECKS = """
        ChemG9A.OpenLab(5, 1);
        bool ok = !ChemCanvas.ChallengeCompleted && ChemCanvas.ReactionProgress == 0.0f
            && !ChemCanvas.PredictChecked[0] && !ChemCanvas.PredictChecked[1]
            && !ChemCanvas.PredictChecked[2] && !ChemCanvas.PredictChecked[3];
        ChemCanvas.ReactionProgress = 0.85f;
        ChemCanvas.SyncChallengeState();
        var progress = ChemCanvas.OnProgressChanged;
        progress(0.85f);
        ok = ok && !ChemCanvas.ChallengeCompleted && ChemG9A.Store.RecordA[14] == "";
        ChemCanvas.PredictChecked[0] = true;
        ChemCanvas.PredictChecked[1] = true;
        ChemCanvas.PredictChecked[2] = true;
        ChemCanvas.PredictChecked[3] = true;
        ChemCanvas.SyncChallengeState();
        ok = ok && !ChemCanvas.ChallengeCompleted;
        ChemCanvas.PredictChecked[2] = false;
        ChemCanvas.SyncChallengeState();
        progress(0.85f);
        ChemCanvas.ReactionProgress = 0.05f;
        ChemCanvas.SyncChallengeState();
        ok = ok && ChemCanvas.ChallengeCompleted && ChemG9A.Store.Phase[14] == 0;
        ChemG9A.OpenLab(5, 0);
        ok = ok && !ChemCanvas.ChallengeCompleted && !ChemCanvas.PredictChecked[0];
        ChemG9A.OpenLab(5, 1);
        ok = ok && ChemCanvas.ChallengeCompleted;
        ok = ok && !MathCh1TriangleRenderer.HingeCloses(4.0f)
            && MathCh1TriangleRenderer.HingeCloses(4.01f)
            && MathCh1TriangleRenderer.HingeCloses(9.99f)
            && !MathCh1TriangleRenderer.HingeCloses(10.0f);
        int reviewCase = 0;
        while (reviewCase < 3)
        {
            MathG8A.Store.LastCase[0] = reviewCase;
            MathG8A.OpenLesson(0);
            ok = ok && MathLessonStage.CaseIndex == (reviewCase == 0 ? 1 : 0)
                && MathLessonStage.AuxLineReveal == (reviewCase == 2);
            MathG8A.OpenCurrentCoach();
            ok = ok && MathCanvas.CaseIndex == MathLessonStage.CaseIndex
                && MathCanvas.AuxLineReveal == MathLessonStage.AuxLineReveal;
            reviewCase = reviewCase + 1;
        }
        ChemG9A.Store.Reason[14] = ok ? "review-pass" : "review-fail";
"""


def main():
    build = Path(__file__).resolve().parents[1] / "build"
    out = build / "ui-review"
    out.mkdir(exist_ok=True)
    with TemporaryDirectory(dir=build) as root:
        app = copytree(build / "samples/enjoyclass_studio/Release", Path(root) / "studio")
        code = app / "Data/MainWindow.rs"
        source = code.read_text(encoding="utf-8-sig")
        assert source.count(START) == 1
        for name, width, height, scene in [
            ("median", 1428, 758, ""),
            ("hinge", 1280, 720, "MathG8A.Store.LastCase[0] = 0; MathG8A.OpenLesson(0);"),
            ("reagents", 1280, 720, "ChemG9A.OpenLesson(14);"),
            ("seal", 1428, 758, "ChemG9A.Store.LastCase[14] = 1; ChemG9A.OpenLesson(14);"),
        ]:
            code.write_text(source.replace(START, CHECKS + scene), encoding="utf-8")
            profile = Path(root) / (name + ".txt")
            env = {k: v for k, v in os.environ.items() if not k.startswith("ENJOYCLASS_STUDY_FILE")}
            env["ENJOYCLASS_STUDY_FILE_CHEM_G9A"] = str(profile)
            ppm = app / (name + ".ppm")
            run([app / "enjoyclass_studio.exe", "--no-cache", "--headless", "--frames", "4",
                 "--width", str(width), "--height", str(height), "--out", ppm],
                cwd=app, env=env, check=True, timeout=90)
            row = next(line.split("\t") for line in profile.read_text(encoding="utf-8").splitlines()
                       if line.startswith("L\t14\t"))
            assert row[2] == "0" and row[6:10] == ["", "", "review-pass", "1"], row
            with Image.open(ppm) as img:
                assert img.size == (width, height)
                img.save(out / (name + ".png"))
            print(name, "passed", flush=True)


if __name__ == "__main__":
    main()
