"""Headless QA verification for Grade-8 Spring (Ch6-Ch10) instruments, range clamping, and g=10/9.8 live sync."""
import os
from pathlib import Path
from shutil import copytree
from subprocess import run
from tempfile import TemporaryDirectory

from PIL import Image, ImageChops


def render_case(app: Path, code: Path, source: str, startup: str, commands: str, out_ppm: Path) -> Image.Image:
    code.write_text(source.replace(startup, commands), encoding="utf-8")
    result = run(
        [app / "enjoyclass_studio.exe", "--headless", "--frames", "3", "--no-cache",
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
    motion_dir = root / "apps/EnjoyClass_Studio/Data/Motion"

    # 1. Verify lab11..15 AMOB instruments & stage_ch6..10 assets + .amob.import metadata
    for idx in range(11, 16):
        amob = studio / f"Data/lab{idx}.amob"
        assert amob.exists() and amob.stat().st_size > 2000, f"Invalid G8B instrument AMOB: {amob}"
    for ch in range(6, 11):
        svg = motion_dir / f"stage_ch{ch}.svg"
        amob = motion_dir / f"stage_ch{ch}.amob"
        imp = motion_dir / f"stage_ch{ch}.amob.import"
        assert svg.exists() and svg.stat().st_size > 500, f"Missing/empty stage SVG: {svg}"
        assert amob.exists() and amob.stat().st_size > 1000, f"Missing/empty stage AMOB: {amob}"
        assert imp.exists() and "importer=aero_motion" in imp.read_text(encoding="utf-8"), (
            f"Missing/invalid stage import metadata: {imp}"
        )

    startup = "        SwitchRoute(0);"
    # Center G8BCanvas stage box at 1520x900 (strictly inside Column 1, below Row 0 sub-mode bar)
    stage_box = (248, 120, 1204, 860)

    with TemporaryDirectory(dir=build) as tmp:
        app = copytree(studio, Path(tmp) / "studio")
        code = app / "Data/MainWindow.rs"
        source = code.read_text(encoding="utf-8-sig")
        assert source.count(startup) == 1

        cases: list[tuple[str, str]] = [
            # Ch6 balance: zero vs max rider + out-of-range clamp check
            ("ch6_zero", "ToggleSemester(); G8B.OpenLab(6, 0); G8B.ParamA = 0.0f; G8B.SyncCanvas();"),
            ("ch6_max", "ToggleSemester(); G8B.OpenLab(6, 0); G8B.ParamA = 5.0f; G8B.SyncCanvas();"),
            ("ch6_clamp", "ToggleSemester(); G8B.OpenLab(6, 0); G8B.ParamA = 9.9f; G8B.SyncCanvas();"),
            # Ch7 gravity slope: g = 10.0 vs g = 9.8 N/kg live sync
            ("ch7_g10", "ToggleSemester(); G8B.OpenLab(7, 1); G8B.ParamA = 30.0f; G8B.Gravity = 10.0f; G8B.SyncCanvas();"),
            ("ch7_g98", "ToggleSemester(); G8B.OpenLab(7, 1); G8B.ParamA = 30.0f; G8B.Gravity = 9.8f; G8B.SyncCanvas();"),
            # Ch9 buoyancy depth: partial h=5cm vs submerged plateau h=25cm vs upper clamp h=30cm/99cm
            ("ch9_h5", "ToggleSemester(); G8B.OpenLab(9, 3); G8B.ParamA = 5.0f; G8B.SyncCanvas();"),
            ("ch9_h25", "ToggleSemester(); G8B.OpenLab(9, 3); G8B.ParamA = 25.0f; G8B.SyncCanvas();"),
            ("ch9_max", "ToggleSemester(); G8B.OpenLab(9, 3); G8B.ParamA = 30.0f; G8B.SyncCanvas();"),
            ("ch9_clamp", "ToggleSemester(); G8B.OpenLab(9, 3); G8B.ParamA = 99.0f; G8B.SyncCanvas();"),
            # Ch10 electroscope & scale
            ("ch10_rub", "ToggleSemester(); G8B.OpenLab(10, 1); G8B.ParamA = 12.0f; G8B.ParamB = 3.0f; G8B.SyncCanvas();"),
        ]

        frames: dict[str, Image.Image] = {}
        for name, cmd in cases:
            frames[name] = render_case(app, code, source, startup, cmd, app / f"{name}.ppm")

        # Assertions: real visual changes on valid parameter steps & g switch
        assert has_diff(frames["ch6_zero"], frames["ch6_max"], stage_box), "Ch6 rider 0->5g did not update canvas"
        assert has_diff(frames["ch7_g10"], frames["ch7_g98"], stage_box), "Ch7 g=10.0->9.8 switch did not update canvas"
        assert has_diff(frames["ch9_h5"], frames["ch9_h25"], stage_box), "Ch9 winch depth 5->25cm did not update canvas"
        # Out-of-range upper clamp checks: clamped values must render identically to max bound
        assert not has_diff(frames["ch6_max"], frames["ch6_clamp"], stage_box), "Ch6 rider failed upper clamp at 5.0 g"
        assert not has_diff(frames["ch9_max"], frames["ch9_clamp"], stage_box), "Ch9 winch depth failed upper clamp at 30.0 cm"
        # Contact sheet for visual QA
        sheet = Image.new("RGB", (1200, 474), "#0C1826")
        picks = ["ch6_max", "ch7_g10", "ch7_g98", "ch9_h5", "ch9_h25", "ch10_rub"]
        for i, key in enumerate(picks):
            sheet.paste(frames[key].resize((400, 237)), ((i % 3) * 400, (i // 3) * 237))
        sheet.save(build / "g8b-instruments-qa.png")

    print("OK studio_g8b_instruments: lab11..15 AMOB, stage imports, range clamping, and g=10/9.8 visual sync verified.")


if __name__ == "__main__":
    main()
