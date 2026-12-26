"""End-to-end headless verification of Grade-8 Spring 4 hard evidence gates, 9 capstones, and restart persistence."""
import os
from pathlib import Path
from shutil import copytree
from subprocess import run
from tempfile import TemporaryDirectory


def run_studio(app: Path, code: Path, source: str, startup: str, commands: str, out_ppm: Path, save_path: Path) -> None:
    code.write_text(source.replace(startup, commands), encoding="utf-8")
    env = os.environ.copy()
    env["ENJOYCLASS_STUDY_FILE_G8B"] = str(save_path)
    result = run(
        [app / "enjoyclass_studio.exe", "--headless", "--frames", "3", "--no-cache",
         "--width", "1520", "--height", "900", "--out", out_ppm],
        cwd=app, capture_output=True, timeout=60, env=env,
    )
    if result.returncode or not out_ppm.exists():
        raise RuntimeError((result.stdout + result.stderr).decode(errors="replace")[:1500])


def main() -> None:
    build = Path("build").resolve()
    studio = build / "samples/enjoyclass_studio/Release"
    startup = "        SwitchRoute(0);"

    with TemporaryDirectory(dir=build) as tmp:
        app = copytree(studio, Path(tmp) / "studio")
        code = app / "Data/MainWindow.rs"
        source = code.read_text(encoding="utf-8-sig")
        assert source.count(startup) == 1
        save_path = Path(tmp) / "g8b-evidence-v1.txt"

        # Phase 1: verify all 4 hard gates (6.3=idx2, 7.3=idx6, 8.2=idx9, 9.4=idx14) start locked,
        # complete 2 contrast evidence records + explanation on each, plus record all 9 capstones.
        phase1_cmd = """
        ToggleSemester();
        int[] gates = new int[4];
        gates[0] = 2; gates[1] = 6; gates[2] = 9; gates[3] = 14;
        int gi = 0;
        while (gi < 4)
        {
            int sec = gates[gi];
            G8B.OpenLesson(sec);
            if (!G8B.Store.RequiresEvidence()) { return; }
            if (G8B.Store.HasLessonEvidence()) { return; }
            G8B.Store.Observed[sec] = 7;
            G8B.Store.Predictions[sec] = 1;
            G8B.Store.RecordA[sec] = "condA_" + sec;
            G8B.Store.RecordB[sec] = "condB_" + sec;
            G8B.Store.Reason[sec] = "证据解释_" + sec;
            G8B.Store.Phase[sec] = 3;
            gi = gi + 1;
        }
        int ci = 0;
        while (ci < 9)
        {
            G8B.Store.CapstoneEvidence[ci] = "实践取证_" + ci;
            ci = ci + 1;
        }
        G8B.Store.MarkDirty();
        G8B.OpenMap();
        """
        run_studio(app, code, source, startup, phase1_cmd, app / "ev1.ppm", save_path)
        assert save_path.exists(), "ENJOYCLASS_STUDY_FILE_G8B not created"
        saved = save_path.read_text(encoding="utf-8")
        assert saved.startswith("enjoyclass-g8b-v1\t"), f"Bad header: {saved[:40]}"
        for sec in (2, 6, 9, 14):
            assert f"condA_{sec}" in saved and f"condB_{sec}" in saved and f"证据解释_{sec}" in saved, f"Missing gate {sec}"
        for ci in range(9):
            assert f"实践取证_{ci}" in saved, f"Missing capstone {ci}"

        # Phase 2: restart fresh Studio process and assert all 4 gates + 9 capstones survive round-trip
        phase2_cmd = """
        ToggleSemester();
        G8B.OpenMap();
        if (G8B.Store.PassedCount() != 4) { G8B.Store.CapstoneEvidence[0] = "LOST_COUNT"; G8B.Store.MarkDirty(); }
        """
        run_studio(app, code, source, startup, phase2_cmd, app / "ev2.ppm", save_path)
        reloaded = save_path.read_text(encoding="utf-8")
        assert "LOST_COUNT" not in reloaded, "Restart lost PassedCount() == 4 across hard gates"
        for sec in (2, 6, 9, 14):
            assert f"证据解释_{sec}" in reloaded, f"Restart lost hard-gate explanation for section {sec}"
        for ci in range(9):
            assert f"实践取证_{ci}" in reloaded, f"Restart lost capstone evidence {ci}"

    print("OK studio_g8b_evidence: all 4 hard gates (6.3/7.3/8.2/9.4), 9 capstones, and restart restore verified.")


if __name__ == "__main__":
    main()
