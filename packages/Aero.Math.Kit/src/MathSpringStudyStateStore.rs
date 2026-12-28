module Aero.Math.Kit;

// Independent persistent progress & evidence store for Grade-8 Spring Math (23 sync lessons, 6 capstone models).
// Uses format header `enjoyclass-math-g8b-v1`, fully isolated from G8A Math and Physics/Chemistry saves.
public class MathSpringStudyStateStore
{
    public int Section { get; set; } = 0;       // 0..22
    public int ChapterStart { get; set; } = 0;  // 0(Ch6), 4(Ch7), 7(Ch8), 12(Ch9), 17(Ch10), 20(Ch11)
    public int CapstoneIndex { get; set; } = 0; // 0..5
    public MathSpringLesson CurrentLesson { get; set; }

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

    public MathSpringStudyStateStore()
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
        while (i < 23)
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
        while (j < 6)
        {
            CapstoneEvidence.Push("");
            j = j + 1;
        }
        CurrentLesson = MathSpringLesson.At(0);
    }

    public void MarkDirty() { Dirty = true; }

    // 4 mandatory G8B hard-gate sections: 8.4(10), 9.5(16), 10.2(18), 11.1(20)
    public bool RequiresEvidence()
    {
        return Section == 10 || Section == 16 || Section == 18 || Section == 20;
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
        if (Section == 10) { return "8.4 ★ 硬门禁：先锁存直觉预判，再观察普通筝形/等腰梯形双反例确认“先证平行四边形”前提。"; }
        if (Section == 16) { return "9.5 ★ 硬门禁：先锁存直觉预判，再观察增根 ÷0 警报与含参无解双分支（整式无解 ∪ 增根）。"; }
        if (Section == 18) { return "10.2 ★ 硬门禁：先锁存直觉预判，再观察跨象限鸿沟与含 y 轴 x=0 的四区间不等式分界。"; }
        return "11.1 ★ 硬门禁：先锁存直觉预判，再开启隐含符号探测器确认 a<0 时移入根号必留外侧负号 -√(-a)。";
    }

    public int PassedCount()
    {
        int n = 0;
        int i = 0;
        while (i < 23)
        {
            if (Phase[i] == 3) { n = n + 1; }
            i = i + 1;
        }
        return n;
    }

    public int ChapterStartFor(int sec)
    {
        if (sec < 4) { return 0; }
        if (sec < 7) { return 4; }
        if (sec < 12) { return 7; }
        if (sec < 17) { return 12; }
        if (sec < 20) { return 17; }
        return 20;
    }

    public int ChapterSectionCount(int chapter)
    {
        if (chapter == 6) { return 4; }
        if (chapter == 7) { return 3; }
        if (chapter == 8) { return 5; }
        if (chapter == 9) { return 5; }
        if (chapter == 10) { return 3; }
        return 3;
    }

    public void SelectSection(int sec)
    {
        if (sec < 0) { sec = 0; }
        if (sec > 22) { sec = 22; }
        Section = sec;
        ChapterStart = ChapterStartFor(sec);
        CurrentLesson = MathSpringLesson.At(sec);
    }

    private string SanitizeField(string s)
    {
        if (s == null) { return ""; }
        return s.Replace("\t", " ").Replace("\r", " ").Replace("\n", " ");
    }

    public string ExportText()
    {
        string outStr = "enjoyclass-math-g8b-v1\t" + Section + "\t" + CapstoneIndex;
        int i = 0;
        while (i < 23)
        {
            outStr = outStr + "\nL\t" + i + "\t" + Phase[i] + "\t" + Observed[i] + "\t" + Misses[i]
                + "\t" + Predictions[i] + "\t" + SanitizeField(RecordA[i]) + "\t" + SanitizeField(RecordB[i])
                + "\t" + SanitizeField(Reason[i]);
            i = i + 1;
        }
        int j = 0;
        while (j < 6)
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
        if (header.Length < 3 || header[0] != "enjoyclass-math-g8b-v1") { return false; }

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
                    if (idx >= 0 && idx < 23)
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
                    if (cidx >= 0 && cidx < 6)
                    {
                        CapstoneEvidence[cidx] = cols[2];
                    }
                }
            }
            li = li + 1;
        }
        SelectSection(ParseInt(header[1], 0));
        CapstoneIndex = ParseInt(header[2], 0);
        if (CapstoneIndex < 0 || CapstoneIndex >= 6) { CapstoneIndex = 0; }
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
