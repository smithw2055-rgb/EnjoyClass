"""Headless Studio regression. Run from project root after building Release (requires Pillow)."""
from pathlib import Path
from shutil import copytree
from subprocess import run
from tempfile import TemporaryDirectory

from PIL import Image

build = Path("build").resolve()
studio = build / "samples/enjoyclass_studio/Release"
cases = [
    ("sound", "SwitchRoute(1); Instruments.AdjustInstrument(879.0f); LabRuler.Nudge(1.0f);", 730 / 850),
    ("light", "SwitchRoute(2); Ch2.SetSubMode(1); Instruments.AdjustInstrument(40.0f);", 40 / 89),
    ("lens", "SwitchRoute(3); Instruments.AdjustInstrument(25.0f); Ch3.Sync(true);", 21 / 34),
    ("thermal", "SwitchRoute(4); Instruments.AdjustInstrument(60.0f);", 0.5),
    ("motion", "SwitchRoute(5); Ch5.ApplyMode(1); Instruments.AdjustInstrument(7.5f);", 0.75),
    ("min", "SwitchRoute(5); Instruments.AdjustInstrument(0.0f); LabRuler.Nudge(-1.0f);", 0),
    ("max", "SwitchRoute(5); Instruments.AdjustInstrument(10.0f); LabRuler.Nudge(1.0f);", 1),
]

with TemporaryDirectory(dir=build) as work:
    app = copytree(studio, Path(work) / "studio")
    code = app / "Data/MainWindow.rs"
    source = code.read_text(encoding="utf-8-sig")
    startup = "        SwitchRoute(0);"
    assert source.count(startup) == 1
    for number in range(1, 11):
        assert (app / f"Data/lab{number}.amob").is_file()
    previews = []
    for name, commands, fraction in cases:
        code.write_text(source.replace(startup, commands), encoding="utf-8")
        out = app / f"{name}.ppm"
        run([app / "enjoyclass_studio.exe", "--headless", "--frames", "4", "--no-cache",
             "--width", "1520", "--height", "900", "--out", out], cwd=app, check=True, timeout=40)
        with Image.open(out) as frame:
            # The amber line is two pixels high. Compare its centre to the ideal tick.
            rows = [y for y in range(175, 480) if frame.getpixel((53, y)) == (255, 183, 91)]
            assert rows, f"{name}: no MotionView index"
            error = abs((min(rows) + max(rows) + 1) / 2 - (177 + 270 - 240 * fraction))
            assert error <= 1, (name, error, rows)
            print(f"{name}: {error:.3f} px")
            frame.save(build / f"studio-{name}.png")
            if len(previews) < 5:
                previews.append(frame.resize((760, 450), Image.Resampling.LANCZOS))
    sheet = Image.new("RGB", (1520, 1350), "#0d1521")
    for i, preview in enumerate(previews):
        sheet.paste(preview, (i % 2 * 760, i // 2 * 450))
    sheet.save(build / "studio-overview.png")
