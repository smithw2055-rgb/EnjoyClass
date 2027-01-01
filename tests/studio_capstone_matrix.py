"""Render every capstone from the staged Studio packages and compare independent states."""
from pathlib import Path
from PIL import Image, ImageChops
from shutil import copy2, copytree
from subprocess import run
from tempfile import TemporaryDirectory
import csv
import sys

WIDTH, HEIGHT = 720, 304
MIN_CHANGED = 48  # Ignore isolated ticks or a few anti-aliased label pixels.
STATES = [(0, False, 0, 0), (1, True, 0, 0), (2, True, 0, 0), (3, True, 0, 0),
          (1, False, 0, 0), (1, True, 1, 0), (1, True, 0, 1), (1, True, 1, 1),
          (2, True, 1, 0), (2, True, 0, 2), (2, True, 1, 2), (3, True, 1, 2)]
TIMES = (0.12, 1.33, 2.24)
ROWS = len(STATES) // 4
CHECKS = {"decode-model": (0, 1), "model-solve": (1, 2), "solve-review": (2, 3),
          "aux": (1, 4), "case": (1, 5), "motion-A": (1, 6), "motion-B": (5, 7),
          "solve-B": (5, 8), "late-A": (2, 9), "late-B": (8, 10), "review-B": (10, 11)}
TOPICS = [("mkit:MathDiagramStage", i, label) for i, label in enumerate(
    [f"MODEL-M{i:02}" for i in range(1, 9)] + ["PRJ-M01"] +
    [f"MODEL-M{i:02}" for i in range(9, 15)] + [f"ZK-M{i:02}" for i in range(1, 9)], 1)]
for prefix, kind in [("P", "kit:PhysicsZhongkaoCanvas"), ("C", "ckit:ChemZhongkaoCanvas")]:
    TOPICS.extend((kind, i, f"ZK-{prefix}{i+1:02}") for i in range(8))


TOPICS.append(("mkit:MathDiagramStage", 1, "MODEL-M01-fold"))
for chapter, submodes in [(2, range(2)), (9, range(1, 5)), (11, range(2))]:
    TOPICS.extend(("mkit:MathDiagramStage", (chapter, sub), f"lesson-{chapter}.{sub+1}") for sub in submodes)


def render(app, header, source, topics, output):
    cols, rows = 4, ROWS * len(topics)
    xaml = [header, "<Grid><Grid.ColumnDefinitions>", '<ColumnDefinition Width="*"/>' * cols,
            "</Grid.ColumnDefinitions><Grid.RowDefinitions>", '<RowDefinition Height="*"/>' * rows,
            "</Grid.RowDefinitions>"]
    code = [source, "    public MainWindow() { this.InitializeComponent();"]
    for group, (kind, idx, label) in enumerate(topics):
        math = kind.startswith("mkit:")
        for j, (stage, aux, case, t) in enumerate(STATES):
            name = f"View{group}_{j}"
            xaml.append(f'<{kind} x:Name="{name}" Grid.Column="{j%4}" Grid.Row="{ROWS*group+j//4}"/>')
            attrs = {"CapstoneId" if math else "ModelIndex": idx, "CurrentStage": stage + int(math),
                     "AuxLineReveal" if math else "AuxReveal": aux, "CaseIndex": case,
                     "CounterExampleOn": stage == 3}
            if isinstance(idx, tuple):
                attrs.update(CapstoneId=0, Chapter=idx[0], SubMode=idx[1])
            if math:
                attrs["PoseParam"] = "0.8f" if case else "0.2f"
            if label == "MODEL-M01-fold":
                attrs.update(CaseIndex=0, PoseParam="0.2f" if case else "0.75f")
            for attr, value in attrs.items():
                code.append(f"{name}.{attr} = {str(value).lower()};")
            code.append(f"{name}.StepAnim({TIMES[t]}f);")
    xaml.append("</Grid></Window>")
    code.append("BindingEngine.Flush(); }\n}")
    (app / "Data/MainWindow.xaml").write_text("\n".join(xaml), encoding="utf8")
    (app / "Data/MainWindow.rs").write_text("\n".join(code), encoding="utf8")
    ppm = app / "sheet.ppm"
    result = run([str(app / "enjoyclass_studio.exe"), "--headless", "--frames", "2", "--no-cache",
                  "--width", str(WIDTH*cols), "--height", str(HEIGHT*rows), "--out", str(ppm)],
                 cwd=app, capture_output=True, timeout=120)
    if result.returncode:
        raise RuntimeError((result.stderr + result.stdout).decode(errors="replace")[:2400])
    with Image.open(ppm) as sheet:
        for group, (_, _, label) in enumerate(topics):
            board = sheet.crop((0, ROWS*group*HEIGHT, sheet.width, ROWS*(group+1)*HEIGHT))
            board.save(output / (label + ".png"))
            cells = []
            for j in range(len(STATES)):
                x, y = j % 4 * WIDTH, j // 4 * HEIGHT
                cells.append(board.crop((x, y, x+WIDTH, y+HEIGHT)))
            record = {"topic": label}
            for name, (a,b) in CHECKS.items():
                delta = ImageChops.difference(cells[a], cells[b]).convert("L")
                record[name] = sum(delta.histogram()[12:])
            yield record


def gallery(output, records):
    page = """<!doctype html><html lang="zh-CN"><meta charset="utf-8">
<title>专题画面逐项核验</title><style>
body{margin:auto;padding:24px;max-width:1220px;background:#0c1726;color:#def;font:16px/1.6 system-ui}
summary{padding:8px;cursor:pointer;display:flex;justify-content:space-between}a,b{color:#61e1c9}
details{border-top:1px solid #345} img{width:100%}strong{color:#ff98a1}
</style><h1>专题画面逐项核验</h1>
<p>展开查看每题的十二幅实测画面，点击图片可看原尺寸。上排依次为审题、建模、求解、复盘。
第二排依次为建模时隐藏辅助、切换情形、原情形后续帧、第二情形后续帧。第三排为第二情形求解、两种情形在 2.24 秒时的求解、第二情形复盘。</p>
<p>每行数据为相邻三个阶段、辅助开关、情形切换、两种情形动画、第二情形求解、两种情形后续求解帧与第二情形复盘的变化像素数。
单像素灰度差至少为 12，累计至少 48 个变化像素判为有变化。此检查不判断公式或推理是否正确。
<a href="results.csv">下载明细</a></p>"""
    for record in records:
        label = record["topic"]
        values = [record[name] for name in CHECKS]
        counts = " · ".join(map(str, values))
        status = "<b>11 项通过</b>" if min(values) >= MIN_CHANGED else "<strong>需检查</strong>"
        page += f'<details><summary>{label}<span>{counts}</span>{status}</summary>'
        page += f'<a href="{label}.png"><img loading="lazy" alt="{label}" src="{label}.png"></a></details>'
    (output / "index.html").write_text(page + "</html>", encoding="utf8")


def main():
    root = Path("build").resolve()
    studio = root / "samples/enjoyclass_studio/Release"
    output = root / "capstone-qa"
    output.mkdir(exist_ok=True)
    header = (studio / "Data/MainWindow.xaml").read_text(encoding="utf-8-sig").split("  <Grid ")[0]
    source = (studio / "Data/MainWindow.rs").read_text(encoding="utf-8-sig").split("    public string TelemetryReadout")[0]
    selected = [topic for topic in TOPICS if not sys.argv[1:] or topic[2] in sys.argv[1:]]
    assert selected
    records = []
    failures = []
    with TemporaryDirectory(dir=root) as folder:
        app = Path(folder)
        (app / "Data").mkdir()
        for path in [*studio.glob("*.exe"), *studio.glob("*.dll"), studio / "project.aeroproj"]:
            copy2(path, app)
        copytree(studio / "packages", app / "packages")
        for path in studio.glob("Data/*.ttf"):
            copy2(path, app / "Data")
        with (output / ("subset.csv" if sys.argv[1:] else "results.csv")).open("w", newline="") as out:
            writer = csv.DictWriter(out, fieldnames=["topic", *CHECKS])
            writer.writeheader()
            for start in range(0, len(selected), 3):
                for record in render(app, header, source, selected[start:start+3], output):
                    records.append(record)
                    writer.writerow(record)
                    out.flush()
                    missing = [field for field in CHECKS if record[field] < MIN_CHANGED]
                    if missing:
                        failures.append((record["topic"], missing))
                    print(record["topic"], missing or "ok", flush=True)
    if not sys.argv[1:]:
        gallery(output, records)
    assert not failures, failures


if __name__ == "__main__":
    main()
