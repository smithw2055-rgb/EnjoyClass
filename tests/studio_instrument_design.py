"""D3D11 instrument contact sheets from the packaged Studio (requires Pillow)."""
import argparse
import json
from pathlib import Path
from shutil import copytree
from subprocess import run
from tempfile import TemporaryDirectory
from PIL import Image, ImageChops, ImageDraw

FREE = [102, 103, 104, 108, 109, 111, 112, 113, 116, 117, 118, 119, 121]
CHAPTERS = {
    "01-sound":"SwitchRoute(1); Instruments.AdjustInstrument(440.0f);",
    "02-reflection":"SwitchRoute(2); Ch2.SetSubMode(1); Instruments.AdjustInstrument(50.0f);",
    "03-lens":"SwitchRoute(3); Instruments.AdjustInstrument(25.0f); Ch3.Sync(true);",
    "04-water-bath":"SwitchRoute(4); Ch4.ShowHypoPlateau(); Ch4.TimeSec = 60.0f; Ch4.Sync();",
    "05-track":"SwitchRoute(5); Ch5.ApplyMode(1); Instruments.AdjustInstrument(5.0f);",
    "06-mirror":"SwitchRoute(2); Ch2.SetSubMode(0);",
    "07-pinhole":"SwitchRoute(2); Ch2.SetSubMode(2); Instruments.AdjustInstrument(4.0f);",
    "08-cups":"SwitchRoute(4); Ch4.SetSubMode(1);",
    "09-condensation":"SwitchRoute(4); Ch4.SetSubMode(2);",
}

def sheet(pairs, out, size, columns):
    w,h=size
    image=Image.new("RGB",(w*columns,(h+26)*((len(pairs)+columns-1)//columns)),"#0c1520")
    pen=ImageDraw.Draw(image)
    for i,(name,im) in enumerate(pairs):
        x,y=(i%columns)*w,(i//columns)*(h+26)
        pen.text((x+8,y+7),name,fill="#d5eaf7")
        image.paste(im.resize(size,Image.Resampling.LANCZOS),(x,y+26))
    image.save(out)

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("out",type=Path)
    parser.add_argument("--baseline",type=Path)
    args=parser.parse_args()
    build=Path("build").resolve()
    suite = {**CHAPTERS, **{str(i):f"Lessons.OpenLesson({i-100}); Lessons.GoToLessonLab(); Capstones.SetBenchPrediction(1); Capstones.RecordBench();" for i in FREE}}
    suite["109-concave"]="Lessons.OpenLesson(9); Lessons.GoToLessonLab(); Bench.Cycle(); Capstones.RecordBench();"
    out=args.out.resolve()
    out.mkdir(parents=True,exist_ok=True)
    main,free,changes=[],[],{}
    with TemporaryDirectory(dir=build) as temp:
        app=copytree(build/"samples/enjoyclass_studio/Release",Path(temp)/"studio")
        src=app/"Data/MainWindow.rs"
        source=src.read_text(encoding="utf-8-sig")
        start="        SwitchRoute(0);"
        assert source.count(start)==1
        for name,commands in suite.items():
            src.write_text(source.replace(start,"        "+commands),encoding="utf-8")
            ppm=Path(temp)/(name+".ppm")
            result=run([app/"enjoyclass_studio.exe","--headless","--frames","4","--no-cache",
                        "--backend","d3d11","--width","1520","--height","900","--out",ppm],
                       cwd=app,capture_output=True,timeout=90)
            if result.returncode or not ppm.exists() or b"backend=d3d11" not in result.stdout+result.stderr:
                raise RuntimeError((result.stdout+result.stderr).decode(errors="replace"))
            with Image.open(ppm) as frame:
                assert frame.size==(1520,900), name
                # Instrument region only. Navigation, chart and tutor excluded.
                on_free_bench=name.isdigit() or name=="109-concave"
                box=(323,68,1123,370) if on_free_bench else (213,125,1137,601)
                art=frame.convert("RGB").crop(box)
            assert sum(lo!=hi for lo,hi in art.getextrema())==3, name
            art.save(out/(name+".png"))
            if args.baseline and (args.baseline/(name+".png")).exists():
                with Image.open(args.baseline/(name+".png")) as old:
                    diff=ImageChops.difference(art,old.convert("RGB"))
                changes[name]=sum(max(rgb)>8 for rgb in diff.get_flattened_data())
            (free if on_free_bench else main).append((name,art))
            print(name,flush=True)
    with Image.open(out/"109.png") as first, Image.open(out/"109-concave.png") as second:
        # The lens itself must change profile, not just the rays or telemetry.
        box=(332,72,369,204)
        mask=ImageChops.difference(first.crop(box),second.crop(box))
        assert sum(max(rgb)>20 for rgb in mask.get_flattened_data())>800, "Lens profile did not change"
    for name,count in changes.items():
        if name != "04-water-bath":
            assert count > 1000, (name, "instrument change not visible")
    sheet(main,out/"enjoyclass-chapters.png",(462,238),3)
    sheet(free,out/"enjoyclass-free-benches.png",(400,151),3)
    (out/"report.json").write_text(json.dumps({
        "backend":"d3d11","viewport":[1520,900],"rendered":list(suite),
        "changed_pixels_vs_baseline":changes},indent=2)+"\n",encoding="utf-8")

if __name__=="__main__":
    main()
