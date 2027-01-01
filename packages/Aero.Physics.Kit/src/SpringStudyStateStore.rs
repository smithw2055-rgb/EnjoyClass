module Aero.Physics.Kit;

// Dedicated persistent progress & evidence store for Grade-8 Spring (21 lessons, 9 capstones).
// Owns the independent `enjoyclass-g8b-v1` format so G8A saves (`enjoyclass-g8a-v1`) remain untouched.
public class SpringStudyStateStore
{
    public int Section { get; set; } = 0;
    public int ChapterStart { get; set; } = 0; // 0, 4, 8, 11, 16
    public int CapstoneIndex { get; set; } = 0;
    public SpringLesson CurrentLesson { get; set; }

    public int[] Observed { get; private set; }
    public int[] Phase { get; private set; }
    public int[] LastCase { get; private set; }
    public int[] Misses { get; private set; }
    public int[] Predictions { get; private set; }
    public string[] RecordA { get; private set; }
    public string[] RecordB { get; private set; }
    public string[] Reason { get; private set; }
    public string[] CapstoneEvidence { get; private set; }
    public string[] SavedBookTags { get; private set; }
    public string[] SavedBookStates { get; private set; }
    public int[] SavedBookTriggers { get; private set; }
    public int[] SavedBookRelapses { get; private set; }
    public bool Dirty { get; set; } = false;

    public SpringStudyStateStore()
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
        while (i < 21)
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
        SavedBookTags = new string[0];
        SavedBookStates = new string[0];
        SavedBookTriggers = new int[0];
        SavedBookRelapses = new int[0];
        CurrentLesson = SpringLesson.At(0);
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

    public void SyncFromBook(DynamicMisconceptionBook book)
    {
        if (book == null) { return; }
        MisconceptionBookEntry[] entries = book.SortedEntries();
        SavedBookTags = new string[0];
        SavedBookStates = new string[0];
        SavedBookTriggers = new int[0];
        SavedBookRelapses = new int[0];
        int i = 0;
        while (i < entries.Length)
        {
            MisconceptionBookEntry e = entries[i];
            if (e != null && (e.State != "UNSEEN" || e.TriggerCount > 0 || e.RelapseCount > 0))
            {
                SavedBookTags.Push(e.TagId);
                SavedBookStates.Push(e.State);
                SavedBookTriggers.Push(e.TriggerCount);
                SavedBookRelapses.Push(e.RelapseCount);
            }
            i = i + 1;
        }
        MarkDirty();
    }

    public void ApplyToBook(DynamicMisconceptionBook book)
    {
        if (book == null) { return; }
        int i = 0;
        while (i < SavedBookTags.Length)
        {
            book.UpdateStatus(SavedBookTags[i], SavedBookStates[i], SavedBookTriggers[i], SavedBookRelapses[i]);
            i = i + 1;
        }
    }

    public void MarkDirty() { Dirty = true; }

    // 4 mandatory evidence-gate sections: 6.3(2), 7.3(6), 8.2(9), 9.4(14).
    public bool RequiresEvidence()
    {
        return Section == 2 || Section == 6 || Section == 9 || Section == 14;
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
        if (Section == 2) { return "在 6.3 实验台先预测，再分别记录“标准顺序”与“先排后称”两组密度。"; }
        if (Section == 6) { return "在 7.3 实验台先预测，再记录“静摩擦/匀速”与“加速拉动”两组传感器读数。"; }
        if (Section == 9) { return "在 8.2 实验台先预测，再记录“粗糙毛巾”与“理想 μ=0”两组滑行结果。"; }
        return "在 9.4 实验台先预测，再记录“部分浸入”与“浸没深处”两组浮力读数。";
    }

    public string ReasonPrompt()
    {
        if (Section == 2) { return "表面水膜让哪个物理量偏大？算出的密度怎么偏？"; }
        if (Section == 6) { return "加速拉动时压力和粗糙度变了吗？多出的拉力去哪了？"; }
        if (Section == 9) { return "现实中小车停下是谁导致的？μ=0 时速度为什么不掉？"; }
        return "完全浸没后再下沉，排开体积 V排 和浮力变了吗？";
    }

    public int PassedCount()
    {
        int c = 0;
        int i = 0;
        while (i < 21)
        {
            if (Phase[i] == 3) { c = c + 1; }
            i = i + 1;
        }
        return c;
    }

    public int ChapterPassedCount(int chapterId)
    {
        int start = 0;
        int end = 4;
        if (chapterId == 7) { start = 4; end = 8; }
        else if (chapterId == 8) { start = 8; end = 11; }
        else if (chapterId == 9) { start = 11; end = 16; }
        else if (chapterId == 10) { start = 16; end = 21; }
        int c = 0;
        int i = start;
        while (i < end)
        {
            if (Phase[i] == 3) { c = c + 1; }
            i = i + 1;
        }
        return c;
    }

    public int ChapterStartFor(int index)
    {
        if (index < 4) { return 0; }
        if (index < 8) { return 4; }
        if (index < 11) { return 8; }
        if (index < 16) { return 11; }
        return 16;
    }

    public int ChapterLength(int start)
    {
        if (start == 8) { return 3; }
        if (start == 11 || start == 16) { return 5; }
        return 4;
    }

    public string SectionDisplayTitle(int offset)
    {
        int len = ChapterLength(ChapterStart);
        if (offset < 0 || offset >= len) { return ""; }
        int i = ChapterStart + offset;
        string mark = i == Section ? "> " : (Phase[i] == 3 ? "已过 " : "");
        return mark + SpringLesson.At(i).Title;
    }

    public void ResetSection(int index)
    {
        if (index < 0 || index >= 21) { return; }
        Phase[index] = 0;
        Observed[index] = 0;
        Misses[index] = 0;
        LastCase[index] = 0;
        Predictions[index] = 0;
        RecordA[index] = "";
        RecordB[index] = "";
        Reason[index] = "";
        MarkDirty();
    }

    public string ExportState()
    {
        string text = "enjoyclass-g8b-v1\t" + Section + "\t" + CapstoneIndex;
        int i = 0;
        while (i < 21)
        {
            text = text + "\nL\t" + i + "\t" + Observed[i] + "\t" + Phase[i] + "\t" + LastCase[i] + "\t"
                + Misses[i] + "\t" + Predictions[i] + "\t"
                + StudyStateStore.EncodeField(RecordA[i]) + "\t"
                + StudyStateStore.EncodeField(RecordB[i]) + "\t"
                + StudyStateStore.EncodeField(Reason[i]);
            i = i + 1;
        }
        int j = 0;
        while (j < 9)
        {
            text = text + "\nC\t" + j + "\t" + StudyStateStore.EncodeField(CapstoneEvidence[j]);
            j = j + 1;
        }
        int b = 0;
        while (b < SavedBookTags.Length)
        {
            text = text + "\nB\t" + StudyStateStore.EncodeField(SavedBookTags[b])
                + "\t" + StudyStateStore.EncodeField(SavedBookStates[b])
                + "\t" + (SavedBookTriggers[b] > 999 ? 999 : SavedBookTriggers[b])
                + "\t" + (SavedBookRelapses[b] > 999 ? 999 : SavedBookRelapses[b]);
            b = b + 1;
        }
        return text;
    }

    public bool ImportState(string state)
    {
        if (state == null || state.Length == 0 || state.Length > 196608) { return false; }
        string[] lines = state.Split("\n");
        if (lines.Length == 0) { return false; }
        string[] head = lines[0].Split("\t");
        if (head.Length != 3 || head[0] != "enjoyclass-g8b-v1") { return false; }

        int sec = StudyStateStore.ParseBoundedInt(head[1], 20, 0);
        int cap = StudyStateStore.ParseBoundedInt(head[2], 8, 0);
        SavedBookTags = new string[0];
        SavedBookStates = new string[0];
        SavedBookTriggers = new int[0];
        SavedBookRelapses = new int[0];
        int r = 1;
        while (r < lines.Length)
        {
            string line = lines[r];
            if (line.Length > 0)
            {
                string[] cols = line.Split("\t");
                if (cols.Length == 10 && cols[0] == "L")
                {
                    int idx = StudyStateStore.ParseBoundedInt(cols[1], 20, -1);
                    if (idx >= 0)
                    {
                        Observed[idx] = StudyStateStore.ParseBoundedInt(cols[2], 7, 0);
                        Phase[idx] = StudyStateStore.ParseBoundedInt(cols[3], 3, 0);
                        LastCase[idx] = StudyStateStore.ParseBoundedInt(cols[4], 2, 0);
                        Misses[idx] = StudyStateStore.ParseBoundedInt(cols[5], 999, 0);
                        Predictions[idx] = StudyStateStore.ParseBoundedInt(cols[6], 2, 0);
                        RecordA[idx] = StudyStateStore.DecodeField(cols[7]);
                        RecordB[idx] = StudyStateStore.DecodeField(cols[8]);
                        Reason[idx] = StudyStateStore.DecodeField(cols[9]);
                        // UX-05 hard-gate invariant validation matching G8A StudyStateStore
                        if ((Phase[idx] > 1 && Observed[idx] != 7) ||
                            ((idx == 2 || idx == 6 || idx == 9 || idx == 14) && Phase[idx] > 1 &&
                            (Predictions[idx] == 0 || RecordA[idx] == "" || RecordB[idx] == "" || Reason[idx] == "")))
                        {
                            Phase[idx] = 0;
                        }
                    }
                }
                else if (cols.Length == 3 && cols[0] == "C")
                {
                    int cidx = StudyStateStore.ParseBoundedInt(cols[1], 8, -1);
                    if (cidx >= 0)
                    {
                        CapstoneEvidence[cidx] = StudyStateStore.DecodeField(cols[2]);
                    }
                }
                else if (cols.Length == 5 && cols[0] == "B")
                {
                    string bt = StudyStateStore.DecodeField(cols[1]);
                    string bs = StudyStateStore.DecodeField(cols[2]);
                    int btr = StudyStateStore.ParseBoundedInt(cols[3], 999, 0);
                    int bre = StudyStateStore.ParseBoundedInt(cols[4], 999, 0);
                    if (bt != "")
                    {
                        SavedBookTags.Push(bt);
                        SavedBookStates.Push(bs);
                        SavedBookTriggers.Push(btr);
                        SavedBookRelapses.Push(bre);
                    }
                }
            }
            r = r + 1;
        }
        Section = sec;
        ChapterStart = ChapterStartFor(sec);
        CapstoneIndex = cap;
        CurrentLesson = SpringLesson.At(sec);
        Dirty = false;
        return true;
    }
}
