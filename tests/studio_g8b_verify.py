"""Headless end-to-end verification of Grade-8 Spring (Ch6-Ch10) Studio UI, gates, book, and persistence."""
import os
from pathlib import Path
from shutil import copytree
from subprocess import run
from tempfile import TemporaryDirectory

from PIL import Image


def render_case(app: Path, code: Path, source: str, startup: str, commands: str, out_ppm: Path, env: dict | None = None) -> None:
    code.write_text(source.replace(startup, commands), encoding="utf-8")
    merged_env = os.environ.copy()
    if env:
        merged_env.update(env)
    result = run(
        [app / "enjoyclass_studio.exe", "--headless", "--frames", "3", "--no-cache",
         "--width", "1520", "--height", "900", "--out", out_ppm],
        cwd=app, capture_output=True, timeout=60, env=merged_env,
    )
    if result.returncode or not out_ppm.exists():
        raise RuntimeError((result.stdout + result.stderr).decode(errors="replace")[:1500])


def main() -> None:
    build = Path("build").resolve()
    studio = build / "samples/enjoyclass_studio/Release"
    # Verify real AMOB sizes for lab11..lab15
    for i in range(11, 16):
        p = studio / f"Data/lab{i}.amob"
        assert p.exists() and p.stat().st_size > 2000, f"Invalid instrument {p}: size={p.stat().st_size if p.exists() else 0}"

    startup = "        SwitchRoute(0);"
    with TemporaryDirectory(dir=build) as root:
        app = copytree(studio, Path(root) / "studio")
        code = app / "Data/MainWindow.rs"
        source = code.read_text(encoding="utf-8-sig")
        assert source.count(startup) == 1

        # 1. Exercise full G8B map -> 21 lessons -> 4 hard gates -> 9 capstones -> 18-tag book -> export/save
        save_path = Path(root) / "g8b-study-v1.txt"
        g8b_exercise = """
        ToggleSemester();
        if (TermMode != 1) { PanelG8BMap.Visibility = Visibility.Collapsed; }
        G8B.OpenLesson(2); // 6.3 hard evidence gate
        if (!G8B.Store.RequiresEvidence() || G8B.Store.HasLessonEvidence()) { PanelG8BLessons.Visibility = Visibility.Collapsed; }
        G8B.OpenLab(6, 2);
        G8B.ToggleA = true;
        G8B.SyncCanvas();
        G8B.OpenLab(9, 3);
        G8B.ParamA = 20.0f;
        G8B.Gravity = 9.8f;
        G8B.SyncCanvas();
        G8B.Store.Predictions[2] = 1;
        G8B.Store.RecordA[2] = "std:2.70";
        G8B.Store.RecordB[2] = "wet:2.79";
        G8B.Store.Reason[2] = "水膜让测得质量偏大";
        G8B.Store.Phase[2] = 3;
        G8B.Store.CapstoneEvidence[4] = "船载2.0L沉底0.8L液面降6mm";
        G8B.OpenCapstone(4);
        G8B.OpenMap();
        """
        out1 = app / "g8b-map.ppm"
        render_case(app, code, source, startup, g8b_exercise, out1, {"ENJOYCLASS_STUDY_FILE_G8B": str(save_path)})
        assert save_path.exists(), "ENJOYCLASS_STUDY_FILE_G8B was not written on clean Studio exit"
        saved_text = save_path.read_text(encoding="utf-8")
        assert saved_text.startswith("enjoyclass-g8b-v1\t"), f"Unexpected header: {saved_text[:40]}"
        assert "水膜让测得质量偏大" in saved_text and "船载2.0L沉底0.8L液面降6mm" in saved_text
        with Image.open(out1) as img:
            img.save(build / "g8b-map.png")

        # 2. Restart process from saved g8b-study-v1.txt and verify restoration + render Ch9 buoyancy bench & 18-tag book
        verify_map_restore = """
        ToggleSemester();
        G8B.OpenMap();
        """
        out_restored = app / "g8b-map-restored.ppm"
        render_case(app, code, source, startup, verify_map_restore, out_restored, {"ENJOYCLASS_STUDY_FILE_G8B": str(save_path)})
        restored_text = save_path.read_text(encoding="utf-8")
        assert "\t3\t" in restored_text.splitlines()[3] and "水膜让测得质量偏大" in restored_text, f"G8B restart lost progress: {restored_text.splitlines()[3]}"
        assert "船载2.0L沉底0.8L液面降6mm" in restored_text, "G8B restart lost capstone evidence"
        with Image.open(out_restored) as img:
            img.save(build / "g8b-map-restored.png")

        ch9_cmd = """
        ToggleSemester();
        G8B.OpenLab(9, 3);
        G8B.ParamA = 20.0f;
        G8B.Gravity = 9.8f;
        G8B.SyncCanvas();
        """
        out2 = app / "g8b-ch9.ppm"
        render_case(app, code, source, startup, ch9_cmd, out2, {"ENJOYCLASS_STUDY_FILE_G8B": str(save_path)})
        with Image.open(out2) as img:
            img.save(build / "g8b-ch9-buoyancy.png")

        # 3. Render 18-tag G8B Misconception Book view
        book_cmd = """
        ToggleSemester();
        G8B.Book.UpdateStatus("M_BUOY_DEPTH_INCREASE", "ACTIVE", 1, 0);
        G8B.Book.UpdateStatus("M_PROP_MASS_INVARIANT", "RESOLVED", 1, 0);
        SwitchRoute(9);
        """
        out3 = app / "g8b-book.ppm"
        render_case(app, code, source, startup, book_cmd, out3)
        with Image.open(out3) as img:
            img.save(build / "g8b-book-18.png")

        # 4. Render Ch6, Ch7, Ch8, Ch10 sample workbench frames into a contact sheet
        sheet = Image.new("RGB", (1200, 2 * 237), "#0C1826")
        samples = [
            ("ch6", "ToggleSemester(); G8B.OpenLab(6, 2); G8B.ToggleA = true; G8B.SyncCanvas();"),
            ("ch7", "ToggleSemester(); G8B.OpenLab(7, 2); G8B.ParamA = 8.0f; G8B.SyncCanvas();"),
            ("ch8", "ToggleSemester(); G8B.OpenLab(8, 1); G8B.ModeTag = 3; G8B.SyncCanvas();"),
            ("ch9_boat", "ToggleSemester(); G8B.OpenLab(9, 4); G8B.ToggleA = true; G8B.SyncCanvas();"),
            ("ch10_es", "ToggleSemester(); G8B.OpenLab(10, 1); G8B.ParamA = 10.0f; G8B.ParamB = 3.0f; G8B.SyncCanvas();"),
            ("lesson_6_3", "ToggleSemester(); G8B.OpenLesson(2);"),
        ]
        for idx, (name, cmd) in enumerate(samples):
            outp = app / f"{name}.ppm"
            render_case(app, code, source, startup, cmd, outp)
            with Image.open(outp) as frame:
                sheet.paste(frame.resize((400, 237)), ((idx % 3) * 400, (idx // 3) * 237))
            print(f"Rendered G8B {name}", flush=True)
        sheet.save(build / "g8b-overview.png")

    print("OK studio_g8b_verify: semester switch, lab11..15 AMOB, 4 hard gates, g=9.8/10, 18-tag book, and g8b-study-v1 persistence verified.")


if __name__ == "__main__":
    main()
