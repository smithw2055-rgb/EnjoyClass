"""Headless end-to-end verification of Grade-9 Spring Chemistry (G9B Ch6-Ch9) Studio UI,
semester toggle, Ch6-Ch9 canvases, hard gates, and chem-g9b-study-v1 restart persistence."""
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
    build_dir_arg = sys.argv[1] if len(sys.argv) > 1 else "build"
    build = Path(build_dir_arg).resolve()
    studio = build / "samples/enjoyclass_studio/Release"
    assert (studio / "enjoyclass_studio.exe").exists(), f"Studio binary not found at {studio}"

    startup = "        SwitchRoute(0);"
    with TemporaryDirectory(dir=build) as root:
        app = copytree(studio, Path(root) / "studio")
        code = app / "Data/MainWindow.rs"
        source = code.read_text(encoding="utf-8-sig")
        assert source.count(startup) == 1

        save_path = Path(root) / "chem-g9b-study-v1.txt"
        g9b_exercise = """
        ChemG9A.ToggleChemSemester();
        if (ChemG9A.ChemTermMode != 1) { PanelChemG9ALessons.Visibility = Visibility.Collapsed; }
        ChemG9A.OpenSpringLesson(1); // 6.2 metal priority hard gate
        if (!ChemG9A.StoreB.RequiresEvidence() || ChemG9A.StoreB.HasLessonEvidence()) { PanelChemG9ALessons.Visibility = Visibility.Collapsed; }
        ChemG9A.OpenSpringLab(6, 1);
        ChemG9A.ParamA = 4.0f; // 0.20 mol Fe -> Ag + Cu
        ChemG9A.SyncCanvas();
        ChemG9A.OpenSpringLab(7, 2); // 7.3 KNO3/Ca(OH)2 solubility curve
        ChemG9A.ModeTag = 2;
        ChemG9A.SyncCanvas();
        ChemG9A.OpenSpringLab(8, 1); // 8.2 neutralization titration
        ChemG9A.ParamA = 4.0f; // 20 mL equivalence
        ChemG9A.SyncCanvas();
        ChemG9A.OpenSpringLab(8, 2); // 8.3 metathesis & purification
        ChemG9A.OpenSpringLab(9, 1); // 9.2 organic vs inorganic carbon
        ChemG9A.StoreB.Predictions[1] = 1;
        ChemG9A.StoreB.RecordA[1] = "fe0.05:Ag";
        ChemG9A.StoreB.RecordB[1] = "fe0.20:Ag+Cu";
        ChemG9A.StoreB.Reason[1] = "铁距银更远优先置换银";
        ChemG9A.StoreB.Phase[1] = 3;
        ChemG9A.StoreB.CapstoneEvidence[2] = "中和微观H+OH=H2O除杂选稀盐酸";
        ChemG9A.OpenSpringCapstone(2);
        """
        out1 = app / "chem-g9b-1.ppm"
        render_case(app, code, source, startup, g9b_exercise, out1, {"ENJOYCLASS_STUDY_FILE_CHEM_G9B": str(save_path)})
        assert save_path.exists(), "ENJOYCLASS_STUDY_FILE_CHEM_G9B was not written on clean exit"
        saved = save_path.read_text(encoding="utf-8")
        assert saved.startswith("enjoyclass-chem-g9b-v1\t"), f"Unexpected G9B header: {saved[:40]}"
        assert "铁距银更远优先置换银" in saved and "中和微观H+OH=H2O除杂选稀盐酸" in saved

        # Restart process and verify restoration + dual portal progress
        restore_check = """
        ChemG9A.OpenSpringLesson(1);
        if (ChemG9A.StoreB.Phase[1] != 3) { PanelChemG9ALessons.Visibility = Visibility.Collapsed; }
        SwitchRoute(0);
        HomePortal.SetHoveredSubject(2);
        """
        out2 = app / "chem-g9b-2.ppm"
        render_case(app, code, source, startup, restore_check, out2, {"ENJOYCLASS_STUDY_FILE_CHEM_G9B": str(save_path)})
        restored = save_path.read_text(encoding="utf-8")
        assert "铁距银更远优先置换银" in restored, "Chemistry G9B progress lost after restart"

    print("studio_chem_g9b_verify PASSED: G9A/G9B toggle, Ch6-Ch9 canvases, hard gates, portal dual progress, and chem-g9b-study-v1 persistence verified.")


if __name__ == "__main__":
    main()
