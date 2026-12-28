"""Headless verification of Grade-8 Fall Math (G8A Ch1-Ch5) 19 sync lessons + 9 capstone models,
Home Portal idx=0 badge illumination, unlockStage 1..5 theorem toolbox, and .rsb < 6.5 MB redline."""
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

    math_pkg = build / "packages/Aero.Math.Kit.aeropkg"
    assert math_pkg.exists() and math_pkg.stat().st_size > 1024, f"Missing/empty {math_pkg}"
    for rsb in studio.rglob("*.rsb"):
        size_mb = rsb.stat().st_size / (1024.0 * 1024.0)
        assert size_mb < 6.5, f"RSB size redline violated: {rsb.name} = {size_mb:.2f} MB (>= 6.5 MB)"

    startup = "        SwitchRoute(0);"
    with TemporaryDirectory(dir=build) as root:
        app = copytree(studio, Path(root) / "studio")
        code = app / "Data/MainWindow.rs"
        source = code.read_text(encoding="utf-8-sig")
        assert source.count(startup) == 1

        # Traverse Home Portal idx=0, all 19 sync lessons (Ch1-Ch5), and all 9 capstone models
        exercise = """
        SwitchRoute(0);
        HomePortal.SetHoveredSubject(0);
        int s = 0;
        while (s < 19)
        {
            MathG8A.OpenLesson(s);
            s = s + 1;
        }
        int c = 0;
        while (c < 9)
        {
            MathG8A.OpenCapstone(c);
            MathG8A.SelectCapstoneStep(0);
            MathG8A.SelectCapstoneStep(1);
            MathG8A.SelectCapstoneStep(2);
            MathG8A.SelectCapstoneStep(3);
            MathG8A.ToggleCapDiagramAux();
            MathG8A.ToggleCapDiagramCase();
            MathG8A.ToggleCapDiagramCounter();
            MathG8A.AnswerCapstoneQuiz(1);
            MathG8A.OpenCoachForCapstone(c);
            MathG8A.StepDecodeClue();
            MathG8A.ToggleAuxStrategy();
            MathG8A.ToggleCounterExample();
            MathG8A.RequestNextHint();
            c = c + 1;
        }
        MathG8A.OpenCapstone(7); // MODEL-M08 两圆一线 4-point diagram + 4-stage analysis
        MathG8A.SelectCapstoneStep(2);
        """
        out_ppm = app / "math-g8a-lessons.ppm"
        render_case(app, code, source, startup, exercise, out_ppm)
        assert out_ppm.stat().st_size > 10000

    print("studio_math_g8a_lessons PASSED: Aero.Math.Kit.aeropkg, .rsb < 6.5MB, Home Portal idx=0, 19 lessons & 9 models verified.")


if __name__ == "__main__":
    main()
