module Aero.Chemistry.Kit;

// Independent persistent progress & evidence store for Grade-9 Spring Chemistry (13 lessons, 6 capstones).
// Uses format header `enjoyclass-chem-g9b-v1`, isolated from Physics G8A/G8B and Chemistry G9A.
public class ChemSpringStudyStateStore
{
    public int Section { get; set; } = 0;       // 0..12
    public int ChapterStart { get; set; } = 0;  // 0, 3, 6, 9
    public int CapstoneIndex { get; set; } = 0; // 0..5
    public ChemSpringLesson CurrentLesson { get; set; }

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

    public ChemSpringStudyStateStore()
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
        while (i < 13)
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
        while (j < 6)
        {
            CapstoneEvidence.Push("");
            j = j + 1;
        }
        CurrentLesson = ChemSpringLesson.At(0);
    }

    public void MarkDirty() { Dirty = true; }

    // 4 mandatory hard-gate sections: 6.2(1), 7.3(5), 8.2(7), 8.3(8)
    public bool RequiresEvidence()
    {
        return Section == 1 || Section == 5 || Section == 7 || Section == 8;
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
        if (Section == 1) { return "在 6.2 金属优先置换台先预测，再记录 0.05 mol 与 0.20 mol 铁粉的滤渣与滤液变化。"; }
        if (Section == 5) { return "在 7.3 溶解度曲线台先预测，再记录 KNO3 60℃→20℃ 析晶与 Ca(OH)2 曲线对照。"; }
        if (Section == 7) { return "在 8.2 酸碱滴定台先预测，再记录 V=20 mL 中和点 pH/温度峰与过量盐酸区段证据。"; }
        return "在 8.3 复分解除杂台先预测，再对比有效复分解/不反应对及除杂三红线质检结果。";
    }

    public int PassedCount()
    {
        int n = 0;
        int i = 0;
        while (i < 13)
        {
            if (Phase[i] == 3) { n = n + 1; }
            i = i + 1;
        }
        return n;
    }

    public int ChapterSectionCount(int chapter)
    {
        return chapter == 9 ? 4 : 3;
    }

    public int ChapterStartFor(int sec)
    {
        if (sec < 3) { return 0; }
        if (sec < 6) { return 3; }
        if (sec < 9) { return 6; }
        return 9;
    }

    public void SelectSection(int sec)
    {
        if (sec < 0) { sec = 0; }
        if (sec > 12) { sec = 12; }
        Section = sec;
        ChapterStart = ChapterStartFor(sec);
        CurrentLesson = ChemSpringLesson.At(sec);
    }

    private string SanitizeField(string s)
    {
        if (s == null) { return ""; }
        return s.Replace("\t", " ").Replace("\r", " ").Replace("\n", " ");
    }

    public string ExportText()
    {
        string outStr = "enjoyclass-chem-g9b-v1\t" + Section + "\t" + CapstoneIndex;
        int i = 0;
        while (i < 13)
        {
            outStr = outStr + "\nL\t" + i + "\t" + Phase[i] + "\t" + Observed[i] + "\t" + Misses[i]
                + "\t" + Predictions[i] + "\t" + SanitizeField(RecordA[i]) + "\t" + SanitizeField(RecordB[i])
                + "\t" + SanitizeField(Reason[i]) + "\t" + LabDone[i];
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
        if (header.Length < 3 || header[0] != "enjoyclass-chem-g9b-v1") { return false; }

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
                    if (idx >= 0 && idx < 13)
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
