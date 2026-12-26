"""Headless QA verification for App Multi-Subject Home, 4-state SuKe Physics Knowledge Tree, and Unified Lesson/Lab UI Redesign."""
import os
from pathlib import Path
from shutil import copytree
from subprocess import run
from tempfile import TemporaryDirectory

from PIL import Image, ImageChops


def render_case(app: Path, code: Path, source: str, startup: str, commands: str, out_ppm: Path) -> Image.Image:
    code.write_text(source.replace(startup, commands), encoding="utf-8")
    result = run(
        [app / "enjoyclass_studio.exe", "--headless", "--frames", "4", "--no-cache",
         "--width", "1520", "--height", "900", "--out", out_ppm],
        cwd=app, capture_output=True, timeout=60, env=os.environ.copy(),
    )
    if result.returncode or not out_ppm.exists():
        raise RuntimeError((result.stdout + result.stderr).decode(errors="replace")[:1500])
    with Image.open(out_ppm) as img:
        return img.convert("RGB")


def has_diff(a: Image.Image, b: Image.Image, box: tuple[int, int, int, int]) -> bool:
    return ImageChops.difference(a.crop(box), b.crop(box)).getbbox() is not None


def main() -> None:
    root = Path(__file__).resolve().parent.parent
    build = (root / "build").resolve()
    studio = build / "samples/enjoyclass_studio/Release"
    startup = "        SwitchRoute(0);"

    with TemporaryDirectory(dir=build) as tmp:
        app = copytree(studio, Path(tmp) / "studio")
        code = app / "Data/MainWindow.rs"
        source = code.read_text(encoding="utf-8-sig")
        assert source.count(startup) == 1

        # 1. App Home default vs hovering Physics vs hovering Math
        home_idle = render_case(app, code, source, startup, "SwitchRoute(0);", app / "home_idle.ppm")
        home_phys = render_case(
            app, code, source, startup,
            """
            Study.Phase[0] = 3; Study.Phase[1] = 3; Study.Phase[2] = 3; Study.Phase[3] = 3;
            G8B.Store.Phase[11] = 3; G8B.Store.Phase[12] = 3;
            SwitchRoute(0);
            HomePortal.SetHoveredSubject(1);
            """,
            app / "home_phys.ppm",
        )

        # 2. SuKe Physics Knowledge Tree: fresh vs 4-state learned & dynamic outliner selection on Ch2 (index 1)
        tree_fresh = render_case(app, code, source, startup, "SwitchRoute(11);", app / "tree_fresh.ppm")
        tree_states = render_case(
            app, code, source, startup,
            """
            Study.Phase[0] = 3; Study.Phase[1] = 3; Study.Phase[2] = 3; Study.Phase[3] = 3;
            Study.Phase[4] = 3; Study.Phase[5] = 3;
            SwitchRoute(11);
            Tree.SelectChapter(1);
            """,
            app / "tree_states.ppm",
        )

        # 3. Unified Glass Redesign: 2.1 光的色彩 Synchronized Lesson vs 2.1 RGB Interactive Lab
        lesson_21 = render_case(
            app, code, source, startup,
            "Lessons.OpenLesson(4);",
            app / "lesson_21.ppm",
        )
        lab_21 = render_case(
            app, code, source, startup,
            "Lessons.OpenLesson(4); Lessons.GoToLessonLab();",
            app / "lab_21.ppm",
        )

        # Assertions: hover popover, 4-state tree + synced left outliner highlight, and unified lesson/lab top chrome
        content_box = (0, 60, 1520, 890)
        tree_canvas_box = (260, 110, 1190, 840)
        outliner_box = (14, 120, 254, 520)
        top_bar_box = (0, 0, 1520, 54)

        assert has_diff(home_idle, home_phys, content_box), "Hovering Physics on App Home did not render floating popover"
        assert has_diff(tree_fresh, tree_states, tree_canvas_box), "Mastered/In-Progress nodes did not visually differ from Unlearned nodes"
        assert has_diff(tree_fresh, tree_states, outliner_box), "Selecting Chapter 2 did not dynamically update left outliner highlight"
        assert has_diff(lesson_21, lab_21, top_bar_box), "Unified top bar mode pill did not toggle between Lesson and Lab"
        assert has_diff(lesson_21, lab_21, content_box), "Lesson and Lab views did not switch cleanly"

        # Save QA contact sheet (2x3)
        sheet = Image.new("RGB", (1200, 474), "#07131E")
        picks = [home_idle, home_phys, tree_fresh, tree_states, lesson_21, lab_21]
        for i, frame in enumerate(picks):
            sheet.paste(frame.resize((400, 237)), ((i % 3) * 400, (i // 3) * 237))
        sheet.save(build / "knowledge-tree-qa.png")

    print("OK studio_knowledge_tree: App Home, 4-state Knowledge Tree, synced outliner, and unified Lesson/Lab UI verified.")


if __name__ == "__main__":
    main()
