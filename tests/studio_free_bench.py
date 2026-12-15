"""Exercise MotionView in the software renderer, in a private copy of Studio."""
from pathlib import Path
from shutil import copytree
from subprocess import run
from tempfile import TemporaryDirectory

from PIL import Image, ImageDraw

build = Path("build").resolve()
sheet = Image.new("RGB", (1200, 5*266), "#101A27")
pen = ImageDraw.Draw(sheet)
labs = [102, 103, 104, 108, 109, 111, 112, 113, 116, 117, 118, 119, 121]
with TemporaryDirectory(dir=build) as root:
    app = copytree(build / "samples/enjoyclass_studio/Release", Path(root) / "studio")
    code = app / "Data/MainWindow.rs"
    source = code.read_text(encoding="utf-8-sig")
    startup = "        SwitchRoute(0);"
    assert source.count(startup) == 1
    for i, lab in enumerate(labs + [113, 118]):
        changes = f"Lessons.OpenLesson({lab-100}); Lessons.GoToLessonLab(); Capstones.SetBenchPrediction(1); Capstones.RecordBench();"
        if i >= 13:
            changes += " Bench.Cycle(); Bench.Seek(1, 0.25f); Bench.Seek(2, 0.5f);"
        code.write_text(source.replace(startup, changes), encoding="utf-8")
        out = app / "view.ppm"
        run([app / "enjoyclass_studio.exe", "--headless", "--frames", "4", "--no-cache",
             "--width", "1520", "--height", "900", "--out", out], check=True)
        with Image.open(out) as img:
            board = img.crop((323, 68, 1123, 548))
        name = str(lab) + ("-test" if i >= 13 else "")
        board.save(build / f"bench-{name}.png")
        x, y = i % 3 * 400, i // 3 * 266
        pen.text((x+12, y+6), name)
        sheet.paste(board.resize((400, 240)), (x, y+22))
sheet.save(build / "bench-overview.png")
