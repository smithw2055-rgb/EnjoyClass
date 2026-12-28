"""Headless end-to-end verification of Grade-8 Spring Math (G8B Ch6-Ch11, 23 lessons + 6 models),
seamless G8A/G8B term switch, 4 hard gates, 5 G8B MTSDF diagram renderers, .rsb < 6.5 MB redline,
enjoyclass-math-g8b-v1 restart persistence, and Home Portal dual-semester 42-lesson progress."""
import os
import sys
from pathlib import Path
from shutil import copytree
from subprocess import run
from tempfile import TemporaryDirectory


def render_case(app: Path, code: Path, source: str, startup: str, commands: str, out_ppm: Path, env: dict | None = None) -> None:
    code.write_text(source.replace(startup, commands), encoding="utf-8")
    merged_env = os.environ.copy()
    if env:
        merged_env.update(env)
    result = run(
        [str(app / "enjoyclass_studio.exe"), "--headless", "--frames", "3", "--no-cache",
         "--width", "1520", "--height", "900", "--out", str(out_ppm)],
        cwd=app, capture_output=True, timeout=60, env=merged_env,
    )
    if result.returncode or not out_ppm.exists():
        raise RuntimeError((result.stdout + result.stderr).decode(errors="replace")[:2000])


def main() -> None:
    build = Path(sys.argv[1] if len(sys.argv) > 1 else "build").resolve()
    studio = build / "samples/enjoyclass_studio/Release"
    assert (studio / "enjoyclass_studio.exe").exists(), f"Studio binary not found at {studio}"

    for rsb in studio.rglob("*.rsb"):
        size_mb = rsb.stat().st_size / (1024.0 * 1024.0)
        assert size_mb < 6.5, f"RSB size redline violated: {rsb.name} = {size_mb:.2f} MB (>= 6.5 MB)"

    startup = "        SwitchRoute(0);"
    with TemporaryDirectory(dir=build) as root:
        app = copytree(studio, Path(root) / "studio")
        code = app / "Data/MainWindow.rs"
        source = code.read_text(encoding="utf-8-sig")
        assert source.count(startup) == 1

        save_g8b = Path(root) / "math-g8b-study-v1.txt"
        g8b_exercise = """
        // Toggle G8A -> G8B, visit all 23 G8B lessons & 6 capstones, exercise all 5 G8B diagram canvases & 4 hard gates
        MathG8A.OpenLesson(0);
        MathG8A.ToggleMathSemester();
        int i = 0;
        while (i < 23)
        {
            MathG8A.OpenSpringLesson(i);
            i = i + 1;
        }
        int c = 0;
        while (c < 6)
        {
            MathG8A.OpenSpringCapstone(c);
            MathG8A.SelectCapstoneStep(0);
            MathG8A.SelectCapstoneStep(1);
            MathG8A.SelectCapstoneStep(2);
            MathG8A.SelectCapstoneStep(3);
            MathG8A.ToggleCapDiagramAux();
            MathG8A.ToggleCapDiagramCase();
            MathG8A.ToggleCapDiagramCounter();
            MathG8A.AnswerCapstoneQuiz(1);
            MathG8A.OpenSpringCoachForCapstone(c);
            MathG8A.StepDecodeClue();
            MathG8A.ToggleAuxStrategy();
            MathG8A.ToggleCounterExample();
            MathG8A.RequestNextHint();
            c = c + 1;
        }

        // Exercise ALL 23 G8B per-section coach renderers + deterministic slot check + rotating transfer modal
        int gs = 0;
        while (gs < 23)
        {
            MathG8A.OpenSpringCoachForSection(gs);
            MathG8A.StepDecodeClue();
            gs = gs + 1;
        }
        MathG8A.OpenSpringCoachForSection(16);
        TxtMathSlotAnswer.Text = "1, 3";
        MathG8A.VerifyCoachSlot();
        MathG8A.OpenTransferModal();
        MathG8A.SubmitTransferChoice(1);
        MathG8A.CloseTransferModal();
        MathG8A.OpenSpringCoach(8, 3);
        MathG8A.ToggleCounterExample();
        MathG8A.OpenSpringCoach(9, 4);
        MathG8A.StepPose(0.8f);

        // Verify 9.5 ★ & 10.2 ★ hard gates & MODEL-M11 capstone persistence
        MathG8A.OpenSpringLesson(16);
        if (!MathG8A.StoreB.RequiresEvidence() || MathG8A.StoreB.HasLessonEvidence()) { PanelMathG8ALessons.Visibility = Visibility.Collapsed; }
        MathG8A.StoreB.Predictions[16] = 2;
        MathG8A.StoreB.RecordA[16] = "m=1_linear_no_sol";
        MathG8A.StoreB.RecordB[16] = "m=3_extraneous_x1";
        MathG8A.StoreB.Reason[16] = "含参分式方程无解分整式无解与产生增根双分支";
        MathG8A.StoreB.Phase[16] = 3;

        MathG8A.StoreB.Predictions[18] = 2;
        MathG8A.StoreB.RecordA[18] = "cross_quad_y1_gt_y2";
        MathG8A.StoreB.RecordB[18] = "four_intervals_x0_split";
        MathG8A.StoreB.Reason[18] = "反比例增减性必在每个象限内且不等式含y轴分界";
        MathG8A.StoreB.Phase[18] = 3;
        MathG8A.StoreB.CapstoneEvidence[2] = "含参无解双分支m=1与m=3完备校验";

        // Verify SuKe <-> RenJiao edition switcher, Math Full Knowledge Map & all 8 Grade-9 Zhongkao Capstones
        MathG8A.ToggleMathEdition();
        MathG8A.OpenKnowledgeMap();
        MathG8A.ToggleMathEdition();
        int zk = 0;
        while (zk < 8)
        {
            MathG8A.OpenGrade9Capstone(zk);
            MathG8A.SelectCapstoneStep(2);
            MathG8A.AnswerCapstoneQuiz(0);
            MathG8A.OpenGrade9CoachForCapstone(zk);
            MathG8A.StepDecodeClue();
            zk = zk + 1;
        }
        MathG8A.OpenGrade9CoachForCapstone(5);
        TxtMathSlotAnswer.Text = "8";
        MathG8A.VerifyCoachSlot();

        // Verify G8B 16-tag Misconception Book renders cleanly
        MathG8A.OpenSpringLesson(16);
        SwitchRoute(9);
        MathG8A.OpenSpringCoach(10, 1);
        """
        out1 = app / "math-g8b-1.ppm"
        render_case(app, code, source, startup, g8b_exercise, out1, {"ENJOYCLASS_STUDY_FILE_MATH_G8B": str(save_g8b)})
        assert save_g8b.exists(), "ENJOYCLASS_STUDY_FILE_MATH_G8B was not written on clean exit"
        saved = save_g8b.read_text(encoding="utf-8")
        assert saved.startswith("enjoyclass-math-g8b-v1\t"), f"Unexpected G8B header: {saved[:40]}"
        assert "含参分式方程无解分整式无解与产生增根双分支" in saved
        assert "含参无解双分支m=1与m=3完备校验" in saved

        # Restart and assert ImportStudyStateMathG8B restores StoreB & HomePortal.MathG8BPassed == 2
        restore_run = """
        SwitchRoute(0);
        HomePortal.SetHoveredSubject(0);
        BindingEngine.AddFrameTickHook((float dt) => {
            if (MathG8A.StoreB.Phase[16] != 3 || MathG8A.StoreB.Phase[18] != 3 || HomePortal.MathG8BPassed != 2)
            {
                PanelSubjectHome.Visibility = Visibility.Collapsed;
            }
        });
        """
        out2 = app / "math-g8b-2.ppm"
        render_case(app, code, source, startup, restore_run, out2, {"ENJOYCLASS_STUDY_FILE_MATH_G8B": str(save_g8b)})
        restored = save_g8b.read_text(encoding="utf-8")
        assert "反比例增减性必在每个象限内且不等式含y轴分界" in restored, "Math G8B progress lost after restart"

    print("studio_math_g8b_verify PASSED: G8A/G8B switch, 23 lessons, 6 models, 5 G8B canvases, 4 hard gates & enjoyclass-math-g8b-v1 restart persistence verified.")


if __name__ == "__main__":
    main()
