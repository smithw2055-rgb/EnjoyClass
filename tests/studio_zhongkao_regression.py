"""Check real Studio grading callbacks, G9 isolation and note recovery across restarts."""
import sys
from pathlib import Path
from shutil import copytree
from tempfile import TemporaryDirectory

from studio_science_zhongkao_verify import render_case


def main():
    build = Path(sys.argv[1] if len(sys.argv) > 1 else "build").resolve()
    with TemporaryDirectory(dir=build) as root:
        app = copytree(build / "samples/enjoyclass_studio/Release", Path(root) / "studio")
        code = app / "Data/MainWindow.rs"
        source = code.read_text(encoding="utf-8-sig")
        startup = "        SwitchRoute(0);"
        notes = Path(root) / "notes.txt"
        env = {"ENJOYCLASS_STUDY_FILE_ZHONGKAO": str(notes)}
        exercise = r'''
        SciZhongkao.OpenPhysicsZhongkao(3);
        TxtSciZkSlotAnswer.Text = "999";
        SciZhongkao.VerifySlot();
        if (SciZkSlotFeedback.Text.Contains("核验通过")) { MathG8A.Grade9Notes[2] = "leak"; }
        MathG8A.OpenGrade9Capstone(4);
        MathCapInput.Text = "数学%09\n第二行";
        MathG8A.SaveCapstoneEvidence();
        MathG8A.OpenGrade9CoachForCapstone(4);
        MathG8A.LockPrediction(1);
        MathG8A.RecordCoachEvidence();
        MathG8A.OpenCurrentLesson();
        if (MathG8A.MathTermMode == 2 && MathG8A.Store.Predictions[0] == 0 && MathG8A.Store.RecordA[0] == "")
        {
            SciZhongkao.OpenPhysicsZhongkao(3);
            TxtSciZkNote.Text = "物理";
            SciZhongkao.SaveNote();
        }
        SciZhongkao.OpenChemZhongkao(7);
        TxtSciZkNote.Text = "化学";
        SciZhongkao.SaveNote();
        MathG8A.OpenCoachForCapstone(7);
        TxtMathSlotAnswer.Text = "9,-1,-4,7/8";
        MathG8A.VerifyCoachSlot();
        '''
        callback = "MathG8A.ApplySetResult(passed);"
        probe = source.replace(callback, callback + ' if (passed && MathG8A.CurrentStage == 4) { MathG8A.Grade9Notes[0] = "matched"; }')
        render_case(app, code, probe, startup, exercise, Path(root) / "first.ppm", env)
        state = notes.read_text(encoding="utf-8")
        assert "leak" not in state
        for value in ("物理", "化学", "数学%2509%0A第二行", "matched"):
            assert value in state, (value, state)
        # Confirm that import decoded the notes before the next export.
        export = "    public string ExportStudyStateZhongkao()\n    {"
        check = r'''
        if (MathG8A.Grade9Notes[4] == "数学%09\n第二行" && SciZhongkao.PhysicsNotes[3] == "物理" && SciZhongkao.ChemNotes[7] == "化学")
        {
            MathG8A.Grade9Notes[1] = "restored";
        }
        '''
        render_case(app, code, source.replace(export, export + check), startup,
                    "        SciZhongkao.OpenPhysicsZhongkao(3); SciZhongkao.SelectStage(2);",
                    Path(root) / "second.ppm", env)
        assert "restored" in notes.read_text(encoding="utf-8")
        print("Grade 9 isolation, exact set grading and note restart passed")


if __name__ == "__main__":
    main()
