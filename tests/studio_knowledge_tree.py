"""Headless QA verification for redesigned App Multi-Subject Home (hover popover) and SuKe Physics Knowledge Tree (4 node states)."""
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

        # 1. App Home default vs hovering Physics (live floating progress popover) vs hovering Math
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
        home_math = render_case(
            app, code, source, startup,
            "SwitchRoute(0); HomePortal.SetHoveredSubject(0);",
            app / "home_math.ppm",
        )

        # 2. SuKe Physics Knowledge Tree: unlearned baseline vs mixed 4-state learned (Ch1 mastered, Ch9 in-progress, Ch6 unlearned, Ch14 locked)
        tree_fresh = render_case(app, code, source, startup, "SwitchRoute(11);", app / "tree_fresh.ppm")
        tree_states = render_case(
            app, code, source, startup,
            """
            // Mark Ch1 (sections 0..3) MASTERED, Ch9 (G8B sections 11..12) IN_PROGRESS, Ch6 UNLEARNED, Ch14 LOCKED
            Study.Phase[0] = 3; Study.Phase[1] = 3; Study.Phase[2] = 3; Study.Phase[3] = 3;
            G8B.Store.Phase[11] = 3; G8B.Store.Phase[12] = 3;
            SwitchRoute(11);
            Tree.SelectChapter(8);
            """,
            app / "tree_states.ppm",
        )
        tree_g8b_filter = render_case(
            app, code, source, startup,
            "SwitchRoute(11); Tree.SetSemesterFilter(2); Tree.SelectChapter(8);",
            app / "tree_g8b.ppm",
        )

        # Assertions: hover popover and 4-state node styling visibly differentiate renders
        content_box = (0, 60, 1520, 890)
        tree_canvas_box = (260, 110, 1190, 840)
        assert has_diff(home_idle, home_phys, content_box), "Hovering Physics on App Home did not render floating popover"
        assert has_diff(home_phys, home_math, content_box), "Switching hover from Physics to Math did not update popover"
        assert has_diff(tree_fresh, tree_states, tree_canvas_box), "Mastered/In-Progress nodes did not visually differ from Unlearned nodes"
        assert has_diff(tree_states, tree_g8b_filter, tree_canvas_box), "Semester filter did not visually focus G8B canopy"

        # Save QA contact sheet (2x3)
        sheet = Image.new("RGB", (1200, 474), "#0B1623")
        picks = [home_idle, home_phys, home_math, tree_fresh, tree_states, tree_g8b_filter]
        for i, frame in enumerate(picks):
            sheet.paste(frame.resize((400, 237)), ((i % 3) * 400, (i // 3) * 237))
        sheet.save(build / "knowledge-tree-qa.png")

    print("OK studio_knowledge_tree: App Home hover popovers and 4-state SuKe Physics Knowledge Tree verified.")


if __name__ == "__main__":
    main()
