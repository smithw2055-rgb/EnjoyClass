"""Drive the actual coach -> native proof validator -> feedback callback."""
from pathlib import Path
from shutil import copytree
from tempfile import TemporaryDirectory

from studio_science_zhongkao_verify import render_case

PROOFS = [
    ("OpenCoachForCapstone(0); MathG8A.StepPose(0.75f)", "AB=AE,AC=AC,@BAC=@EAC;ABC=AEC;SAS"),
    ("OpenCoachForCapstone(0); MathG8A.ToggleCasePose()", "AB=AE,AD=AD,@BAD=@EAD;ABD=AED;SAS"),
    ("OpenCoachForCapstone(2); MathG8A.ToggleCasePose()", "AH=XH,HP=HP,@AHP=@XHP;AHP=XHP;SAS"),
    ("OpenSpringCoachForCapstone(1); MathG8A.ToggleCasePose()", "EF//GH;EF=GH;AC+BD"),
    ("OpenGrade9CoachForCapstone(1); MathG8A.ToggleCasePose()", "@ODA=@CAD;OD//AC;OD⊥DE"),
    ("OpenCoach(1,2)", "AB=DE,AC=DF,@A=@D;ABC=DEF;SAS"),
    ("OpenCoachForCapstone(0)", "∠BDE=∠CDA，DE=DA，BD=CD；△BDE≌△CDA；SAS"),
    ("OpenCoachForCapstone(1)", "OA=OB,OC=OD,@AOC=@BOD;OAC=OBD;SAS"),
    ("OpenCoachForCapstone(1); MathG8A.ToggleCasePose()", "@ADC=@CEB,@CAD=@BCE,AC=BC;ADC=CEB;AAS"),
    ("OpenGrade9CoachForCapstone(3)", "@ADC=@CDB,@ACD=@CBD;ADC~CDB;AA"),
    ("OpenGrade9CoachForCapstone(7); MathG8A.ToggleCasePose()", "OP/OB=OQ/OP,@POQ=@BOP;OPQ~OBP;SAS"),
]
SLOTS = [
    ("OpenCoach(1,1)", "△ADE"), ("OpenCoach(1,2)", "HL"),
    ("OpenCoach(1,4)", "17"), ("OpenCoach(3,0)", "sqrt(7),5"),
    ("OpenSpringCoach(8,2)", "DC∥BA"), ("OpenSpringCoach(8,3)", "互相平分"),
]


def main():
    build = Path("build").resolve()
    with TemporaryDirectory(dir=build) as folder:
        app = copytree(build / "samples/enjoyclass_studio/Release", Path(folder) / "studio")
        code = app / "Data/MainWindow.rs"
        notes = app / "notes.txt"
        source = code.read_text(encoding="utf-8-sig")
        cases = []
        for route, answer in PROOFS + SLOTS:
            proof = (route, answer) in PROOFS
            field = "MathProofInput" if proof else "TxtMathSlotAnswer"
            submit = "SubmitGeometry(true)" if proof else "VerifyCoachSlot()"
            for valid in (False, True):
                value = answer if valid else (answer.split(";")[0].split("；")[0] if proof else "SSA")
                cases.append(f'MathG8A.{route}; {field}.Text = "{value}"; MathG8A.{submit};')
        callback = "MathG8A.ApplyGeometryResult(passed, message);"
        probe = """
        bool correct = passed == (trial % 2 == 1);
        if (trial < PROOF_TRIALS) { correct = correct && MathProofFeedback.Text.Contains(passed ? "证明通过" : "请修正"); }
        else { correct = correct && MathG8A.CounterExampleOn != passed; }
        MathG8A.Grade9Notes[0] = MathG8A.Grade9Notes[0] + (correct ? "Y" : "N");
        trial = trial + 1;
        NextTrial();
        """
        probe = probe.replace("PROOF_TRIALS", str(2 * len(PROOFS)))
        method = "    private int trial = 0;\n    private void NextTrial() {\n"
        method += "\n".join(f"if (trial == {i}) {{ {case} }}" for i, case in enumerate(cases))
        marker = "    public void OnGeometryResult"
        source = source.replace(marker, method + "\n    }\n" + marker).replace(callback, callback + probe)
        render_case(app, code, source, "        SwitchRoute(0);", "        NextTrial();",
                    app / "test.ppm", {"ENJOYCLASS_STUDY_FILE_ZHONGKAO": str(notes)}, frames=len(cases)+4)
        state = notes.read_text(encoding="utf8")
        assert "Y" * len(cases) in state, state
        print(f"All {len(cases)} geometry submissions passed")


if __name__ == "__main__":
    main()
