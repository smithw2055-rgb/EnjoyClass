"""Run controlled instrument comparisons through the real Windows Studio."""
import json
from pathlib import Path
from shutil import copytree
from subprocess import run
from tempfile import TemporaryDirectory

from PIL import Image, ImageChops, ImageDraw

build = Path("build").resolve()
out = build / "lesson-bench-evidence"
out.mkdir(exist_ok=True)
base = "Lessons.OpenLesson(0); Lessons.GoToLessonLab();"
refl = "Lessons.OpenLesson(7); Lessons.GoToLessonLab(); Instruments.AdjustInstrument(40.0f);"
pinhole = "Lessons.OpenLesson(5); Lessons.GoToLessonLab();"
opt = "Lessons.OpenLesson(10); Lessons.GoToLessonLab();"
cups = "Lessons.OpenLesson(14); OpenReferenceLab();"
motion = "Lessons.OpenLesson(20); Lessons.GoToLessonLab();"
cases = {
    "01-fork": base,
    "02-held": base + " Bench.Cycle();",
    "03-bell-air": base + " Bench.Cycle(); Bench.Cycle();",
    "04-bell-low-air": base + " Bench.Cycle(); Bench.Cycle(); Bench.Seek(2, 0.0f);",
    "05-flat-paper": refl,
    "06-fold-paper": refl + ' string before = Ch2SummaryTitle; Ch2.ToggleEvidence(); if (before != Ch2SummaryTitle || !LightCanvas.PaperFolded) { LightCanvas.Visibility = Visibility.Collapsed; }',
    "07-small-round": pinhole,
    "08-small-triangle": pinhole + " Ch2.ToggleEvidence();",
    "09-image": opt,
    "10-image-half": opt + " Ch3.BlockUpper = true; Ch3.Sync(false);",
    "11-at-focus": opt + " Ch3.UCm = Ch3.FCm; Ch3.Sync(false);",
    "12-water-normal": cups + " Ch4.PressureKpa = 101.3f; Ch4.Sync();",
    "13-water-low-pressure": cups + " Ch4.PressureKpa = 58.0f; Ch4.Sync();",
    "14-cart-moving": motion + " Ch5.SyncAtTime(1.5f);",
    "15-cart-held": motion + " Ch5.SyncAtTime(3.5f);",
}

frames = {}
with TemporaryDirectory(dir=build) as root:
    app = copytree(build / "samples/enjoyclass_studio/Release", Path(root) / "studio")
    rs = app / "Data/MainWindow.rs"
    source = rs.read_text(encoding="utf-8-sig")
    assert source.count("        SwitchRoute(0);") == 1
    for name, commands in cases.items():
        rs.write_text(source.replace("        SwitchRoute(0);", "        "+commands), encoding="utf-8")
        ppm = Path(root) / (name+".ppm")
        result = run([app/"enjoyclass_studio.exe","--headless","--frames","4","--no-cache","--backend","d3d11",
                      "--width","1520","--height","900","--out",ppm],cwd=app,capture_output=True,timeout=90)
        if result.returncode or b"backend=d3d11" not in result.stdout+result.stderr:
            raise RuntimeError((result.stdout+result.stderr).decode(errors="replace"))
        with Image.open(ppm) as source_img:
            frames[name] = source_img.convert("RGB")
            frames[name].save(out/(name+".png"))
        print(name,flush=True)

def changed(a,b,box):
    return sum(max(rgb)>12 for rgb in ImageChops.difference(frames[a].crop(box),frames[b].crop(box)).get_flattened_data())

checks = {
    "fork_ball_changes": changed("01-fork","02-held",(726,194,776,272)),
    "bell_drive_stays": changed("03-bell-air","04-bell-low-air",(907,202,1055,217)),
    "bell_outside_changes": changed("03-bell-air","04-bell-low-air",(907,251,1055,266)),
    "incident_side_stays": changed("05-flat-paper","06-fold-paper",(441,350,640,479)),
    "reflected_side_changes": changed("05-flat-paper","06-fold-paper",(720,314,899,551)),
    "hole_face_changes": changed("07-small-round","08-small-triangle",(598,265,682,407)),
    "small_hole_screen_stays": changed("07-small-round","08-small-triangle",(940,410,1090,570)),
    "heat_flow_changes": changed("12-water-normal","13-water-low-pressure",(463,323,593,484)),
    "half_lens_changes_projected_image": changed("09-image","10-image-half",(850,460,857,495)),
    "same_cart_different_instant": changed("14-cart-moving","15-cart-held",(218,200,1118,312)),
}
print(json.dumps(checks,indent=2),flush=True)
assert checks["fork_ball_changes"] > 15
assert checks["bell_drive_stays"] == 0
assert checks["bell_outside_changes"] > 200
assert checks["incident_side_stays"] == 0
assert checks["reflected_side_changes"] > 400
assert checks["hole_face_changes"] > 10
assert checks["small_hole_screen_stays"] == 0
assert checks["heat_flow_changes"] > 100
assert checks["half_lens_changes_projected_image"] > 35
assert checks["same_cart_different_instant"] > 50
(out/"report.json").write_text(json.dumps(checks,indent=2)+"\n",encoding="utf-8")
pairs = [
    ("FORK | FREE / HELD","01-fork","02-held",(516,113,1088,330)),
    ("BELL | AIR / LOW PRESSURE","03-bell-air","04-bell-low-air",(516,113,1088,330)),
    ("REFLECTION | PAPER FLAT / FOLDED","05-flat-paper","06-fold-paper",(423,304,959,653)),
    ("PINHOLE | ROUND / TRIANGULAR","07-small-round","08-small-triangle",(595,267,1088,587)),
    ("LENS | OPEN / UPPER HALF MASKED","09-image","10-image-half",(561,296,934,557)),
    ("WATER BATH | NORMAL / LOW INNER PRESSURE","12-water-normal","13-water-low-pressure",(421,179,1067,651)),
    ("MOTION | MOVING / HELD","14-cart-moving","15-cart-held",(211,149,1136,344)),
]
sheet=Image.new("RGB",(1150,len(pairs)*300),"#0b1623")
pen=ImageDraw.Draw(sheet)
for row,(title,a,b,box) in enumerate(pairs):
    y=row*300
    pen.text((20,y+9),title,fill="#c8e0ef")
    for left,key in ((10,a),(585,b)):
        im=frames[key].crop(box)
        im.thumbnail((550,265),Image.Resampling.LANCZOS)
        sheet.paste(im,(left+(550-im.width)//2,y+25+(265-im.height)//2))
sheet.save(out/"EnjoyClass-Experiments-and-Evidence.png")
