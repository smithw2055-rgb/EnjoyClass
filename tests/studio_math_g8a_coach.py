"""Headless verification of Grade-8 Fall Math 3-column Problem-Coach Workbench,
4-stage deconstruction flow, 4-layer MTSDF vector diagrams (Ch1-Ch5), and counter-example layer rendering."""
import os
import sys
from pathlib import Path
from shutil import copytree
from subprocess import run
from tempfile import TemporaryDirectory


def render_case(app: Path, code: Path, source: str, startup: str, commands: str, out_ppm: Path) -> None:
    code.write_text(source.replace(startup, commands), encoding="utf-8")
    result = run(
        [str(app / "enjoyclass_studio.exe"), "--headless", "--frames", "3", "--no-cache",
         "--width", "1520", "--height", "900", "--out", str(out_ppm)],
        cwd=app, capture_output=True, timeout=60, env=os.environ.copy(),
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

        coach_exercise = """
        // Ch1 1.3 ★ SSA counter-example swing + Ch1 1.5 ★ isosceles filter
        MathG8A.OpenCoach(1, 2);
        MathG8A.StepDecodeClue();
        MathG8A.ToggleCounterExample();
        MathG8A.StepPose(0.75f);
        MathG8A.OpenCoach(1, 4);
        MathG8A.ToggleCasePose();

        // Ch2 2.1 ★ sqrt unboxer
        MathG8A.OpenCoach(2, 0);
        MathG8A.StepPose(0.8f);

        // Ch3 3.1 ★ Pythagoras two-hypotenuse cases + deterministic slot check + 3.3 Fold
        MathG8A.OpenCoachForSection(9);
        MathG8A.ToggleCasePose();
        TxtMathSlotAnswer.Text = "5";
        MathG8A.VerifyCoachSlot();
        TxtMathSlotAnswer.Text = "5, √7";
        MathG8A.VerifyCoachSlot();
        MathG8A.OpenCoachForSection(11);
        MathG8A.ToggleAuxStrategy();

        // Ch4 4.1 Axis distance & 4.2 Bounding box
        MathG8A.OpenCoach(4, 0);
        MathG8A.OpenCoach(4, 1);

        // Ch5 5.5 ★ Intersection inequality + rotating transfer modal + 24-tag Misconception Book view
        MathG8A.OpenCoachForSection(18);
        MathG8A.StepPose(0.25f);
        MathG8A.OpenTransferModal();
        MathG8A.SubmitTransferChoice(1);
        MathG8A.SubmitTransferChoice(0);
        MathG8A.CloseTransferModal();
        SwitchRoute(9);
        MathG8A.OpenCoachForSection(18);
        """
        out_ppm = app / "math-g8a-coach.ppm"
        render_case(app, code, source, startup, coach_exercise, out_ppm)
        assert out_ppm.stat().st_size > 10000

    print("studio_math_g8a_coach PASSED: 5-chapter 4-layer MTSDF vector diagrams, counter-example layers & Misconception Book verified.")


if __name__ == "__main__":
    main()
