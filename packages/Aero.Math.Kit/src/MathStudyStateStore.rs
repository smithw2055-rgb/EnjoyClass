module Aero.Math.Kit;

// Independent persistent progress & evidence store for Grade-8 Fall Math (19 sync lessons, 9 capstone models).
// Uses format header `enjoyclass-math-g8a-v1`, fully isolated from Physics and Chemistry saves.
public class MathStudyStateStore
{
    public int Section { get; set; } = 0;       // 0..18
    public int ChapterStart { get; set; } = 0;  // 0, 5, 9, 12, 14
    public int CapstoneIndex { get; set; } = 0; // 0..8
    public MathFallLesson CurrentLesson { get; set; }

    public int[] Observed { get; private set; }
    public int[] Phase { get; private set; }
    public int[] LastCase { get; private set; }
    public int[] Misses { get; private set; }
    public int[] Predictions { get; private set; }
    public string[] RecordA { get; private set; }
    public string[] RecordB { get; private set; }
    public string[] Reason { get; private set; }
    public string[] CapstoneEvidence { get; private set; }
    public bool Dirty { get; set; } = false;

    public MathStudyStateStore()
    {
        Observed = new int[0];
        Phase = new int[0];
        LastCase = new int[0];
        Misses = new int[0];
        Predictions = new int[0];
        RecordA = new string[0];
        RecordB = new string[0];
        Reason = new string[0];
        CapstoneEvidence = new string[0];
        int i = 0;
        while (i < 19)
        {
            Observed.Push(0);
            Phase.Push(0);
            LastCase.Push(0);
            Misses.Push(0);
            Predictions.Push(0);
            RecordA.Push("");
            RecordB.Push("");
            Reason.Push("");
            i = i + 1;
        }
        int j = 0;
        while (j < 9)
        {
            CapstoneEvidence.Push("");
            j = j + 1;
        }
        CurrentLesson = MathFallLesson.At(0);
    }

    public void MarkDirty() { Dirty = true; }

    // 5 mandatory hard-gate sections: 1.3(2), 1.5(4), 2.1(5), 3.1(9), 5.5(18)
    public bool RequiresEvidence()
    {
        return Section == 2 || Section == 4 || Section == 5 || Section == 9 || Section == 18;
    }

    public bool HasLessonEvidence()
    {
        return !RequiresEvidence() || (Predictions[Section] != 0 && RecordA[Section] != "" && RecordB[Section] != "");
    }

    public bool HasLessonExplanation()
    {
        return !RequiresEvidence() || Reason[Section] != "";
    }

    public string EvidenceInstructions()
    {
        if (Section == 2) { return "1.3 ★ 硬门禁：先锁存直觉预判，再用圆规摆臂取证 SSA 双解反例并核对 HL 直角前提。"; }
        if (Section == 4) { return "1.5 ★ 硬门禁：先锁存直觉预判，再分别切换 3 为腰（断裂废解）与 7 为腰（合法周长 17）取证。"; }
        if (Section == 5) { return "2.1 ★ 硬门禁：先锁存直觉预判，再走完 √16→4→±2 双层拆盒取证与相反数平方还原链。"; }
        if (Section == 9) { return "3.1 ★ 硬门禁：先锁存直觉预判，再对比 4 作直角边（斜边 5）与 4 作斜边（直角边 √7）双构型。"; }
        return "5.5 ★ 硬门禁：先锁存直觉预判，再拖动竖直扫描尺在交点 P(-1,2) 左右两侧取证并锁定 x 轴解集。";
    }

    public int PassedCount()
    {
        int n = 0;
        int i = 0;
        while (i < 19)
        {
            if (Phase[i] == 3) { n = n + 1; }
            i = i + 1;
        }
        return n;
    }

    public int ChapterStartFor(int sec)
    {
        if (sec < 5) { return 0; }
        if (sec < 9) { return 5; }
        if (sec < 12) { return 9; }
        if (sec < 14) { return 12; }
        return 14;
    }

    public int ChapterSectionCount(int chapter)
    {
        if (chapter == 1) { return 5; }
        if (chapter == 2) { return 4; }
        if (chapter == 3) { return 3; }
        if (chapter == 4) { return 2; }
        return 5;
    }

    public int ChapterPassedCount(int chapter)
    {
        int start = chapter == 1 ? 0 : (chapter == 2 ? 5 : (chapter == 3 ? 9 : (chapter == 4 ? 12 : 14)));
        int count = ChapterSectionCount(chapter);
        int n = 0;
        int i = 0;
        while (i < count)
        {
            if (Phase[start + i] == 3) { n = n + 1; }
            i = i + 1;
        }
        return n;
    }

    public void SelectSection(int sec)
    {
        if (sec < 0) { sec = 0; }
        if (sec > 18) { sec = 18; }
        Section = sec;
        ChapterStart = ChapterStartFor(sec);
        CurrentLesson = MathFallLesson.At(sec);
    }

    public void ResetSection(int sec)
    {
        if (sec < 0 || sec >= 19) { return; }
        Observed[sec] = 0;
        Phase[sec] = 0;
        LastCase[sec] = 0;
        Misses[sec] = 0;
        Predictions[sec] = 0;
        RecordA[sec] = "";
        RecordB[sec] = "";
        Reason[sec] = "";
        Dirty = true;
    }

    private string SanitizeField(string s)
    {
        if (s == null) { return ""; }
        return s.Replace("\t", " ").Replace("\r", " ").Replace("\n", " ");
    }

    public string ExportText()
    {
        string outStr = "enjoyclass-math-g8a-v1\t" + Section + "\t" + CapstoneIndex;
        int i = 0;
        while (i < 19)
        {
            outStr = outStr + "\nL\t" + i + "\t" + Phase[i] + "\t" + Observed[i] + "\t" + Misses[i]
                + "\t" + Predictions[i] + "\t" + SanitizeField(RecordA[i]) + "\t" + SanitizeField(RecordB[i])
                + "\t" + SanitizeField(Reason[i]);
            i = i + 1;
        }
        int j = 0;
        while (j < 9)
        {
            outStr = outStr + "\nC\t" + j + "\t" + SanitizeField(CapstoneEvidence[j]);
            j = j + 1;
        }
        return outStr;
    }

    public bool ImportText(string text)
    {
        if (text == null || text == "") { return false; }
        string[] lines = text.Split("\n");
        if (lines.Length < 2) { return false; }
        string[] header = lines[0].Split("\t");
        if (header.Length < 3 || header[0] != "enjoyclass-math-g8a-v1") { return false; }

        int li = 1;
        while (li < lines.Length)
        {
            string line = lines[li];
            if (line != null && line != "")
            {
                string[] cols = line.Split("\t");
                if (cols.Length >= 9 && cols[0] == "L")
                {
                    int idx = ParseInt(cols[1], -1);
                    if (idx >= 0 && idx < 19)
                    {
                        Phase[idx] = ParseInt(cols[2], 0);
                        Observed[idx] = ParseInt(cols[3], 0);
                        Misses[idx] = ParseInt(cols[4], 0);
                        Predictions[idx] = ParseInt(cols[5], 0);
                        RecordA[idx] = cols[6];
                        RecordB[idx] = cols[7];
                        Reason[idx] = cols[8];
                    }
                }
                else if (cols.Length >= 3 && cols[0] == "C")
                {
                    int cidx = ParseInt(cols[1], -1);
                    if (cidx >= 0 && cidx < 9)
                    {
                        CapstoneEvidence[cidx] = cols[2];
                    }
                }
            }
            li = li + 1;
        }
        SelectSection(ParseInt(header[1], 0));
        CapstoneIndex = ParseInt(header[2], 0);
        if (CapstoneIndex < 0 || CapstoneIndex >= 9) { CapstoneIndex = 0; }
        Dirty = false;
        return true;
    }

    private int ParseInt(string s, int fallback)
    {
        if (s == null || s.Length == 0 || s.Length > 5) { return fallback; }
        string digits = "0123456789";
        int val = 0;
        int i = 0;
        while (i < s.Length)
        {
            int d = digits.IndexOf(s.Substring(i, 1));
            if (d < 0) { return fallback; }
            val = val * 10 + d;
            i = i + 1;
        }
        return val;
    }
}
