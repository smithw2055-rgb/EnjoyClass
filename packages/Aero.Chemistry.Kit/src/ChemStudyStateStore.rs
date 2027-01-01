module Aero.Chemistry.Kit;

// Independent persistent progress & evidence store for Grade-9 Fall Chemistry (16 lessons, 9 capstones).
// Uses format header `enjoyclass-chem-g9a-v1`, fully isolated from Physics G8A/G8B saves.
public class ChemStudyStateStore
{
    public int Section { get; set; } = 0;       // 0..15
    public int ChapterStart { get; set; } = 0;  // 0, 3, 7, 10, 13
    public int CapstoneIndex { get; set; } = 0; // 0..8
    public ChemFallLesson CurrentLesson { get; set; }

    public int[] Observed { get; private set; }
    public int[] Phase { get; private set; }
    public int[] LastCase { get; private set; }
    public int[] Misses { get; private set; }
    public int[] LabDone { get; private set; }
    public int[] Predictions { get; private set; }
    public string[] RecordA { get; private set; }
    public string[] RecordB { get; private set; }
    public string[] Reason { get; private set; }
    public string[] CapstoneEvidence { get; private set; }
    public bool Dirty { get; set; } = false;

    public ChemStudyStateStore()
    {
        Observed = new int[0];
        Phase = new int[0];
        LastCase = new int[0];
        Misses = new int[0];
        LabDone = new int[0];
        Predictions = new int[0];
        RecordA = new string[0];
        RecordB = new string[0];
        Reason = new string[0];
        CapstoneEvidence = new string[0];
        int i = 0;
        while (i < 16)
        {
            Observed.Push(0);
            Phase.Push(0);
            LastCase.Push(0);
            Misses.Push(0);
            Predictions.Push(0);
            LabDone.Push(0);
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
        CurrentLesson = ChemFallLesson.At(0);
    }

    public void MarkDirty() { Dirty = true; }

    // 5 mandatory hard-gate sections: 2.1(3), 2.3(5), 2.4(6), 4.2(11), 5.2(14)
    public bool RequiresEvidence()
    {
        return Section == 3 || Section == 5 || Section == 6 || Section == 11 || Section == 14;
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
        if (Section == 3) { return "在 2.1 测氧实验台先预测，再分别记录“红磷足量标准组”与“误差对照（木炭/漏气/不足）”的压强与水位。"; }
        if (Section == 5) { return "在 2.3 制氧实验台先预测，再分别记录“有/无 MnO2 终产量”与“KMnO4 停机顺序压强变化”。"; }
        if (Section == 6) { return "在 2.4 电解水实验台先预测，再记录“阴极/阳极气体体积比 2:1”与“木条验气结果”。"; }
        if (Section == 11) { return "在 4.2 质量守恒台先预测，再分别记录“敞口烧杯”与“密闭刚性瓶”天平示数及微观原子账本。"; }
        return "在 5.2 制 CO2 台先预测，再分别记录“稀盐酸平稳产气”与“稀硫酸钝化/液封检查”两组证据。";
    }

    public int PassedCount()
    {
        int n = 0;
        int i = 0;
        while (i < 16)
        {
            if (Phase[i] == 3) { n = n + 1; }
            i = i + 1;
        }
        return n;
    }

    public int ChapterPassedCount(int chapter)
    {
        int start = chapter == 1 ? 0 : (chapter == 2 ? 3 : (chapter == 3 ? 7 : (chapter == 4 ? 10 : 13)));
        int count = chapter == 2 ? 4 : 3;
        int n = 0;
        int i = 0;
        while (i < count)
        {
            if (Phase[start + i] == 3) { n = n + 1; }
            i = i + 1;
        }
        return n;
    }

    public int ChapterSectionCount(int chapter)
    {
        return chapter == 2 ? 4 : 3;
    }

    public int ChapterStartFor(int sec)
    {
        if (sec < 3) { return 0; }
        if (sec < 7) { return 3; }
        if (sec < 10) { return 7; }
        if (sec < 13) { return 10; }
        return 13;
    }

    public void SelectSection(int sec)
    {
        if (sec < 0) { sec = 0; }
        if (sec > 15) { sec = 15; }
        Section = sec;
        ChapterStart = ChapterStartFor(sec);
        CurrentLesson = ChemFallLesson.At(sec);
    }

    public void ResetSection(int sec)
    {
        if (sec < 0 || sec >= 16) { return; }
        Observed[sec] = 0;
        Phase[sec] = 0;
        LastCase[sec] = 0;
        Misses[sec] = 0;
        LabDone[sec] = 0;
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
        string outStr = "enjoyclass-chem-g9a-v1\t" + Section + "\t" + CapstoneIndex;
        int i = 0;
        while (i < 16)
        {
            outStr = outStr + "\nL\t" + i + "\t" + Phase[i] + "\t" + Observed[i] + "\t" + Misses[i]
                + "\t" + Predictions[i] + "\t" + SanitizeField(RecordA[i]) + "\t" + SanitizeField(RecordB[i])
                + "\t" + SanitizeField(Reason[i]) + "\t" + LabDone[i];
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
        if (header.Length < 3 || header[0] != "enjoyclass-chem-g9a-v1") { return false; }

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
                    if (idx >= 0 && idx < 16)
                    {
                        Phase[idx] = ParseInt(cols[2], 0);
                        Observed[idx] = ParseInt(cols[3], 0);
                        Misses[idx] = ParseInt(cols[4], 0);
                        Predictions[idx] = ParseInt(cols[5], 0);
                        RecordA[idx] = cols[6];
                        RecordB[idx] = cols[7];
                        Reason[idx] = cols[8];
                        LabDone[idx] = cols.Length > 9 && cols[9] == "1" ? 1 : 0;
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
