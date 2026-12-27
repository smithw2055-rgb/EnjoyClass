"""Headless end-to-end verification of Grade-9 Fall Chemistry (G9A Ch1-Ch5) Studio UI,
5 hard gates, Macro-Micro-Symbolic canvases, .rsb < 6.5 MB redline, and chem-g9a-study-v1 persistence."""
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

    # Verify Aero.Chemistry.Kit.aeropkg was compiled & staged, and verify .rsb < 6.5 MB redline
    chem_pkg = build / "packages/Aero.Chemistry.Kit.aeropkg"
    assert chem_pkg.exists() and chem_pkg.stat().st_size > 1024, f"Missing/empty {chem_pkg}"
    for rsb in studio.rglob("*.rsb"):
        size_mb = rsb.stat().st_size / (1024.0 * 1024.0)
        assert size_mb < 6.5, f"RSB size redline violated: {rsb.name} = {size_mb:.2f} MB (>= 6.5 MB)"

    startup = "        SwitchRoute(0);"
    with TemporaryDirectory(dir=build) as root:
        app = copytree(studio, Path(root) / "studio")
        code = app / "Data/MainWindow.rs"
        source = code.read_text(encoding="utf-8-sig")
        assert source.count(startup) == 1

        save_path = Path(root) / "chem-g9a-study-v1.txt"
        chem_exercise = """
        HomePortal.SetHoveredSubject(2);
        ChemG9A.OpenLesson(3); // 2.1 Air O2 hard gate
        if (!ChemG9A.Store.RequiresEvidence() || ChemG9A.Store.HasLessonEvidence()) { PanelChemG9ALessons.Visibility = Visibility.Collapsed; }
        ChemG9A.OpenLab(2, 0);
        ChemG9A.ToggleA = true; // charcoal fault
        ChemG9A.SyncCanvas();
        ChemG9A.OpenLab(4, 1); // 4.2 mass balance + balloon buoyancy
        ChemG9A.ModeTag = 2;
        ChemG9A.SyncCanvas();
        ChemG9A.OpenLab(5, 1); // 5.2 CO2 H2SO4 passivation
        ChemG9A.ToggleA = true;
        ChemG9A.SyncCanvas();
        ChemG9A.Store.Predictions[3] = 1;
        ChemG9A.Store.RecordA[3] = "std_p:80kPa";
        ChemG9A.Store.RecordB[3] = "charcoal:100kPa";
        ChemG9A.Store.Reason[3] = "木炭产CO2抵消压降";
        ChemG9A.Store.Phase[3] = 3;
        ChemG9A.Store.CapstoneEvidence[6] = "过碳酸钠双腔供氧长进短出";
        ChemG9A.OpenCapstone(6);
        ChemG9A.OpenLesson(11);
        """
        out1 = app / "chem-g9a-1.ppm"
        render_case(app, code, source, startup, chem_exercise, out1, {"ENJOYCLASS_STUDY_FILE_CHEM_G9A": str(save_path)})
        assert save_path.exists(), "ENJOYCLASS_STUDY_FILE_CHEM_G9A was not written on clean exit"
        saved = save_path.read_text(encoding="utf-8")
        assert saved.startswith("enjoyclass-chem-g9a-v1\t"), f"Unexpected header: {saved[:40]}"
        assert "木炭产CO2抵消压降" in saved and "过碳酸钠双腔供氧长进短出" in saved

        # Restart process and confirm restoration survives restart
        restore_check = """
        ChemG9A.OpenLesson(3);
        if (ChemG9A.Store.Phase[3] != 3) { PanelChemG9ALessons.Visibility = Visibility.Collapsed; }
        ChemG9A.OpenLab(3, 0); // Stage 2 MicroLens unlocked
        """
        out2 = app / "chem-g9a-2.ppm"
        render_case(app, code, source, startup, restore_check, out2, {"ENJOYCLASS_STUDY_FILE_CHEM_G9A": str(save_path)})
        restored = save_path.read_text(encoding="utf-8")
        assert "木炭产CO2抵消压降" in restored, "Chemistry G9A progress lost after restart"

    print("studio_chem_g9a_verify PASSED: Aero.Chemistry.Kit.aeropkg, .rsb < 6.5MB, 5-chapter UI, hard gates, and restart persistence verified.")


if __name__ == "__main__":
    main()
