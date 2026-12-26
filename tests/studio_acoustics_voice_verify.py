"""Headless D3D11 verification for Ch1 virtual-physical voice waveform rendering, A/B comparison & Capstone jumps."""
import math
from pathlib import Path
from shutil import copytree
from subprocess import run
from tempfile import TemporaryDirectory

from PIL import Image, ImageChops

ROOT = Path(__file__).resolve().parent.parent
BUILD = ROOT / "build"
STUDIO = BUILD / "samples/enjoyclass_studio/Release"
OUT = BUILD / "workbench_v2_qa"


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    w_a = ",".join(str(int(round(math.sin(i * 0.42) * 70 + math.sin(i * 0.84) * 25))) for i in range(64))
    w_b = ",".join(str(int(round(math.sin(i * 0.18) * 92 + math.sin(i * 0.36) * 20))) for i in range(64))
    fft = ",".join(str(85 if i in (3, 7, 11) else 15) for i in range(24))
    payload = (
        f"sim|1|1|1|440.0|36.0|58.4|1|{w_a}|{fft}|"
        f"440.0|36.0|58.4|{w_a}|180.0|85.0|74.2|{w_b}|"
        "A音调更高 · B响度更大 · 波形相似度 41%"
    )
    cmds = {
        "sim": "SwitchRoute(1); Ch1.SetSubMode(2); Ch1.Timbre = 2; Ch1.Sync();",
        "scope_noise": "SwitchRoute(1); Ch1.SetSubMode(2); Ch1.Timbre = 4; Ch1.Sync();",
        "voice_vs_fork": f'SwitchRoute(1); Ch1.SetSubMode(2); Ch1.CompareMode = 1; OnNativeAudioTelemetry("{payload}"); Ch1.Sync();',
        "voice_ab": f'SwitchRoute(1); Ch1.SetSubMode(2); Ch1.CompareMode = 2; OnNativeAudioTelemetry("{payload}"); Ch1.Sync();',
        "native_ab_roundtrip": "SwitchRoute(1); Ch1.CaptureVoiceSlot(false); Ch1.CaptureVoiceSlot(true);",
        "capstone_prj01": "Capstones.OpenCapstone(6); Capstones.LaunchCapstoneLab(6);",
    }
    imgs = {}
    with TemporaryDirectory(dir=BUILD) as tmp:
        app = copytree(STUDIO, Path(tmp) / "studio")
        rs = app / "Data/MainWindow.rs"
        base = rs.read_text(encoding="utf-8-sig")
        marker = "        SwitchRoute(0);"
        assert base.count(marker) == 1
        for key, cmd in cmds.items():
            rs.write_text(base.replace(marker, "        " + cmd), encoding="utf-8")
            ppm = Path(tmp) / f"{key}.ppm"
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
                timeout=60,
            )
            if proc.returncode != 0 or not ppm.exists():
                raise RuntimeError(f"{key} failed:\n{(proc.stdout + proc.stderr).decode(errors='replace')}")
            with Image.open(ppm) as im:
                rgb = im.convert("RGB")
                rgb.save(OUT / f"ch1_vp_{key}.png")
                imgs[key] = rgb
            print(f"[PASS] rendered ch1_vp_{key}", flush=True)

    stage_box = (260, 110, 1160, 790)
    chart_box = (1160, 60, 1510, 320)
    s0 = sum(max(p) > 12 for p in ImageChops.difference(imgs["sim"].crop(stage_box), imgs["scope_noise"].crop(stage_box)).get_flattened_data())
    s1 = sum(max(p) > 12 for p in ImageChops.difference(imgs["sim"].crop(stage_box), imgs["voice_vs_fork"].crop(stage_box)).get_flattened_data())
    s2 = sum(max(p) > 12 for p in ImageChops.difference(imgs["voice_vs_fork"].crop(stage_box), imgs["voice_ab"].crop(stage_box)).get_flattened_data())
    s3 = sum(max(p) > 12 for p in ImageChops.difference(imgs["sim"].crop(stage_box), imgs["native_ab_roundtrip"].crop(stage_box)).get_flattened_data())
    d1 = sum(max(p) > 12 for p in ImageChops.difference(imgs["sim"].crop(chart_box), imgs["voice_vs_fork"].crop(chart_box)).get_flattened_data())
    d2 = sum(max(p) > 12 for p in ImageChops.difference(imgs["voice_vs_fork"].crop(chart_box), imgs["voice_ab"].crop(chart_box)).get_flattened_data())
    d3 = sum(max(p) > 12 for p in ImageChops.difference(imgs["sim"].crop(chart_box), imgs["native_ab_roundtrip"].crop(chart_box)).get_flattened_data())
    print(f"[PASS] Full-stage ScopeCanvas diffs: violin_vs_noise={s0}px, sim_vs_voice={s1}px, voice_vs_ab={s2}px, sim_vs_native_roundtrip={s3}px")
    print(f"[PASS] RightScienceChartCard diffs: sim_vs_voice={d1}px, voice_vs_ab={d2}px, sim_vs_native_roundtrip={d3}px")
    assert s0 > 500 and s1 > 500 and s2 > 500 and s3 > 500, f"Expected >500 changed stage scope pixels, got s0={s0}, s1={s1}, s2={s2}, s3={s3}"
    assert d1 > 500 and d2 > 500 and d3 > 500, f"Expected >500 changed chart pixels, got d1={d1}, d2={d2}, d3={d3}"


if __name__ == "__main__":
    main()
