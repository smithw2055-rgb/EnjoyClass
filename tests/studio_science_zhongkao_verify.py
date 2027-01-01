"""Headless end-to-end verification of Physics Zhongkao Capstones (ZK-P01..ZK-P08)
and Chemistry Zhongkao Capstones (ZK-C01..ZK-C08):
- .rsb < 6.5 MB redline
- All 8 Physics + 8 Chemistry Zhongkao models load, step through all 4 analysis stages
- Deterministic Step-3 quantitative slot verification accepts exact Zhongkao answers
- Isomorphic Zhongkao variant quiz feedback & personal review note saving
- Dedicated MTSDF vector diagram canvases render headless frames cleanly
- Direct jump-to-related-lab navigation works for both Physics and Chemistry."""
import os
import sys
from pathlib import Path
from shutil import copytree
from subprocess import run
from tempfile import TemporaryDirectory


def render_case(app: Path, code: Path, source: str, startup: str, commands: str, out_ppm: Path, env: dict | None = None, frames: int = 3) -> None:
    code.write_text(source.replace(startup, commands), encoding="utf-8")
    merged_env = os.environ.copy()
    if env:
        merged_env.update(env)
    result = run(
        [str(app / "enjoyclass_studio.exe"), "--headless", "--frames", str(frames), "--no-cache",
         "--width", "1520", "--height", "900", "--out", str(out_ppm)],
        cwd=app, capture_output=True, timeout=60, env=merged_env,
    )
    if result.returncode or not out_ppm.exists():
        raise RuntimeError((result.stdout + result.stderr).decode(errors="replace")[:2000])


def main() -> None:
    build = Path(sys.argv[1] if len(sys.argv) > 1 else "build").resolve()
    studio = build / "samples/enjoyclass_studio/Release"
    assert (studio / "enjoyclass_studio.exe").exists(), f"Studio binary not found at {studio}"

    max_rsb_mb = 0.0
    for rsb in studio.rglob("*.rsb"):
        size_mb = rsb.stat().st_size / (1024.0 * 1024.0)
        if size_mb > max_rsb_mb:
            max_rsb_mb = size_mb
        assert size_mb < 6.5, f"RSB size redline violated: {rsb.name} = {size_mb:.2f} MB (>= 6.5 MB)"

    startup = "        SwitchRoute(0);"
    with TemporaryDirectory(dir=build) as root:
        app = copytree(studio, Path(root) / "studio")
        code = app / "Data/MainWindow.rs"
        source = code.read_text(encoding="utf-8-sig")
        assert source.count(startup) == 1

        # 1. Exercise ALL 8 Physics Zhongkao models (ZK-P01..ZK-P08)
        phy_save = Path(root) / "phy_zk_check.txt"
        phy_exercise = """
        string[] phySlots = new string[8];
        phySlots[0] = "200"; phySlots[1] = "1:2"; phySlots[2] = "360"; phySlots[3] = "10";
        phySlots[4] = "290.4"; phySlots[5] = "0.75"; phySlots[6] = "19"; phySlots[7] = "40%";
        int[] phyQuiz = new int[8];
        phyQuiz[0] = 2; phyQuiz[1] = 1; phyQuiz[2] = 1; phyQuiz[3] = 1;
        phyQuiz[4] = 1; phyQuiz[5] = 0; phyQuiz[6] = 1; phyQuiz[7] = 1;

        int slotOk = 0;
        int quizOk = 0;
        int noteOk = 0;
        int i = 0;
        while (i < 8)
        {
            SciZhongkao.OpenPhysicsZhongkao(i);
            SciZhongkao.SelectStage(0);
            SciZhongkao.SelectStage(1);
            SciZhongkao.SelectStage(2);
            SciZhongkao.SelectStage(3);
            TxtSciZkSlotAnswer.Text = phySlots[i];
            SciZhongkao.VerifySlot();
            if (SciZkSlotFeedback.Text.Contains("核验通过")) { slotOk = slotOk + 1; }
            SciZhongkao.AnswerQuiz(phyQuiz[i]);
            if (SciZkQuizFeedback.Text.Contains("变式通关")) { quizOk = quizOk + 1; }
            TxtSciZkNote.Text = "物理压轴复盘 " + i;
            SciZhongkao.SaveNote();
            if (SciZkNoteStatus.Text.Contains("已保存")) { noteOk = noteOk + 1; }
            i = i + 1;
        }
        G8B.Store.CapstoneEvidence[0] = "PHY_ZK_OK=" + slotOk + "/" + quizOk + "/" + noteOk;
        SciZhongkao.OpenPhysicsZhongkao(3);
        SciZhongkao.SelectStage(1);
"""
        ppm_phy = Path(root) / "phy_zk_p04.ppm"
        render_case(app, code, source, startup, phy_exercise, ppm_phy, {"ENJOYCLASS_STUDY_FILE_G8B": str(phy_save)})
        assert ppm_phy.stat().st_size > 100000
        phy_saved = phy_save.read_text(encoding="utf-8")
        assert "PHY_ZK_OK=8/8/8" in phy_saved, f"Physics Zhongkao verification failed: {phy_saved[:240]}"

        # 2. Exercise ALL 8 Chemistry Zhongkao models (ZK-C01..ZK-C08) + related lab jump
        chem_save = Path(root) / "chem_zk_check.txt"
        chem_exercise = """
        string[] chemSlots = new string[8];
        chemSlots[0] = "4"; chemSlots[1] = "a"; chemSlots[2] = "Fe2O3"; chemSlots[3] = "3";
        chemSlots[4] = "105"; chemSlots[5] = "CaCl2"; chemSlots[6] = "7"; chemSlots[7] = "80%";
        int[] chemQuiz = new int[8];
        chemQuiz[0] = 2; chemQuiz[1] = 1; chemQuiz[2] = 1; chemQuiz[3] = 1;
        chemQuiz[4] = 1; chemQuiz[5] = 1; chemQuiz[6] = 1; chemQuiz[7] = 1;

        int slotOk = 0;
        int quizOk = 0;
        int noteOk = 0;
        int j = 0;
        while (j < 8)
        {
            SciZhongkao.OpenChemZhongkao(j);
            SciZhongkao.SelectStage(0);
            SciZhongkao.SelectStage(1);
            SciZhongkao.SelectStage(2);
            SciZhongkao.SelectStage(3);
            TxtSciZkSlotAnswer.Text = chemSlots[j];
            SciZhongkao.VerifySlot();
            if (SciZkSlotFeedback.Text.Contains("核验通过")) { slotOk = slotOk + 1; }
            SciZhongkao.AnswerQuiz(chemQuiz[j]);
            if (SciZkQuizFeedback.Text.Contains("变式通关")) { quizOk = quizOk + 1; }
            TxtSciZkNote.Text = "化学压轴复盘 " + j;
            SciZhongkao.SaveNote();
            if (SciZkNoteStatus.Text.Contains("已保存")) { noteOk = noteOk + 1; }
            j = j + 1;
        }
        G8B.Store.CapstoneEvidence[0] = "CHEM_ZK_OK=" + slotOk + "/" + quizOk + "/" + noteOk;
        // Verify related lab jump works cleanly for both subjects, then render ZK-C07
        SciZhongkao.OpenPhysicsZhongkao(0);
        SciZhongkao.OpenRelatedLab();
        SciZhongkao.OpenChemZhongkao(6);
        SciZhongkao.OpenRelatedLab();
        SciZhongkao.OpenChemZhongkao(6);
        SciZhongkao.SelectStage(2);
"""
        ppm_chem = Path(root) / "chem_zk_c07.ppm"
        render_case(app, code, source, startup, chem_exercise, ppm_chem, {"ENJOYCLASS_STUDY_FILE_G8B": str(chem_save)})
        assert ppm_chem.stat().st_size > 100000
        chem_saved = chem_save.read_text(encoding="utf-8")
        assert "CHEM_ZK_OK=8/8/8" in chem_saved, f"Chemistry Zhongkao verification failed: {chem_saved[:240]}"

    print(f"PASS: Physics (ZK-P01..P08) & Chemistry (ZK-C01..C08) Zhongkao capstones verified (max .rsb = {max_rsb_mb:.2f} MB < 6.5 MB)")


if __name__ == "__main__":
    main()
