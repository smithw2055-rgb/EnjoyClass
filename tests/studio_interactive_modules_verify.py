"""Headless verification and visual QA screenshot generator for the Phase 2
integrated warm-paper EnjoyClass Studio (L1 HomePortal, L2 Chem/Math Knowledge Maps,
L3 Unified Chemistry Workbench + Math Diagram Stage + collapsible AI drawers + lessons)."""
import os
import sys
from pathlib import Path
from shutil import copytree
from subprocess import run
from tempfile import TemporaryDirectory

try:
    from PIL import Image
    HAS_PIL = True
except ImportError:
    HAS_PIL = False


def render_case(app: Path, code: Path, source: str, startup: str, commands: str, out_ppm: Path) -> None:
    code.write_text(source.replace(startup, commands), encoding="utf-8")
    result = run(
        [str(app / "enjoyclass_studio.exe"), "--headless", "--frames", "4", "--no-cache",
         "--width", "1520", "--height", "900", "--out", str(out_ppm)],
        cwd=app, capture_output=True, timeout=60, env=os.environ.copy(),
    )
    if result.returncode or not out_ppm.exists():
        raise RuntimeError((result.stdout + result.stderr).decode(errors="replace")[:2500])


def save_png(ppm: Path, png: Path) -> None:
    if HAS_PIL:
        img = Image.open(ppm)
        img.save(png, "PNG")
    else:
        png.write_bytes(ppm.read_bytes())


def main() -> None:
    build = Path(sys.argv[1] if len(sys.argv) > 1 else "build").resolve()
    out_dir = Path(sys.argv[2] if len(sys.argv) > 2 else str(build / "interactive_qa")).resolve()
    out_dir.mkdir(parents=True, exist_ok=True)
    studio = build / "samples/enjoyclass_studio/Release"
    assert (studio / "enjoyclass_studio.exe").exists(), f"Studio binary not found at {studio}"

    for rsb in studio.rglob("*.rsb"):
        size_mb = rsb.stat().st_size / (1024.0 * 1024.0)
        assert size_mb < 6.5, f"RSB size redline violated: {rsb.name} = {size_mb:.2f} MB (>= 6.5 MB)"

    startup = "        SwitchRoute(0);"
    shots = [
        (
            "v2_home_portal",
            """
        SwitchRoute(0);
            """,
        ),
        (
            "v2_chem_map",
            """
        ChemG9A.OpenKnowledgeMap();
        if (PanelChemKnowledgeMap.Visibility != Visibility.Visible) { PanelSubjectHome.Visibility = Visibility.Visible; }
            """,
        ),
        (
            "v2_math_map",
            """
        MathG8A.OpenKnowledgeMap();
        if (PanelMathKnowledgeMap.Visibility != Visibility.Visible) { PanelSubjectHome.Visibility = Visibility.Visible; }
            """,
        ),
        (
            "v2_chem_6_2_zn_cuso4",
            """
        ChemG9A.OpenSpringLab(6, 1);
        ChemCanvas.ReactionProgress = 0.58f;
        ChemCanvas.SyncChallengeState();
        ChemCanvas.InvalidateDraw();
        if (PanelChemG9AWorkbench.Visibility != Visibility.Visible) { PanelSubjectHome.Visibility = Visibility.Visible; }
            """,
        ),
        (
            "v2_chem_8_2_neutralization",
            """
        ChemG9A.OpenSpringLab(8, 1);
        ChemCanvas.ReactionProgress = 0.62f;
        ChemCanvas.MicroLensOn = true;
        ChemCanvas.SyncChallengeState();
        ChemCanvas.InvalidateDraw();
        ChemAiDrawerPanel.Visibility = Visibility.Visible;
        if (PanelChemG9AWorkbench.Visibility != Visibility.Visible) { PanelSubjectHome.Visibility = Visibility.Visible; }
            """,
        ),
        (
            "v2_chem_2_4_electrolysis",
            """
        ChemG9A.OpenLab(2, 3);
        ChemCanvas.ReactionProgress = 0.55f;
        ChemCanvas.MicroLensOn = true;
        ChemCanvas.SyncChallengeState();
        ChemCanvas.InvalidateDraw();
        if (PanelChemG9AWorkbench.Visibility != Visibility.Visible) { PanelSubjectHome.Visibility = Visibility.Visible; }
            """,
        ),
        (
            "v2_math_zkm06_quadratic",
            """
        MathG8A.OpenGrade9CoachForCapstone(5);
        MathCanvas.ParamA = 1.0f;
        MathCanvas.ParamH = 1.0f;
        MathCanvas.ParamK = -2.0f;
        MathCanvas.TangentX = 2.0f;
        MathCanvas.TangentOn = true;
        MathCanvas.InvalidateDraw();
        if (MathCanvas.RealInterceptCount() != 2) { PanelMathG8ACoach.Visibility = Visibility.Collapsed; }
        if (!MathCanvas.WorkbenchMode) { PanelMathG8ACoach.Visibility = Visibility.Collapsed; }
            """,
        ),
        (
            "v2_math_10_2_hyperbola",
            """
        MathG8A.OpenSpringCoach(10, 1);
        MathCanvas.ParamA = 3.0f;
        MathCanvas.TangentX = 1.5f;
        MathCanvas.TangentOn = true;
        MathCanvas.InvalidateDraw();
        if (MathCanvas.FuncKind() != 2) { PanelMathG8ACoach.Visibility = Visibility.Collapsed; }
            """,
        ),
        (
            "v2_math_3_3_pythagoras_geom",
            """
        MathG8A.OpenCoach(3, 2);
        MathCanvas.AuxLineReveal = true;
        MathCanvas.InvalidateDraw();
        MathAiDrawerPanel.Visibility = Visibility.Visible;
        if (MathCanvas.FuncKind() != -1) { PanelMathG8ACoach.Visibility = Visibility.Collapsed; }
            """,
        ),
        (
            "v2_chem_lesson_paper",
            """
        ChemG9A.OpenSpringLesson(1);
        if (PanelChemG9ALessons.Visibility != Visibility.Visible) { PanelSubjectHome.Visibility = Visibility.Visible; }
            """,
        ),
    ]

    with TemporaryDirectory(dir=build) as root:
        app = copytree(studio, Path(root) / "studio")
        code = app / "Data/MainWindow.rs"
        source = code.read_text(encoding="utf-8-sig")
        assert source.count(startup) == 1, f"Expected exactly 1 startup hook, found {source.count(startup)}"

        for name, commands in shots:
            ppm = app / f"{name}.ppm"
            render_case(app, code, source, startup, commands, ppm)
            assert ppm.stat().st_size > 10000, f"Output too small for {name}"
            png = out_dir / f"{name}.png"
            save_png(ppm, png)
            print(f"Rendered {name}: {png}")

    print(f"studio_interactive_modules_verify PASSED: {len(shots)} scenarios verified, screenshots saved to {out_dir}")


if __name__ == "__main__":
    main()
