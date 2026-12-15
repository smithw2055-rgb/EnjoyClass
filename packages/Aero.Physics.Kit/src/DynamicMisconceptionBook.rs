module Aero.Physics.Kit;

// Dynamic priority-sorted Misconception Book entry & view model (Issue #40).
// Replaces the hardcoded 5-slot (BookSlot0..4) ceiling so Studio can scale across all
// 15 Grade-8 Fall tags and future Grade-8 Spring / Grade-9 tags (48 total).
public class MisconceptionBookEntry
{
    public string TagId { get; set; } = "";
    public int ChapterId { get; set; } = 1;
    public string LabId { get; set; } = "";
    public string State { get; set; } = "UNSEEN"; // RELAPSED | ACTIVE | VERIFYING | RESOLVED | UNSEEN
    public int TriggerCount { get; set; } = 0;
    public int RelapseCount { get; set; } = 0;
    public string MathLinkId { get; set; } = "";
    public string MathProbeCue { get; set; } = "";

    public int PriorityRank()
    {
        if (State == "RELAPSED") { return 0; }
        if (State == "ACTIVE") { return 1; }
        if (State == "VERIFYING") { return 2; }
        if (State == "RESOLVED") { return 3; }
        return 4;
    }
}

public class DynamicMisconceptionBook
{
    private MisconceptionBookEntry[] _entries;

    public DynamicMisconceptionBook()
    {
        _entries = new MisconceptionBookEntry[0];
    }

    public void Clear()
    {
        _entries = new MisconceptionBookEntry[0];
    }

    public void Upsert(MisconceptionBookEntry entry)
    {
        if (entry == null || entry.TagId == "") { return; }
        int i = 0;
        while (i < _entries.Length)
        {
            if (_entries[i].TagId == entry.TagId)
            {
                _entries[i] = entry;
                return;
            }
            i = i + 1;
        }
        _entries.Push(entry);
    }

    public int Count()
    {
        return _entries.Length;
    }

    public MisconceptionBookEntry[] SortedEntries()
    {
        MisconceptionBookEntry[] copy = new MisconceptionBookEntry[0];
        int i = 0;
        while (i < _entries.Length)
        {
            copy.Push(_entries[i]);
            i = i + 1;
        }

        int a = 0;
        while (a < copy.Length)
        {
            int b = a + 1;
            while (b < copy.Length)
            {
                int ra = copy[a].PriorityRank();
                int rb = copy[b].PriorityRank();
                bool swap = (rb < ra)
                    || (rb == ra && copy[b].RelapseCount > copy[a].RelapseCount)
                    || (rb == ra && copy[b].RelapseCount == copy[a].RelapseCount && copy[b].ChapterId < copy[a].ChapterId);
                if (swap)
                {
                    MisconceptionBookEntry tmp = copy[a];
                    copy[a] = copy[b];
                    copy[b] = tmp;
                }
                b = b + 1;
            }
            a = a + 1;
        }
        return copy;
    }

    public string CountsSummaryText()
    {
        int relapsed = 0;
        int active = 0;
        int verifying = 0;
        int resolved = 0;
        int i = 0;
        while (i < _entries.Length)
        {
            string s = _entries[i].State;
            if (s == "RELAPSED") { relapsed = relapsed + 1; }
            else if (s == "ACTIVE") { active = active + 1; }
            else if (s == "VERIFYING") { verifying = verifying + 1; }
            else if (s == "RESOLVED") { resolved = resolved + 1; }
            i = i + 1;
        }
        return "复发 " + ("" + relapsed) + " | 待攻克 " + ("" + active)
            + " | 待验收 " + ("" + verifying) + " | 已消解 " + ("" + resolved);
    }
}
