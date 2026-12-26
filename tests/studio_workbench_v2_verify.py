"""Headless D3D11 visual & interaction verification for refactored 5-chapter EnjoyClass workbench."""
from pathlib import Path
from shutil import copytree
from subprocess import run
from tempfile import TemporaryDirectory
import json

from PIL import Image, ImageChops, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
BUILD = ROOT / "build"
STUDIO = BUILD / "samples/enjoyclass_studio/Release"
OUT = BUILD / "workbench_v2_qa"

SCENARIOS = [
    ("ch1_sound_fork", "SwitchRoute(1); Ch1.SetSubMode(0);"),
    ("ch1_sound_fork_stop", "SwitchRoute(1); Ch1.SetSubMode(0); Ch1.Playing = false; Ch1.Sync();"),
    ("ch1_sound_vac_atm", "SwitchRoute(1); Ch1.SetSubMode(1); Stage.Ch1PressureKpa = 101.3f; Stage.SyncAll();"),
    ("ch1_sound_vac_low", "SwitchRoute(1); Ch1.SetSubMode(1); Stage.Ch1PressureKpa = 2.0f; Stage.SyncAll();"),
    ("ch1_sound_scope", "SwitchRoute(1); Ch1.SetSubMode(2); Ch1.Timbre = 2; Ch1.Sync();"),
    ("ch2_light_reflect", "SwitchRoute(2); Ch2.SetSubMode(1); Ch2.ReflectSurfDeg = 50.0f; Ch2.Sync();"),
    ("ch2_light_folded", "SwitchRoute(2); Ch2.SetSubMode(1); Ch2.ReflectSurfDeg = 50.0f; Stage.Ch2FoldDeg = 52.0f; Ch2.PaperFolded = true; Ch2.Sync();"),
    ("ch3_lens_open", "SwitchRoute(3); Ch3.UCm = 25.0f; Ch3.BlockUpper = false; Ch3.Sync(true);"),
    ("ch3_lens_blocked", "SwitchRoute(3); Ch3.UCm = 25.0f; Ch3.BlockUpper = true; Ch3.Sync(true);"),
    ("ch4_thermal_plateau", "SwitchRoute(4); Ch4.ShowHypoPlateau(); Stage.SyncAll();"),
    ("ch4_thermal_off", "SwitchRoute(4); Ch4.ShowHypoPlateau(); Ch4.HeaterOn = false; Ch4.Sync();"),
    ("ch5_motion_incline", "SwitchRoute(5); Ch5.ApplyMode(2); Ch5.SyncAtTime(6.0f); Stage.Ch5InclineDeg = 5.0f; Stage.SyncAll();"),
    ("ch5_motion_steep", "SwitchRoute(5); Ch5.ApplyMode(2); Ch5.SyncAtTime(8.5f); Stage.Ch5InclineDeg = 10.5f; Stage.SyncAll();"),
]

DIFF_PAIRS = [
    ("ch1_sound_fork", "ch1_sound_fork_stop", "Ch1 sub-lab 1: tuning fork vibrate vs pinch stop"),
    ("ch1_sound_vac_atm", "ch1_sound_vac_low", "Ch1 sub-lab 2: vacuum bell jar 101.3 kPa vs 2.0 kPa"),
    ("ch1_sound_fork", "ch1_sound_vac_atm", "Ch1 split: fork-only vs vacuum-jar-only workbench"),
    ("ch1_sound_fork", "ch1_sound_scope", "Ch1 split: fork rig vs full-stage oscilloscope"),
    ("ch2_light_reflect", "ch2_light_folded", "Ch2 right paperboard fold & reflected ray mask"),
    ("ch3_lens_open", "ch3_lens_blocked", "Ch3 black paper occluder & upper ray block"),
    ("ch4_thermal_plateau", "ch4_thermal_off", "Ch4 alcohol lamp extinguish"),
    ("ch5_motion_incline", "ch5_motion_steep", "Ch5 incline tilt, cart advance & wheel rotation"),
]


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    for n in range(1, 6):
        amob = STUDIO / f"Data/stage_ch{n}.amob"
        assert amob.is_file() and amob.stat().st_size > 256, f"Missing or empty {amob}"

    frames = {}
    with TemporaryDirectory(dir=BUILD) as tmp:
        app = copytree(STUDIO, Path(tmp) / "studio")
        src_path = app / "Data/MainWindow.rs"
        base_source = src_path.read_text(encoding="utf-8-sig")
        marker = "        SwitchRoute(0);"
        assert base_source.count(marker) == 1, "Startup marker not found"

        for name, cmds in SCENARIOS:
            src_path.write_text(base_source.replace(marker, "        " + cmds), encoding="utf-8")
            ppm = Path(tmp) / f"{name}.ppm"
            proc = run(
                [
                    app / "enjoyclass_studio.exe",
                    "--headless",
                    "--frames",
                    "4",
                    "--no-cache",
                    "--backend",
                    "d3d11",
                    "--width",
                    "1520",
                    "--height",
                    "900",
                    "--out",
                    ppm,
                ],
                cwd=app,
                capture_output=True,
                timeout=90,
            )
            log = (proc.stdout + proc.stderr).decode(errors="replace")
            if proc.returncode != 0 or not ppm.exists():
                raise RuntimeError(f"{name} failed (rc={proc.returncode}):\n{log}")
            with Image.open(ppm) as im:
                rgb = im.convert("RGB")
                assert rgb.size == (1520, 900), f"{name}: bad size {rgb.size}"
                # Check stage region isn't blank
                stage_crop = rgb.crop((260, 110, 1160, 790))
                assert sum(lo != hi for lo, hi in stage_crop.getextrema()) == 3, f"{name}: blank stage"
                rgb.save(OUT / f"{name}.png")
                frames[name] = rgb
            print(f"[PASS] rendered {name}", flush=True)

    diff_stats = {}
    for a_name, b_name, desc in DIFF_PAIRS:
        diff = ImageChops.difference(frames[a_name].crop((260, 110, 1160, 790)), frames[b_name].crop((260, 110, 1160, 790)))
        changed_px = sum(1 for r, g, b in diff.getdata() if max(r, g, b) > 10)
        assert changed_px > 400, f"{desc}: expected >400 changed stage pixels, got {changed_px}"
        diff_stats[f"{a_name}_vs_{b_name}"] = changed_px
        print(f"[PASS] {desc}: {changed_px} changed pixels", flush=True)

    # Save 5-chapter overview contact sheet
    hero = ["ch1_sound_fork", "ch1_sound_vac_atm", "ch1_sound_scope", "ch2_light_reflect", "ch3_lens_blocked", "ch4_thermal_plateau"]
    sheet = Image.new("RGB", (1520, 1380), "#0a111a")
    draw = ImageDraw.Draw(sheet)
    for i, name in enumerate(hero):
        col = i % 2
        row = i // 2
        x = col * 760
        y = row * 460
        draw.text((x + 12, y + 6), name, fill="#38d9f5")
        sheet.paste(frames[name].resize((752, 445), Image.Resampling.LANCZOS), (x + 4, y + 24))
    sheet.save(OUT / "overview_5chapters.png")

    report = {"status": "PASSED", "viewport": [1520, 900], "backend": "d3d11", "diff_pixels": diff_stats}
    (OUT / "report.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    main()
