"""Windows, configured Release build, Pillow and a Visual Studio developer terminal.

python tests/studio_chapter_review.py --prepare
msbuild build/review.vcxproj /p:Configuration=Release /p:Platform=x64
python tests/studio_chapter_review.py
"""
from pathlib import Path
from PIL import Image, ImageChops, ImageDraw
import csv
import os
import re
import shutil
import subprocess
import sys

BUILD = Path(__file__).resolve().parents[1] / "build"
APP = BUILD / "chapter-run"
SOURCE = BUILD / "samples/enjoyclass_studio/Release"
SECTIONS = {"M": [0,5,9,12,14,0,4,7,13,18,20],
            "P": [0,4,8,13,19,0,4,8,14,17],
            "C": [1,3,7,11,14,1,5,7,9]}


def prepare():
    """Create an isolated Windows test target using the configured Studio link settings."""
    APP.mkdir(exist_ok=True)
    launcher = BUILD/"generated/enjoyclass_studio_launcher.cpp"
    src = launcher.read_text("utf8")
    hook = "        const std::uint64_t stepCount"
    assert src.count(hook) == 1
    src = src.replace(hook, r'''
        for (unsigned i = 0; i < frames; ++i) {
            aero::UnifiedValue result{};
            if (!host.InvokeScriptMethod(host.RootScriptObject(), "ReviewNext", {}, &result)) return 3;
            std::string action;
            if (const auto* str = std::get_if<aero::rs_rt::StringValue>(&result)) action = str->str();
            if (const auto* ref = std::get_if<aero::rs_rt::ObjectRef>(&result)) {
                if (auto text = host.Domains().stringViewAcrossDomains(*ref)) action = *text;
            }
            if (action != "open") {
                float x = 0, y = 0;
                if (sscanf_s(action.c_str(), "%f %f", &x, &y) != 2 || x <= 0 || y <= 0) return 6;
                host.InjectClick(x, y);
            }
            host.StepFrame(stepDt, false);
            host.StepFrame(stepDt, true);
            std::vector<std::uint8_t> pixels;
            if (!host.RenderHeadlessRgba(width, height, pixels)) return 4;
            if (!aero::app::WriteRgba8PpmFile("shot"+std::to_string(i)+".ppm",width,height,pixels)) return 5;
            std::cout << "shot " << i << " " << action << std::endl;
        }
        return 0;
''' + hook)
    (BUILD/"review.cpp").write_text(src,"utf8")
    project = (BUILD/"enjoyclass_studio.vcxproj").read_text("utf8")
    project = re.sub(r'<(CustomBuild|PostBuildEvent|ProjectReference)\b.*?</\1>', '', project, flags=re.S)
    project = project.replace(str(launcher), str(BUILD/"review.cpp")).replace(str(SOURCE), str(APP))
    project = project.replace("enjoyclass_studio.dir","review.dir").replace(">enjoyclass_studio</TargetName>",">review</TargetName>")
    assert str(BUILD/"review.cpp") in project and str(APP) in project
    (BUILD/"review.vcxproj").write_text(project,"utf8")


def scenes(subject, chapter, section):
    spring = chapter > 5
    store = "StoreB" if spring else "Store"
    method = "OpenSpringLesson" if spring else "OpenLesson"
    if subject == "P":
        if spring:
            start = f"SetSemesterSilent(1); G8B.Store.LastCase[{section}] = 0; G8B.OpenLesson({section});"
            case = "G8BCase1"
            lab = click("BtnG8BToggleA" if chapter == 8 else "BtnG8BParamAPlus")
        else:
            start = f"SetSemesterSilent(0); Lessons.OpenLesson({section}); Lessons.Observe(0);"
            case = "CaseTab1"
            lab = 'action = "845 455";'
    else:
        ctrl = "MathG8A" if subject == "M" else "ChemG9A"
        start = f"{ctrl}.{store}.LastCase[{section}] = 0; {ctrl}.{method}({section});"
        case = "MathCase1" if subject == "M" else "ChemCase1"
        lab = 'action = "1204 179";' if subject == "M" else 'action = "1338 723";'
    return [start, click(case), click("BtnModeLab"), lab]


def click(button):
    return (f'action = "" + (int)({button}.ViewportX + {button}.ActualWidth * 0.5f) + " "'
            f' + (int)({button}.ViewportY + {button}.ActualHeight * 0.5f);')


def render(out):
    shutil.copytree(SOURCE, APP, dirs_exist_ok=True)
    path = APP / "Data/MainWindow.rs"
    source = path.read_text("utf-8-sig")
    commands, names = [], []
    for subject, sections in SECTIONS.items():
        for chapter, section in enumerate(sections, 1):
            name = f"{subject}{chapter:02}"
            for action in scenes(subject, chapter, section):
                commands.append(f"if (_qa == {len(commands)}) {{ {action} }}")
                names.append(name)
    path.write_text(source.rstrip()[:-1] + """
    private int _qa = 0;
    public string ReviewNext()
    {
        string action = "open";
""" + "\n".join(commands) + """
        _qa = _qa + 1;
        BindingEngine.Flush();
        return action;
    }
}
""", "utf8")
    env = {k:v for k,v in os.environ.items() if not k.startswith("ENJOYCLASS_STUDY_FILE")}
    for i in range(len(names)):
        (APP / f"shot{i}.ppm").unlink(missing_ok=True)
    subprocess.run([APP/"review.exe","--headless","--no-cache","--frames",str(len(names)),
                    "--width","1428","--height","758"], cwd=APP, env=env, check=True, timeout=240)
    out.mkdir(exist_ok=True)
    failures = []
    with (out/"delta.csv").open("w", newline="") as fp:
        writer = csv.writer(fp)
        writer.writerow(["chapter","lesson_pixels","lab_pixels"])
        for i in range(0,len(names),4):
            frames = [Image.open(APP/f"shot{i+j}.ppm").convert("RGB") for j in range(4)]
            for j, frame in enumerate(frames):
                frame.save(out/f"{names[i]}-{j}.png", compress_level=1)
            def diff(j):
                d = ImageChops.difference(frames[j],frames[j+1]).convert("L")
                return sum(d.crop((355,134,1040,572)).histogram()[15:])
            changes = diff(0), diff(2)
            writer.writerow([names[i], *changes])
            if min(changes) == 0 or diff(1) < 10000:
                failures.append(names[i])
    for subject, sections in SECTIONS.items():
        for start in range(1,len(sections)+1,4):
            rows = min(4,len(sections)-start+1)
            sheet = Image.new("RGB",(1480,rows*222),"white")
            for row in range(rows):
                name = f"{subject}{start+row:02}"
                for j in range(4):
                    with Image.open(out/f"{name}-{j}.png") as img:
                        shot = img.crop((158,105,1270,577)) if j < 2 else img
                        sheet.paste(shot.resize((368,196 if j >= 2 else 156)), (370*j,row*222+20))
                ImageDraw.Draw(sheet).text((2,row*222),name,fill="black")
            sheet.save(out/f"{subject}-{start}.jpg",quality=90)


    write_gallery(out)
    if failures:
        raise RuntimeError(f"No visible transition: {failures}")


def write_gallery(out):
    html = ["""<!doctype html><html lang="zh-CN"><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>EnjoyClass 逐章交互复测</title>
<style>
body{background:#f6f3ec;color:#243540;font:16px/1.6 system-ui;margin:3vw}
main{max-width:1600px;margin:auto}a{color:#076779}nav{display:flex;gap:1em}
section{display:grid;grid-template-columns:1fr 1fr;gap:16px}
figure{margin:0}img{width:100%;height:auto;border:1px solid #d9d3c7;border-radius:8px}
h2{border-top:1px solid #d9d3c7;padding-top:16px}h3{margin:28px 0 8px}
@media(max-width:800px){section{grid-template-columns:1fr}}
</style><main><h1>EnjoyClass 逐章交互复测</h1>
<nav><a href="#M">数学</a><a href="#P">物理</a><a href="#C">化学</a>
<a href="delta.csv">画面变化数据</a></nav>
<p>每章抽查一节。应用测试宿主在 1428 × 758 下渲染，点击图片可查看原图。</p>"""]
    for subject, title in zip("MPC", ("数学", "物理", "化学")):
        html.append(f'<h2 id="{subject}">{title}</h2>')
        for chapter in range(1, len(SECTIONS.get(subject, [])) + 1):
            name = f"{subject}{chapter:02}"
            html.append(f'<h3 id="{name}">{title} · 第 {chapter} 章</h3><section>')
            for j, label in enumerate(("初始示例", "切换示例", "进入工作台", "调整参数或观察进度")):
                src = f"{name}-{j}.png"
                html.append(f'<figure><figcaption>{label}</figcaption><a href="{src}">'
                            f'<img loading="lazy" alt="{name} {label}" width="1428" height="758" src="{src}"></a></figure>')
            html.append("</section>")
    (out/"index.html").write_text("".join(html) + "</main></html>", "utf8")


if __name__ == "__main__":
    if sys.argv[1:] == ["--prepare"]:
        prepare()
    else:
        render(BUILD / "chapter-review")
