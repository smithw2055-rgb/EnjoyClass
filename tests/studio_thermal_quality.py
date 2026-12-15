"""D3D11 water-bath visual regression. Run from the project root after building Release."""
import argparse
from datetime import datetime
import json
from pathlib import Path
from shutil import copytree
from subprocess import run
from tempfile import TemporaryDirectory

from PIL import Image, ImageChops, ImageDraw


def different(a, b, box):
    return ImageChops.difference(a.crop(box), b.crop(box)).getbbox() is not None


def render(app, out, source, name, width, height, time=60, heater=True):
    startup = "        SwitchRoute(0);"
    assert source.count(startup) == 1
    scenario = ("        SwitchRoute(4); Ch4.ShowHypoPlateau(); "
                f"Ch4.HeaterOn = {str(heater).lower()}; Ch4.TimeSec = {time:.1f}f; Ch4.Sync();")
    (app/"Data/MainWindow.rs").write_text(source.replace(startup,scenario),encoding="utf-8")
    ppm = out/f"{name}.ppm"
    run([app/"enjoyclass_studio.exe","--headless","--frames","4","--no-cache",
         "--backend","d3d11","--width",str(width),"--height",str(height),"--out",ppm],
        cwd=app,check=True,timeout=90)
    with Image.open(ppm) as image:
        frame=image.convert("RGB")
    assert frame.size==(width,height)
    frame.save(out/f"{name}.png")
    return frame


def wall_step_p95(frame):
    """Measure row-to-row blue changes at the high contrast silhouette."""
    pix=frame.load()
    result=[]
    for lo,hi,direction in ((345,356,1),(487,497,-1)):
        steps=[]
        horizontal=[]
        for y in range(378,450):
            # The annotation leader crosses the right wall here.
            if direction<0 and 396<=y<=408:
                continue
            def edge(x):
                return direction*(pix[x+1,y][2]-pix[x,y][2])
            peak=max(range(lo,hi),key=edge)
            horizontal.append(edge(peak))
            steps.append(max(abs(pix[x,y+1][2]-pix[x,y][2]) for x in range(peak-1,peak+2)))
        assert sorted(horizontal)[len(horizontal)//2]>=60, "Wall edge lost definition"
        result.append(sorted(steps)[int(.95*len(steps))])
    return result


def compare_materials(before, after, out):
    regions={"glass_wall":(353,340,388,457),"flame":(384,477,460,528),
             "highlights":(649,315,888,497)}
    for label, box in regions.items():
        assert different(before,after,box), f"{label} has no rendered diff"
    d=Image.new("RGB",(960,622),"#0c1824")
    draw=ImageDraw.Draw(d)
    draw.text((8,10),"BEFORE  |  Same 48 C frame",fill="#e2eff8")
    draw.text((487,10),"AFTER  |  Tapered reflections and soft flame",fill="#e2eff8")
    for frame, left in ((before,6),(after,486)):
        d.paste(frame.crop((336,316,512,531)).resize((352,430),Image.Resampling.LANCZOS),(left+56,30))
        d.paste(frame.crop((640,312,890,500)).resize((200,150),Image.Resampling.LANCZOS),(left+132,464))
    d.save(out/"EnjoyClass-materials-before-after.png")
    return list(regions)


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--baseline",type=Path,help="Prior D3D11 1520x900 frame, 60s, heater on")
    args=parser.parse_args()
    build=Path("build").resolve()
    studio=build/"samples/enjoyclass_studio/Release"
    out=build/("thermal-materials-"+datetime.now().strftime("%Y%m%d-%H%M%S"))
    out.mkdir()
    print(f"QUALITY_ROOT={out}",flush=True)
    with TemporaryDirectory(dir=build) as tmp:
        app=copytree(studio,Path(tmp)/"studio")
        src=(app/"Data/MainWindow.rs").read_text(encoding="utf-8-sig")
        normal=render(app,out,src,"hypo-60",1520,900)
        more=render(app,out,src,"hypo-76",1520,900,76)
        off=render(app,out,src,"hypo-off",1520,900,heater=False)
        narrow=render(app,out,src,"hypo-narrow",1280,800)
        wide=render(app,out,src,"hypo-large",1920,1080)
    regions={"temperature":(457,266,535,283),"lattice":(658,302,880,509),
             "potential":(860,630,1125,648),"glass":(351,335,494,414),
             "flame":(405,481,441,527)}
    assert not different(normal,more,regions["temperature"]), "Temperature left the platform"
    for key in ("lattice","potential"):
        assert different(normal,more,regions[key]), f"No melting change in {key}"
    assert not different(normal,off,regions["glass"]), "Heater toggle changed glass art"
    assert different(normal,off,regions["flame"]), "Heater toggle did not remove the flame"
    core=ImageChops.difference(normal.crop(regions["flame"]),off.crop(regions["flame"]))
    assert sum(r>35 for r,g,b in core.get_flattened_data())>120, "Flame core is missing"
    # Check the ambient lobe, away from the inner flame and its warmer envelope.
    def extra(x,y):
        return max(0,normal.getpixel((x,y))[0]-off.getpixel((x,y))[0])
    profiles=[[extra(x,y) for x in range(389,409)] for y in (500,503,506,509)]
    step=max(abs(a-b) for line in profiles for a,b in zip(line,line[1:]))
    assert 2<=max(map(max,profiles)) and step<=13, f"Hard or missing halo edge: {profiles}"
    normal.crop((205,108,1147,666)).save(out/"EnjoyClass-48C-materials.png")
    # At 1520x900 the enlarged width of the bulb must be visible inside
    # the bottom sample, not midway up the tube or pressed into the glass tip.
    def mercury_width(y):
        return sum(r>125 and r-g>55 and r-b>45
                   for r,g,b in (normal.getpixel((x,y)) for x in range(413,432)))
    assert max(mercury_width(y) for y in range(436,442))>=5, "Bulb is not visible in sample"
    assert max(mercury_width(y) for y in range(402,423))<=5, "Bulb is still above the sample"
    assert all(mercury_width(y)==0 for y in range(445,452)), "Bulb touches the tip of the tube"
    wall_steps=wall_step_p95(normal)
    assert max(wall_steps)<=24, f"Stair steps at glass silhouette: {wall_steps}"
    changed=[]
    if args.baseline:
        with Image.open(args.baseline) as b:
            assert b.size==normal.size
            changed=compare_materials(b.convert("RGB"),normal,out)
    report={"backend":"d3d11","viewports":[list(im.size) for im in [narrow,normal,wide]],
            "platform_temperature_unchanged":True,"thermometer_bulb_inside_sample":True,"lattice_and_potential_change":True,
            "wall_vertical_blue_step_p95":wall_steps,"heater_glow_off":True,"halo_max_adjacent_red_delta":step,"baseline_differences":changed}
    (out/"quality-report.json").write_text(json.dumps(report,indent=2)+"\n",encoding="utf-8")
    print(json.dumps(report))


if __name__=="__main__":
    main()
