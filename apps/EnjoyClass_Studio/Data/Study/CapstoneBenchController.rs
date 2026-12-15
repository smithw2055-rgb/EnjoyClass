module EnjoyClass.Studio;

import Aero.UI;
import Aero.Physics.Kit;
import RealScript.Math;

// Controller for the 9 Grade-8 Fall capstone tasks and FreeBench controlled evidence bench.
public class CapstoneBenchController
{
    private MainWindow _win;
    private StudyStateStore _store;
    private string _speedCase = "";
    private bool _speedAnswered = false;

    public CapstoneBenchController(MainWindow win, StudyStateStore store)
    {
        _win = win;
        _store = store;
    }

    public void Wire()
    {
        _win.BtnCapstone.Click += (object s, RoutedEventArgs e) => { OpenCapstone(0); };
        _win.BtnCap0.Click += (object s, RoutedEventArgs e) => { OpenCapstone(0); };
        _win.BtnCap1.Click += (object s, RoutedEventArgs e) => { OpenCapstone(1); };
        _win.BtnCap2.Click += (object s, RoutedEventArgs e) => { OpenCapstone(2); };
        _win.BtnCap3.Click += (object s, RoutedEventArgs e) => { OpenCapstone(3); };
        _win.BtnCap4.Click += (object s, RoutedEventArgs e) => { OpenCapstone(4); };
        _win.BtnCap5.Click += (object s, RoutedEventArgs e) => { OpenCapstone(5); };
        _win.BtnCap6.Click += (object s, RoutedEventArgs e) => { OpenCapstone(6); };
        _win.BtnCap7.Click += (object s, RoutedEventArgs e) => { OpenCapstone(7); };
        _win.BtnCap8.Click += (object s, RoutedEventArgs e) => { OpenCapstone(8); };
        _win.BtnCapstoneSave.Click += (object s, RoutedEventArgs e) => { RecordCapstone(); };
        _win.BtnCapstoneReference.Click += (object s, RoutedEventArgs e) => {
            if (_store.CapstoneEvidence[_store.CapstoneIndex] != "")
            {
                _win.CapstoneReference.Text = G8ACapstone.At(_store.CapstoneIndex)[4];
            }
        };

        _win.Bench.Parts = _win.BenchView;
        _win.Bench.Changed = (int id) => { SyncExtra(); };
        _win.BtnExtraSpeedCheck.Click += (object s, RoutedEventArgs e) => { CheckSpeedReading(); };
        _win.BtnExtraBack.Click += (object s, RoutedEventArgs e) => { _win.Lessons.OpenLesson(_store.Section); };
        _win.BtnExtraMode.Click += (object s, RoutedEventArgs e) => { _win.Bench.Cycle(); };
        _win.BtnExtraReset.Click += (object s, RoutedEventArgs e) => { _win.Bench.Start(_win.Bench.Id); };
        _win.BtnExtraPredictA.Click += (object s, RoutedEventArgs e) => { SetBenchPrediction(1); };
        _win.BtnExtraPredictB.Click += (object s, RoutedEventArgs e) => { SetBenchPrediction(2); };
        _win.BtnExtraReference.Click += (object s, RoutedEventArgs e) => { _win.OpenReferenceLab(); };
        _win.BtnExtraRecord.Click += (object s, RoutedEventArgs e) => { RecordBench(); };
        _win.BtnExtraAMinus.Click += (object s, RoutedEventArgs e) => { _win.Bench.Nudge(1, -1); };
        _win.BtnExtraAPlus.Click += (object s, RoutedEventArgs e) => { _win.Bench.Nudge(1, 1); };
        _win.BtnExtraBMinus.Click += (object s, RoutedEventArgs e) => { _win.Bench.Nudge(2, -1); };
        _win.BtnExtraBPlus.Click += (object s, RoutedEventArgs e) => { _win.Bench.Nudge(2, 1); };
    }

    public void OpenCapstone(int index)
    {
        if (index < 0 || index >= 9) { return; }
        _store.CapstoneIndex = index;
        var card = G8ACapstone.At(index);
        _win.CapstoneTitle.Text = card[0] + " · " + card[1];
        _win.CapstoneTask.Text = card[2];
        _win.CapstoneSubmit.Text = card[3];
        _win.CapstoneInput.Text = _store.CapstoneEvidence[index];
        _win.CapstoneReference.Text = "";
        _win.CapstoneStatus.Text = _store.CapstoneEvidence[index] == "" ? "未记录" : "已记录；可查看参考进行自评。";
        _win.BtnCapstoneReference.IsEnabled = _store.CapstoneEvidence[index] != "";
        _win.SwitchRoute(10);
    }

    public void RecordCapstone()
    {
        string evidence = _win.CapstoneInput.Text;
        if (evidence == null || evidence.Trim().Length == 0)
        {
            _win.CapstoneStatus.Text = "请先写一条证据或解释，再提交。";
            return;
        }
        _store.CapstoneEvidence[_store.CapstoneIndex] = evidence.Length > 800 ? evidence.Substring(0, 800) : evidence;
        _store.MarkDirty();
        _win.BtnCapstoneReference.IsEnabled = true;
        _win.CapstoneStatus.Text = "已记录；可查看参考进行自评。";
    }

    public void CheckSpeedReading()
    {
        FreeBench bench = _win.Bench;
        if (bench.Id != 119) { return; }
        string raw = _win.ExtraSpeedInput.Text;
        if (raw == null) { raw = ""; }
        var parts = raw.Trim().Split(".");
        int whole = parts.Length > 0 ? StudyStateStore.ParseBoundedInt(parts[0], 99, -1) : -1;
        int frac = parts.Length == 2 ? StudyStateStore.ParseBoundedInt(parts[1], 99, -1) : 0;
        if (whole < 0 || parts.Length > 2 || frac < 0 || (parts.Length == 2 && parts[1].Length > 2))
        {
            _win.ExtraSpeedStatus.Text = "输入 m/s 数值，最多两位小数，不用写单位。";
            return;
        }
        float submitted = (float)whole + (float)frac / (parts.Length == 2 && parts[1].Length == 1 ? 10.0f : 100.0f);
        float total = 50.0f / bench.A.Value() + 50.0f / bench.B.Value() +
            (bench.Mode == 0 ? 0.0f : (bench.Mode == 1 ? 10.0f : 30.0f));
        if (Math.Absf(submitted - 100.0f / total) > 0.021f)
        {
            _win.ExtraSpeedStatus.Text = "再核对：100 m 除以包含停留的全程时间，不是两段速度的平均。";
            return;
        }
        _speedAnswered = true;
        _win.ExtraSpeedStatus.Text = "计算正确。可以记下这组数据，换一个停留时长复测。";
        SyncExtra();
    }

    public void RecordBench()
    {
        if (!CanRecordBench()) { return; }
        FreeBench bench = _win.Bench;
        int sec = _store.Section;
        string sample = bench.Summary() + "；" + bench.Evidence;
        if (_store.RequiresEvidence())
        {
            if (sec != 14)
            {
                string pair = "" + bench.A.Index;
                if (sec == 18) { pair = pair + ":" + bench.B.Index; }
                if (_store.PairKey[sec] != "" && _store.PairKey[sec] != pair)
                {
                    _win.ExtraRecordStatus.Text = "请把基准条件调回第一组；如需换基准，在本节点「重新探究」。";
                    return;
                }
                _store.PairKey[sec] = pair;
            }
            if (sec == 14 || bench.ConditionKey() == 1) { _store.RecordA[sec] = sample; }
            else if (bench.ConditionKey() == 2) { _store.RecordB[sec] = sample; }
        }
        else
        {
            if (sample == _store.RecordA[sec]) { return; }
            _store.RecordB[sec] = _store.RecordA[sec];
            _store.RecordA[sec] = sample;
        }
        _store.MarkDirty();
        SyncExtra();
    }

    public void SetBenchPrediction(int choice)
    {
        int sec = _store.Section;
        if (!_store.RequiresEvidence() || _store.Predictions[sec] != 0) { return; }
        _store.Predictions[sec] = choice;
        _store.MarkDirty();
        SyncExtra();
    }

    public bool CanRecordBench()
    {
        FreeBench bench = _win.Bench;
        if (bench.Result == "读数无效" || bench.Hidden(1) || bench.Hidden(2) || (bench.Id == 119 && !_speedAnswered)) { return false; }
        return !_store.RequiresEvidence() || (_store.Predictions[_store.Section] != 0 && bench.EvidenceReady() && bench.ConditionKey() > 0);
    }

    public void SyncExtra()
    {
        FreeBench bench = _win.Bench;
        int sec = _store.Section;
        _win.ExtraMode.Text = bench.ModeName();
        _win.ExtraA.Text = bench.A.Name + "   " + (bench.Hidden(1) ? "待估读" : bench.A.Reading());
        _win.ExtraB.Text = bench.B.Name + "   " + (bench.Hidden(2) ? "待估读" : bench.B.Reading());
        _win.ExtraStepA.Text = "每步  " + bench.A.Increment();
        _win.ExtraStepB.Text = "每步  " + bench.B.Increment();
        var bVisibility = bench.AxisActive(2) ? Visibility.Visible : Visibility.Collapsed;
        _win.ExtraB.Visibility = bVisibility;
        _win.ExtraStepB.Visibility = bVisibility;
        _win.BtnExtraBMinus.Visibility = bVisibility;
        _win.BtnExtraBPlus.Visibility = bVisibility;
        _win.ExtraGoal.Text = bench.Goal;
        _win.ExtraModel.Text = bench.Assumptions;
        _win.ExtraSpeedPanel.Visibility = bench.Id == 119 ? Visibility.Visible : Visibility.Collapsed;
        if (bench.Id == 119)
        {
            string next = "" + bench.Mode + ":" + bench.A.Index + ":" + bench.B.Index;
            if (_speedCase != next)
            {
                _speedCase = next;
                _speedAnswered = false;
                _win.ExtraSpeedInput.Text = "";
                _win.ExtraSpeedStatus.Text = "";
            }
        }
        else { _speedCase = ""; _speedAnswered = false; }
        _win.ExtraResult.Text = bench.Id == 119 && !_speedAnswered ? "先读总时间，再算全程平均速度" : bench.Result;
        _win.ExtraEvidence.Text = bench.Evidence;
        _win.ExtraLatest.Text = _store.RecordA[sec];
        _win.ExtraOlder.Text = _store.RecordB[sec];
        _win.BtnExtraRecord.IsEnabled = CanRecordBench();
        _win.ExtraPredictionPanel.Visibility = _store.RequiresEvidence() ? Visibility.Visible : Visibility.Collapsed;
        _win.BtnExtraReference.Visibility = (sec == 6 || sec == 14 || sec == 15) ? Visibility.Visible : Visibility.Collapsed;
        bool readyToOperate = !_store.RequiresEvidence() || _store.Predictions[sec] != 0;
        bench.Visibility = readyToOperate ? Visibility.Visible : Visibility.Hidden;
        _win.BenchView.Visibility = bench.Visibility;
        _win.BtnExtraMode.IsEnabled = readyToOperate;
        _win.BtnExtraAMinus.IsEnabled = readyToOperate;
        _win.BtnExtraAPlus.IsEnabled = readyToOperate;
        _win.BtnExtraBMinus.IsEnabled = readyToOperate;
        _win.BtnExtraBPlus.IsEnabled = readyToOperate;
        if (!readyToOperate) { _win.ExtraResult.Text = "先作预测，实验台随后开放"; _win.ExtraEvidence.Text = ""; }
        if (_store.RequiresEvidence())
        {
            int pred = _store.Predictions[sec];
            string a = sec == 6 ? "光屏能接到像" : (sec == 14 ? "改变的条件会使实验盘失水更多" : "多周期平均更稳定");
            string b = sec == 6 ? "光屏接不到像" : (sec == 14 ? "两盘失水一样多" : "单周期更稳定");
            _win.ExtraPredA = a;
            _win.ExtraPredB = b;
            _win.BtnExtraPredictA.Visibility = pred == 0 ? Visibility.Visible : Visibility.Collapsed;
            _win.BtnExtraPredictB.Visibility = pred == 0 ? Visibility.Visible : Visibility.Collapsed;
            _win.ExtraPrediction.Text = pred == 0 ? "先预测实验结果" : "原预测：" + (pred == 1 ? a : b);
            _win.ExtraRecordStatus.Text = _store.HasLessonEvidence() ? "证据已齐，返回本节完成迁移题。" : _store.EvidenceInstructions();
        }
        else { _win.ExtraRecordStatus.Text = ""; }
        BindingEngine.Flush();
    }
}
