"""Verify Studio's native, atomic, isolated headless study storage via two launches."""
from pathlib import Path
import os
from shutil import copytree
from subprocess import run
import sys
from tempfile import TemporaryDirectory

studio = Path(sys.argv[1] if len(sys.argv) > 1 else
              "build/samples/enjoyclass_studio/Release/enjoyclass_studio.exe").resolve()

with TemporaryDirectory(prefix="enjoyclass-study-") as folder:
    root = Path(folder)
    app = copytree(studio.parent, root / "studio")
    data = app / "Data"
    for old_rs in list(data.rglob("*.rs")):
        old_rs.unlink()
    (data / "MainWindow.xaml").write_text(
        '<Window xmlns="http://schemas.microsoft.com/winfx/2006/xaml/presentation" '
        'xmlns:x="http://schemas.microsoft.com/winfx/2006/xaml" '
        'x:Class="EnjoyClass.Studio.MainWindow"><TextBlock Text="test"/></Window>',
        encoding="utf-8",
    )
    (data / "MainWindow.rs").write_text(
        """module EnjoyClass.Studio;
import Aero.UI;
public partial class MainWindow : Window {
    private string value = "seed";
    public MainWindow() : base() { InitializeComponent(); }
    public void ImportStudyState(string saved) { value = saved + "|恢复"; }
    public string ExportStudyState() { return value; }
}
public MainWindow CreateMainWindow() { return new MainWindow(); }
""",
        encoding="utf-8",
    )
    file = root / "isolated" / "study.txt"
    env = os.environ.copy()
    env["ENJOYCLASS_STUDY_FILE"] = str(file)

    def restart():
        args = [str(app / studio.name), "--headless", "--no-cache", "--frames", "1"]
        result = run(args, cwd=app, env=env, capture_output=True, timeout=90)
        if result.returncode != 0:
            raise AssertionError((result.stdout + result.stderr).decode(errors="replace"))

    restart()
    assert file.read_text(encoding="utf-8") == "seed"
    restart()
    assert file.read_text(encoding="utf-8") == "seed|恢复"
    assert not list(file.parent.glob("*.tmp")), "temporary file was not removed"
    oversized = b"x" * (256 * 1024 + 1)
    file.write_bytes(oversized)
    restart()
    assert file.read_bytes() == oversized, "unreadable existing progress was overwritten"
    print("Studio progress retained through process restart; oversized files were preserved.")
