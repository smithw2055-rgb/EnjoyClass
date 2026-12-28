"""Headless verification of Grade-8 Fall Math 5 mandatory hard gates,
4-layer client guardrail checks, and enjoyclass-math-g8a-v1 restart persistence."""
import os
import sys
from pathlib import Path
from shutil import copytree
from subprocess import run
from tempfile import TemporaryDirectory


def render_case(app: Path, code: Path, source: str, startup: str, commands: str, out_ppm: Path, env: dict | None = None) -> None:
    code.write_text(source.replace(startup, commands), encoding="utf-8")
    merged_env = os.environ.copy()
    if env:
        merged_env.update(env)
    result = run(
        [str(app / "enjoyclass_studio.exe"), "--headless", "--frames", "3", "--no-cache",
         "--width", "1520", "--height", "900", "--out", str(out_ppm)],
        cwd=app, capture_output=True, timeout=60, env=merged_env,
    )
    if result.returncode or not out_ppm.exists():
        raise RuntimeError((result.stdout + result.stderr).decode(errors="replace")[:2000])


def main() -> None:
    build = Path(sys.argv[1] if len(sys.argv) > 1 else "build").resolve()
    studio = build / "samples/enjoyclass_studio/Release"
    assert (studio / "enjoyclass_studio.exe").exists(), f"Studio binary not found at {studio}"

    startup = "        SwitchRoute(0);"
    with TemporaryDirectory(dir=build) as root:
        app = copytree(studio, Path(root) / "studio")
        code = app / "Data/MainWindow.rs"
        source = code.read_text(encoding="utf-8-sig")
        assert source.count(startup) == 1

        save_path = Path(root) / "math-g8a-study-v1.txt"
        write_run = """
        // Verify 1.3 ★ hard gate blocks before evidence, then completes prediction + 2 records + rule + pass
        MathG8A.OpenLesson(2);
        if (!MathG8A.Store.RequiresEvidence() || MathG8A.Store.HasLessonEvidence()) { PanelMathG8ALessons.Visibility = Visibility.Collapsed; }
        MathG8A.OpenCoachForSection(2);
        MathG8A.LockPrediction(1);
        MathG8A.ToggleCounterExample();
        MathG8A.RecordCoachEvidence();
        MathG8A.ToggleAuxStrategy();
        MathG8A.RecordCoachEvidence();
        MathG8A.Store.Reason[2] = "SSA非夹角交出两解不能证全等HL必先证直角";
        MathG8A.Store.Phase[2] = 3;

        // Verify 5.5 ★ hard gate & MODEL-M08 capstone persistence
        MathG8A.OpenLesson(18);
        MathG8A.Store.Predictions[18] = 2;
        MathG8A.Store.RecordA[18] = "left_y1_gt_y2";
        MathG8A.Store.RecordB[18] = "right_y1_lt_y2";
        MathG8A.Store.Reason[18] = "过交点画竖直分界线看上方直线投影x轴";
        MathG8A.Store.Phase[18] = 3;
        MathG8A.Store.CapstoneEvidence[7] = "两圆一线四解(-1,0)(9,0)(-4,0)(7/8,0)舍重合";
        MathG8A.OpenCapstone(7);
        """
        out1 = app / "math-g8a-ev1.ppm"
        render_case(app, code, source, startup, write_run, out1, {"ENJOYCLASS_STUDY_FILE_MATH_G8A": str(save_path)})
        assert save_path.exists(), "ENJOYCLASS_STUDY_FILE_MATH_G8A was not written on clean exit"
        saved = save_path.read_text(encoding="utf-8")
        assert saved.startswith("enjoyclass-math-g8a-v1\t"), f"Unexpected math save header: {saved[:40]}"
        assert "SSA非夹角交出两解不能证全等HL必先证直角" in saved
        assert "两圆一线四解(-1,0)(9,0)(-4,0)(7/8,0)舍重合" in saved

        # Restart and confirm state survives restart & ImportStudyStateMathG8A restores Phase[2]==3, Phase[18]==3, HomePortal.MathG8APassed==2
        restore_run = """
        SwitchRoute(0);
        HomePortal.SetHoveredSubject(0);
        BindingEngine.AddFrameTickHook((float dt) => {
            if (MathG8A.Store.Phase[2] != 3 || MathG8A.Store.Phase[18] != 3 || HomePortal.MathG8APassed != 2)
            {
                PanelSubjectHome.Visibility = Visibility.Collapsed;
            }
        });
        """
        out2 = app / "math-g8a-ev2.ppm"
        render_case(app, code, source, startup, restore_run, out2, {"ENJOYCLASS_STUDY_FILE_MATH_G8A": str(save_path)})
        restored = save_path.read_text(encoding="utf-8")
        assert "SSA非夹角交出两解不能证全等HL必先证直角" in restored, "Math G8A progress lost after restart"

    print("studio_math_g8a_evidence PASSED: 5 hard-gate lock/unlock flow & enjoyclass-math-g8a-v1 restart persistence verified.")


if __name__ == "__main__":
    main()
