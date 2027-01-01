module Aero.Physics.Kit;

// Persistent progress & evidence store for the 22 Grade-8 Fall lessons and 9 capstones.
// Owns the `enjoyclass-g8a-v1` atomic serialization format used by StudyPersistence.
// Schema v2.0 backward-compatible extension: optional trailing `B\t...` (G8A book states)
// and `W\t...` (4-state wrong/variant notebook entries) rows.
public class WrongVariantEntry
{
    public string ItemId { get; set; } = "";
    public string PatternId { get; set; } = "";
    public string ConceptId { get; set; } = "";
    public string MisconceptionTag { get; set; } = "";
    public string LabLink { get; set; } = ""; // packed "term:chapterId:subMode"
    public string WrongChoice { get; set; } = "";
    public int State { get; set; } = 0; // 0=待补学, 1=已回实验/反例, 2=待同源变式复测, 3=已攻克
    public int Attempts { get; set; } = 1;

    public string StateLabelCn()
    {
        if (State == 1) { return "已回实验"; }
        if (State == 2) { return "待变式复测"; }
        if (State == 3) { return "已攻克"; }
        return "待补学";
    }

    public int LabTerm()
    {
        string[] p = LabLink.Split(":");
        if (p.Length >= 1) { return StudyStateStore.ParseBoundedInt(p[0], 2, 0); }
        return 0;
    }

    public int LabChapter()
    {
        string[] p = LabLink.Split(":");
        if (p.Length >= 2) { return StudyStateStore.ParseBoundedInt(p[1], 10, 1); }
        return 1;
    }

    public int LabSubMode()
    {
        string[] p = LabLink.Split(":");
        if (p.Length >= 3) { return StudyStateStore.ParseBoundedInt(p[2], 9, 0); }
        return 0;
    }
}

public class StudyStateStore
{
    public int Section { get; set; } = 0;
    public int ChapterStart { get; set; } = 0;
    public int CapstoneIndex { get; set; } = 0;
    public FallLesson CurrentLesson { get; set; }

    public int[] Observed { get; private set; }
    public int[] Phase { get; private set; }
    public int[] LastCase { get; private set; }
    public int[] Misses { get; private set; }
    public int[] Predictions { get; private set; }
    public string[] RecordA { get; private set; }
    public string[] RecordB { get; private set; }
    public string[] PairKey { get; private set; }
    public string[] Reason { get; private set; }
    public string[] CapstoneEvidence { get; private set; }

    public WrongVariantEntry[] WrongItems { get; private set; }
    public string[] SavedBookTags { get; private set; }
    public string[] SavedBookStates { get; private set; }
    public int[] SavedBookTriggers { get; private set; }
    public int[] SavedBookRelapses { get; private set; }

    public bool Dirty { get; set; } = false;
    public string Serialized { get; set; } = "";

    public StudyStateStore()
    {
        Observed = new int[0];
        Phase = new int[0];
        LastCase = new int[0];
        Misses = new int[0];
        Predictions = new int[0];
        RecordA = new string[0];
        RecordB = new string[0];
        PairKey = new string[0];
        Reason = new string[0];
        CapstoneEvidence = new string[0];

        int i = 0;
        while (i < 22)
        {
            Observed.Push(0);
            Phase.Push(0);
            LastCase.Push(0);
            Misses.Push(0);
            Predictions.Push(0);
            RecordA.Push("");
            RecordB.Push("");
            PairKey.Push("");
            Reason.Push("");
            i = i + 1;
        }
        int j = 0;
        while (j < 9)
        {
            CapstoneEvidence.Push("");
            j = j + 1;
        }
        WrongItems = new WrongVariantEntry[0];
        SavedBookTags = new string[0];
        SavedBookStates = new string[0];
        SavedBookTriggers = new int[0];
        SavedBookRelapses = new int[0];
    }

    public WrongVariantEntry FindWrongItem(string itemId)
    {
        int i = 0;
        while (i < WrongItems.Length)
        {
            if (WrongItems[i].ItemId == itemId) { return WrongItems[i]; }
            i = i + 1;
        }
        return null;
    }

    public WrongVariantEntry UpsertWrongItem(
        string itemId, string patternId, string conceptId, string tag,
        string labLink, string wrongChoice, int state, bool bumpAttempt)
    {
        if (itemId == null || itemId == "") { return null; }
        WrongVariantEntry existing = FindWrongItem(itemId);
        if (existing != null)
        {
            if (patternId != "") { existing.PatternId = patternId; }
            if (conceptId != "") { existing.ConceptId = conceptId; }
            if (tag != "") { existing.MisconceptionTag = tag; }
            if (labLink != "") { existing.LabLink = labLink; }
            if (wrongChoice != "") { existing.WrongChoice = wrongChoice; }
            existing.State = state;
            if (bumpAttempt) { existing.Attempts = existing.Attempts + 1; }
            MarkDirty();
            return existing;
        }
        if (WrongItems.Length >= 200) { return null; }
        WrongVariantEntry e = new WrongVariantEntry();
        e.ItemId = itemId;
        e.PatternId = patternId != null ? patternId : "";
        e.ConceptId = conceptId != null ? conceptId : "";
        e.MisconceptionTag = tag != null ? tag : "";
        e.LabLink = labLink != null ? labLink : "0:1:0";
        e.WrongChoice = wrongChoice != null ? wrongChoice : "";
        e.State = state;
        e.Attempts = 1;
        WrongItems.Push(e);
        MarkDirty();
        return e;
    }

    public int WrongCountByState(int state)
    {
        int c = 0;
        int i = 0;
        while (i < WrongItems.Length)
        {
            if (WrongItems[i].State == state) { c = c + 1; }
            i = i + 1;
        }
        return c;
    }

    public void SaveBookState(string tagId, string state, int triggers, int relapses)
    {
        if (tagId == null || tagId == "") { return; }
        int i = 0;
        while (i < SavedBookTags.Length)
        {
            if (SavedBookTags[i] == tagId)
            {
                SavedBookStates[i] = state;
                SavedBookTriggers[i] = triggers;
                SavedBookRelapses[i] = relapses;
                MarkDirty();
                return;
            }
            i = i + 1;
        }
        SavedBookTags.Push(tagId);
        SavedBookStates.Push(state);
        SavedBookTriggers.Push(triggers);
        SavedBookRelapses.Push(relapses);
        MarkDirty();
    }

    public void MarkDirty() { Dirty = true; }

    public static int ParseBoundedInt(string s, int max, int fallback)
    {
        if (s.Length == 0 || s.Length > 3) { return fallback; }
        string digits = "0123456789";
        int value = 0;
        int p = 0;
        while (p < s.Length)
        {
            int d = digits.IndexOf(s.Substring(p, 1));
            if (d < 0) { return fallback; }
            value = value * 10 + d;
            p = p + 1;
        }
        return value <= max ? value : fallback;
    }

    public static string EncodeField(string value)
    {
        return "_" + value.Replace("%", "%p").Replace("\t", "%t").Replace("\n", "%n").Replace("\r", "%r");
    }

    public static string DecodeField(string field)
    {
        return field.Length <= 1 ? "" : field.Substring(1).Replace("%t", "\t").Replace("%n", "\n").Replace("%r", "\r").Replace("%p", "%");
    }

    public string ExportState()
    {
        if (!Dirty) { return Serialized; }
        string state = "enjoyclass-g8a-v1\t" + Section;
        int i = 0;
        while (i < 22)
        {
            state = state + "\n" + Phase[i] + "\t" + Observed[i] + "\t" + LastCase[i] +
                "\t" + (Misses[i] > 999 ? 999 : Misses[i]) + "\t" + Predictions[i] +
                "\t" + EncodeField(RecordA[i]) + "\t" + EncodeField(RecordB[i]) + "\t" + EncodeField(PairKey[i]) + "\t" + EncodeField(Reason[i]);
            i = i + 1;
        }
        int j = 0;
        while (j < 9) { state = state + "\n" + EncodeField(CapstoneEvidence[j]); j = j + 1; }
        int b = 0;
        while (b < SavedBookTags.Length)
        {
            state = state + "\nB\t" + EncodeField(SavedBookTags[b]) + "\t" + EncodeField(SavedBookStates[b])
                + "\t" + (SavedBookTriggers[b] > 999 ? 999 : SavedBookTriggers[b])
                + "\t" + (SavedBookRelapses[b] > 999 ? 999 : SavedBookRelapses[b]);
            b = b + 1;
        }
        int w = 0;
        while (w < WrongItems.Length)
        {
            WrongVariantEntry e = WrongItems[w];
            state = state + "\nW\t" + EncodeField(e.ItemId) + "\t" + EncodeField(e.PatternId)
                + "\t" + EncodeField(e.ConceptId) + "\t" + EncodeField(e.MisconceptionTag)
                + "\t" + EncodeField(e.LabLink) + "\t" + EncodeField(e.WrongChoice)
                + "\t" + e.State + "\t" + (e.Attempts > 999 ? 999 : e.Attempts);
            w = w + 1;
        }
        Serialized = state;
        Dirty = false;
        return state;
    }

    public bool ImportState(string state)
    {
        if (state == null || state == "" || state.Length > 196608) { return false; }
        var rows = state.Split("\n");
        if (rows.Length != 23 && rows.Length < 32) { return false; }
        var header = rows[0].Split("\t");
        if (header.Length != 2 || header[0] != "enjoyclass-g8a-v1") { return false; }
        int i = 0;
        while (i < 22)
        {
            var row = rows[i + 1].Split("\t");
            if ((row.Length >= 7 && row.Length <= 9) && row[5].Length > 0 && row[6].Length > 0 &&
                row[5].Substring(0, 1) == "_" && row[6].Substring(0, 1) == "_")
            {
                Phase[i] = ParseBoundedInt(row[0], 3, 0);
                Observed[i] = ParseBoundedInt(row[1], 7, 0);
                LastCase[i] = ParseBoundedInt(row[2], 2, 0);
                Misses[i] = ParseBoundedInt(row[3], 999, 0);
                Predictions[i] = ParseBoundedInt(row[4], 2, 0);
                RecordA[i] = DecodeField(row[5]);
                RecordB[i] = DecodeField(row[6]);
                if (row.Length >= 8) { PairKey[i] = DecodeField(row[7]); }
                if (row.Length == 9) { Reason[i] = DecodeField(row[8]); }
                if ((Phase[i] > 1 && Observed[i] != 7) ||
                    ((i == 6 || i == 14 || i == 18) && Phase[i] > 1 &&
                    (Predictions[i] == 0 || RecordA[i] == "" || (i != 14 && RecordB[i] == "") || Reason[i] == "")))
                {
                    Phase[i] = 0;
                }
            }
            i = i + 1;
        }
        if (rows.Length >= 32)
        {
            int j = 0;
            while (j < 9)
            {
                string item = rows[23 + j];
                if (item.Length > 1 && item.Length <= 1601 && item.Substring(0, 1) == "_")
                {
                    CapstoneEvidence[j] = DecodeField(item);
                }
                j = j + 1;
            }
        }
        WrongItems = new WrongVariantEntry[0];
        SavedBookTags = new string[0];
        SavedBookStates = new string[0];
        SavedBookTriggers = new int[0];
        SavedBookRelapses = new int[0];
        int r = 32;
        while (r < rows.Length)
        {
            string line = rows[r];
            if (line.Length > 2)
            {
                string[] cols = line.Split("\t");
                if (cols.Length == 5 && cols[0] == "B")
                {
                    SavedBookTags.Push(DecodeField(cols[1]));
                    SavedBookStates.Push(DecodeField(cols[2]));
                    SavedBookTriggers.Push(ParseBoundedInt(cols[3], 999, 0));
                    SavedBookRelapses.Push(ParseBoundedInt(cols[4], 999, 0));
                }
                else if (cols.Length == 9 && cols[0] == "W" && WrongItems.Length < 200)
                {
                    WrongVariantEntry we = new WrongVariantEntry();
                    we.ItemId = DecodeField(cols[1]);
                    we.PatternId = DecodeField(cols[2]);
                    we.ConceptId = DecodeField(cols[3]);
                    we.MisconceptionTag = DecodeField(cols[4]);
                    we.LabLink = DecodeField(cols[5]);
                    we.WrongChoice = DecodeField(cols[6]);
                    we.State = ParseBoundedInt(cols[7], 3, 0);
                    we.Attempts = ParseBoundedInt(cols[8], 999, 1);
                    if (we.ItemId != "") { WrongItems.Push(we); }
                }
            }
            r = r + 1;
        }
        Section = ParseBoundedInt(header[1], 21, 0);
        Serialized = state;
        Dirty = false;
        return true;
    }

    public int PassedCount()
    {
        int count = 0;
        int i = 0;
        while (i < 22)
        {
            if (Phase[i] == 3) { count = count + 1; }
            i = i + 1;
        }
        return count;
    }

    public bool RequiresEvidence()
    {
        return Section == 6 || Section == 14 || Section == 18;
    }

    public bool HasLessonEvidence()
    {
        return !RequiresEvidence() || (Predictions[Section] != 0 && RecordA[Section] != "" &&
            (Section == 14 || RecordB[Section] != ""));
    }

    public bool HasLessonExplanation()
    {
        return !RequiresEvidence() || Reason[Section] != "";
    }

    public string EvidenceInstructions()
    {
        if (Section == 6) { return "记录两组：替代物与像重合；再把光屏放到对称位置，检验能否承接像。"; }
        if (Section == 14) { return "记录两盘在同一时刻的读数。两盘只能有一个条件不同。"; }
        return "各记录一组：测 1 个周期；再测多个周期，取每周期的平均时间。";
    }

    public string ReasonPrompt()
    {
        if (Section == 6) { return "替代物重合说明什么？为什么光屏仍无像？"; }
        if (Section == 14) { return "两盘只改了什么？质量差支持什么结论？"; }
        return "相同反应差下，测一次和测十次所得的单周期偏差有何不同？";
    }

    public string SectionDisplayTitle(int offset)
    {
        int i = ChapterStart + offset;
        if (i >= 22 || (offset == 4 && (ChapterStart == 0 || ChapterStart == 4))) { return ""; }
        string mark = i == Section ? "> " : (Phase[i] == 3 ? "已过 " : "");
        return mark + FallLesson.At(i).Title;
    }

    public int LessonLabId()
    {
        if (Section == 6) { return 106; }
        if (Section == 14) { return 114; }
        if (Section == 15) { return 115; }
        return CurrentLesson.Lab;
    }

    public void ResetSection(int index)
    {
        Phase[index] = 0;
        Observed[index] = 0;
        Misses[index] = 0;
        LastCase[index] = 0;
        Predictions[index] = 0;
        RecordA[index] = "";
        RecordB[index] = "";
        PairKey[index] = "";
        Reason[index] = "";
        MarkDirty();
    }

    public string CourseEvidenceSummary()
    {
        string course = "同步课程 · 探究证据";
        int lessonIndex = 0;
        while (lessonIndex < 22)
        {
            if (lessonIndex == 6 || lessonIndex == 14 || lessonIndex == 18)
            {
                string progress = Phase[lessonIndex] == 3 ? "已完成迁移" : (Reason[lessonIndex] != "" ? "待做迁移" : (RecordA[lessonIndex] != "" ? "已有实验记录" : "未记录"));
                course = course + "\n" + FallLesson.At(lessonIndex).Title + "：" + progress + (Misses[lessonIndex] > 0 ? " · 曾答错 " + Misses[lessonIndex] + " 次" : "");
            }
            lessonIndex = lessonIndex + 1;
        }
        return course;
    }
}
