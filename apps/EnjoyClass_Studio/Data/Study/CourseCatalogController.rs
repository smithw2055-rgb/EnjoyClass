// @aero-asset guid=f3a81e72-9c04-4d3b-a21e-6c8b7f405291
module EnjoyClass.Studio;

import Aero.UI;
import Aero.Physics.Kit;
import Aero.Chemistry.Kit;
import Aero.Math.Kit;
import RealScript.Math;

// Unified 4-level course catalog controller across Physics, Chemistry & Math:
//   L1 (Route 0):  Multi-Subject Home Portal (SubjectPortalCanvas)
//   L2 (Route 11): Subject Bookshelf grouped by grade + Gold Zhongkao capstone book
//   L3 (Overlay):  2.5D opened hardcover double-page spread (Left: chapters+appendix, Right: detail/sections/CTAs)
//   L4:            Existing synchronized lesson / interactive workbench / Zhongkao masterclass views
public class CourseCatalogController
{
    private MainWindow _win;
    private PhysicsZhongkaoModel[] _phyZk;
    private ChemZhongkaoModel[] _chemZk;

    public int ActiveSubject { get; private set; } = 0; // 0=Physics, 1=Chemistry, 2=Math
    public int ActiveBookIndex { get; private set; } = 0;
    public int SelectedItemIndex { get; private set; } = 0; // 0..7=chapter/topic, 99=Appendix

    private int[] _lastBook;
    private int[] _lastItem;
    private int _currentBookCount = 5;
    private float _lastSpreadW = 0.0f;
    private float _lastSpreadH = 0.0f;

    public CourseCatalogController(MainWindow win)
    {
        _win = win;
        _phyZk = PhysicsZhongkaoCatalog.CreateAll();
        _chemZk = ChemZhongkaoCatalog.CreateAll();
        _lastBook = new int[3];
        _lastItem = new int[3];
        _lastBook[0] = 0; _lastBook[1] = 0; _lastBook[2] = 0;
        _lastItem[0] = 0; _lastItem[1] = 0; _lastItem[2] = 0;
    }

    public void Wire()
    {
        // L1 Home Portal top bar
        if (_win.BtnNavHome != null) { _win.BtnNavHome.Click += (object s, RoutedEventArgs e) => { _win.SwitchRoute(0); }; }
        if (_win.BtnNavTree != null) { _win.BtnNavTree.Click += (object s, RoutedEventArgs e) => { OpenSubjectShelf(0); }; }
        if (_win.BtnHomeTabBook != null) { _win.BtnHomeTabBook.Click += (object s, RoutedEventArgs e) => { _win.SwitchRoute(9); }; }
        if (_win.BtnHomeGradePill != null) { _win.BtnHomeGradePill.Click += (object s, RoutedEventArgs e) => { OpenSubjectShelf(0); }; }

        if (_win.HomePortal != null)
        {
            _win.HomePortal.OnSubjectSelected = (int subjectIdx) => {
                if (subjectIdx == 0) { OpenSubjectShelf(2); }
                else if (subjectIdx == 1) { OpenSubjectShelf(0); }
                else if (subjectIdx == 2) { OpenSubjectShelf(1); }
                else
                {
                    _win.HomePortal.SetHoveredSubject(subjectIdx);
                    _win.TelemetryReadout = "江苏初中研学 | 已开放数学(八上下+中考)、物理(八上下+中考)与化学(九上下+中考)";
                    BindingEngine.Flush();
                }
            };
            _win.HomePortal.OnResumeClicked = () => { ResumeSubject(_win.SubjectMode); };
        }

        // L2/L3 Bookshelf Breadcrumb bar
        if (_win.BtnShelfCrumbHome != null) { _win.BtnShelfCrumbHome.Click += (object s, RoutedEventArgs e) => { _win.SwitchRoute(0); }; }
        if (_win.BtnShelfCrumbSubject != null)
        {
            _win.BtnShelfCrumbSubject.Click += (object s, RoutedEventArgs e) => {
                if (_win.BookshelfCanvas != null && _win.BookshelfCanvas.AnimState != 0)
                {
                    _win.BookshelfCanvas.CloseBookAnimated();
                }
            };
        }
        if (_win.BtnShelfOpenBook != null) { _win.BtnShelfOpenBook.Click += (object s, RoutedEventArgs e) => { _win.SwitchRoute(9); }; }
        if (_win.BtnShelfMathEdition != null)
        {
            _win.BtnShelfMathEdition.Click += (object s, RoutedEventArgs e) => {
                if (_win.MathG8A != null) { _win.MathG8A.ToggleMathEdition(); }
            };
        }
        if (_win.BtnShelfResume != null) { _win.BtnShelfResume.Click += (object s, RoutedEventArgs e) => { ResumeSubject(ActiveSubject); }; }

        // L3 Bookshelf Canvas animation lifecycle
        if (_win.BookshelfCanvas != null)
        {
            _win.BookshelfCanvas.OnBookOpenStarted = (int bookIdx) => {
                ActiveBookIndex = bookIdx;
                _lastBook[ActiveSubject] = bookIdx;
                SelectedItemIndex = 0;
                if (_win.BookShelfResumeBar != null) { _win.BookShelfResumeBar.Visibility = Visibility.Collapsed; }
                SyncShelfBreadcrumbs(true);
                PopulateSpread(bookIdx, SelectedItemIndex, false);
                BindingEngine.Flush();
            };
            _win.BookshelfCanvas.OnBookOpened = (int bookIdx) => {
                ActiveBookIndex = bookIdx;
                _lastBook[ActiveSubject] = bookIdx;
                if (_win.BookShelfResumeBar != null) { _win.BookShelfResumeBar.Visibility = Visibility.Collapsed; }
                SyncSpreadFrameSize();
                PopulateSpread(bookIdx, SelectedItemIndex, false);
                if (_win.BookSpreadFrame != null) { _win.BookSpreadFrame.Visibility = Visibility.Visible; }
                SyncShelfBreadcrumbs(true);
                BindingEngine.Flush();
            };
            _win.BookshelfCanvas.OnBookCloseStarted = () => {
                if (_win.BookSpreadFrame != null) { _win.BookSpreadFrame.Visibility = Visibility.Collapsed; }
                SyncShelfBreadcrumbs(false);
                BindingEngine.Flush();
            };
            _win.BookshelfCanvas.OnBookClosed = () => {
                if (_win.BookShelfResumeBar != null) { _win.BookShelfResumeBar.Visibility = Visibility.Visible; }
                ConfigureCanvasBooks(ActiveSubject);
                SyncShelfBreadcrumbs(false);
                BindingEngine.Flush();
            };
        }

        // L3 Spread controls
        if (_win.BtnBookClose != null)
        {
            _win.BtnBookClose.Click += (object s, RoutedEventArgs e) => {
                if (_win.BookshelfCanvas != null) { _win.BookshelfCanvas.CloseBookAnimated(); }
            };
        }
        if (_win.BtnBookPrev != null) { _win.BtnBookPrev.Click += (object s, RoutedEventArgs e) => { FlipBook(-1); }; }
        if (_win.BtnBookNext != null) { _win.BtnBookNext.Click += (object s, RoutedEventArgs e) => { FlipBook(1); }; }

        // Left page chapter rows 0..7 + Appendix
        if (_win.BtnBookCh0 != null) { _win.BtnBookCh0.Click += (object s, RoutedEventArgs e) => { SelectItem(0); }; }
        if (_win.BtnBookCh1 != null) { _win.BtnBookCh1.Click += (object s, RoutedEventArgs e) => { SelectItem(1); }; }
        if (_win.BtnBookCh2 != null) { _win.BtnBookCh2.Click += (object s, RoutedEventArgs e) => { SelectItem(2); }; }
        if (_win.BtnBookCh3 != null) { _win.BtnBookCh3.Click += (object s, RoutedEventArgs e) => { SelectItem(3); }; }
        if (_win.BtnBookCh4 != null) { _win.BtnBookCh4.Click += (object s, RoutedEventArgs e) => { SelectItem(4); }; }
        if (_win.BtnBookCh5 != null) { _win.BtnBookCh5.Click += (object s, RoutedEventArgs e) => { SelectItem(5); }; }
        if (_win.BtnBookCh6 != null) { _win.BtnBookCh6.Click += (object s, RoutedEventArgs e) => { SelectItem(6); }; }
        if (_win.BtnBookCh7 != null) { _win.BtnBookCh7.Click += (object s, RoutedEventArgs e) => { SelectItem(7); }; }
        if (_win.BtnBookAppendix != null) { _win.BtnBookAppendix.Click += (object s, RoutedEventArgs e) => { SelectItem(99); }; }

        // Right page section / appendix items 0..8
        if (_win.BtnBookSec0 != null) { _win.BtnBookSec0.Click += (object s, RoutedEventArgs e) => { LaunchItemAtOffset(0); }; }
        if (_win.BtnBookSec1 != null) { _win.BtnBookSec1.Click += (object s, RoutedEventArgs e) => { LaunchItemAtOffset(1); }; }
        if (_win.BtnBookSec2 != null) { _win.BtnBookSec2.Click += (object s, RoutedEventArgs e) => { LaunchItemAtOffset(2); }; }
        if (_win.BtnBookSec3 != null) { _win.BtnBookSec3.Click += (object s, RoutedEventArgs e) => { LaunchItemAtOffset(3); }; }
        if (_win.BtnBookSec4 != null) { _win.BtnBookSec4.Click += (object s, RoutedEventArgs e) => { LaunchItemAtOffset(4); }; }
        if (_win.BtnBookSec5 != null) { _win.BtnBookSec5.Click += (object s, RoutedEventArgs e) => { LaunchItemAtOffset(5); }; }
        if (_win.BtnBookSec6 != null) { _win.BtnBookSec6.Click += (object s, RoutedEventArgs e) => { LaunchItemAtOffset(6); }; }
        if (_win.BtnBookSec7 != null) { _win.BtnBookSec7.Click += (object s, RoutedEventArgs e) => { LaunchItemAtOffset(7); }; }
        if (_win.BtnBookSec8 != null) { _win.BtnBookSec8.Click += (object s, RoutedEventArgs e) => { LaunchItemAtOffset(8); }; }

        // Right page dual CTAs
        if (_win.BtnBookLaunchPrimary != null) { _win.BtnBookLaunchPrimary.Click += (object s, RoutedEventArgs e) => { LaunchPrimary(); }; }
        if (_win.BtnBookLaunchSecondary != null) { _win.BtnBookLaunchSecondary.Click += (object s, RoutedEventArgs e) => { LaunchSecondary(); }; }
    }

    public void StepAnim(float dt)
    {
        if (_win.PanelSubjectHome != null && _win.PanelSubjectHome.Visibility == Visibility.Visible && _win.HomePortal != null)
        {
            _win.HomePortal.StepAnim(dt);
        }
        if (_win.PanelCourseBookshelf != null && _win.PanelCourseBookshelf.Visibility == Visibility.Visible && _win.BookshelfCanvas != null)
        {
            _win.BookshelfCanvas.StepAnim(dt);
            if (_win.BookSpreadFrame != null && _win.BookSpreadFrame.Visibility == Visibility.Visible)
            {
                SyncSpreadFrameSize();
            }
        }
    }

    private void SyncSpreadFrameSize()
    {
        if (_win.BookshelfCanvas == null || _win.BookSpreadFrame == null) { return; }
        float targetW = _win.BookshelfCanvas.OpenBookWidth + 136.0f;
        float targetH = _win.BookshelfCanvas.OpenBookHeight;
        if (targetW < 820.0f) { return; }
        if (targetW != _lastSpreadW || targetH != _lastSpreadH)
        {
            _lastSpreadW = targetW;
            _lastSpreadH = targetH;
            _win.BookSpreadFrame.Width = targetW;
            _win.BookSpreadFrame.Height = targetH;
        }
    }

    public void RefreshHome()
    {
        int g8a = _win.Study != null ? _win.Study.PassedCount() : 0;
        int g8b = (_win.G8B != null && _win.G8B.Store != null) ? _win.G8B.Store.PassedCount() : 0;
        int openTags = CountPhysicsOpenTags();
        int chemA = (_win.ChemG9A != null && _win.ChemG9A.Store != null) ? _win.ChemG9A.Store.PassedCount() : 0;
        int chemB = (_win.ChemG9A != null && _win.ChemG9A.StoreB != null) ? _win.ChemG9A.StoreB.PassedCount() : 0;
        int chemOpen = CountChemOpenTags();
        int mathA = (_win.MathG8A != null && _win.MathG8A.Store != null) ? _win.MathG8A.Store.PassedCount() : 0;
        int mathB = (_win.MathG8A != null && _win.MathG8A.StoreB != null) ? _win.MathG8A.StoreB.PassedCount() : 0;
        int mathOpen = CountMathOpenTags();
        string recent = BuildRecentTitle(_win.SubjectMode);

        if (_win.HomePortal != null)
        {
            _win.HomePortal.SetPhysicsProgress(g8a, g8b, openTags, recent);
            _win.HomePortal.SetChemProgress(chemA, chemB, chemOpen);
            _win.HomePortal.SetMathProgress(mathA, mathB, mathOpen);
        }
        _win.TelemetryReadout = "江苏初中研学大厅 · 数学 " + (mathA + mathB) + "/42 节 · 物理 " + (g8a + g8b) + "/43 节 · 化学 " + (chemA + chemB) + "/29 节";
        BindingEngine.Flush();
    }

    public void OpenSubjectShelf(int subjectMode)
    {
        Host_PlaySound("ec-audio:stop", 0.0f);
        ActiveSubject = (subjectMode >= 0 && subjectMode <= 2) ? subjectMode : 0;
        _win.SubjectMode = ActiveSubject;
        _win.ActiveRoute = 11;
        _win.HideAllPanels();
        if (_win.PanelCourseBookshelf != null) { _win.PanelCourseBookshelf.Visibility = Visibility.Visible; }
        if (_win.BookSpreadFrame != null) { _win.BookSpreadFrame.Visibility = Visibility.Collapsed; }
        if (_win.BookShelfResumeBar != null) { _win.BookShelfResumeBar.Visibility = Visibility.Visible; }
        ConfigureCanvasBooks(ActiveSubject);
        if (_win.BookshelfCanvas != null) { _win.BookshelfCanvas.ResetToShelf(); }
        SyncShelfHeader();
        SyncShelfBreadcrumbs(false);
        _win.SyncUnifiedChrome();
        BindingEngine.Flush();
    }

    public void OpenBookDirect(int subjectMode, int bookIdx, int itemIdx)
    {
        Host_PlaySound("ec-audio:stop", 0.0f);
        ActiveSubject = (subjectMode >= 0 && subjectMode <= 2) ? subjectMode : 0;
        _win.SubjectMode = ActiveSubject;
        _win.ActiveRoute = 11;
        _currentBookCount = ActiveSubject == 0 ? 5 : 3;
        int b = bookIdx < 0 ? 0 : (bookIdx >= _currentBookCount ? 0 : bookIdx);
        ActiveBookIndex = b;
        SelectedItemIndex = itemIdx;
        _lastBook[ActiveSubject] = b;
        _lastItem[ActiveSubject] = itemIdx;

        _win.HideAllPanels();
        if (_win.PanelCourseBookshelf != null) { _win.PanelCourseBookshelf.Visibility = Visibility.Visible; }
        if (_win.BookShelfResumeBar != null) { _win.BookShelfResumeBar.Visibility = Visibility.Collapsed; }
        ConfigureCanvasBooks(ActiveSubject);
        SyncShelfHeader();
        if (_win.BookshelfCanvas != null) { _win.BookshelfCanvas.OpenBookInstant(b); }
        SyncSpreadFrameSize();
        PopulateSpread(b, SelectedItemIndex, false);
        if (_win.BookSpreadFrame != null) { _win.BookSpreadFrame.Visibility = Visibility.Visible; }
        SyncShelfBreadcrumbs(true);
        _win.SyncUnifiedChrome();
        BindingEngine.Flush();
    }

    public void RefreshActiveView()
    {
        if (_win.PanelCourseBookshelf == null || _win.PanelCourseBookshelf.Visibility != Visibility.Visible) { return; }
        ConfigureCanvasBooks(ActiveSubject);
        SyncShelfHeader();
        bool isOpen = _win.BookshelfCanvas != null && (_win.BookshelfCanvas.AnimState == 2 || _win.BookshelfCanvas.AnimState == 4);
        SyncShelfBreadcrumbs(isOpen);
        if (isOpen) { PopulateSpread(ActiveBookIndex, SelectedItemIndex, false); }
        BindingEngine.Flush();
    }

    public void ReturnFromL4ToBook()
    {
        // Infer exact subject, volume & chapter/appendix from active L4 panel
        if (_win.PanelScienceZhongkao != null && _win.PanelScienceZhongkao.Visibility == Visibility.Visible && _win.SciZhongkao != null)
        {
            if (_win.SciZhongkao.ActiveSubject == 0)
            {
                OpenBookDirect(0, 4, _win.SciZhongkao.ActiveIndex);
            }
            else
            {
                OpenBookDirect(1, 2, _win.SciZhongkao.ActiveIndex);
            }
            return;
        }
        int subj = _win.SubjectMode;
        if (subj == 2 && _win.MathG8A != null)
        {
            if (_win.MathG8A.MathTermMode == 2)
            {
                int mIdx = _win.MathG8A.ActiveCapstoneId >= 16 ? (_win.MathG8A.ActiveCapstoneId - 16) : _lastItem[2];
                OpenBookDirect(2, 2, mIdx >= 0 && mIdx < 8 ? mIdx : 0);
                return;
            }
            if (_win.MathG8A.MathTermMode == 1)
            {
                int itemB = (_win.PanelMathG8ACapstone != null && _win.PanelMathG8ACapstone.Visibility == Visibility.Visible)
                    ? 99 : (_win.MathG8A.StoreB.CurrentLesson != null ? (_win.MathG8A.StoreB.CurrentLesson.Chapter - 6) : 0);
                OpenBookDirect(2, 1, itemB);
                return;
            }
            int itemA = (_win.PanelMathG8ACapstone != null && _win.PanelMathG8ACapstone.Visibility == Visibility.Visible)
                ? 99 : (_win.MathG8A.Store.CurrentLesson != null ? (_win.MathG8A.Store.CurrentLesson.Chapter - 1) : 0);
            OpenBookDirect(2, 0, itemA);
            return;
        }
        if (subj == 1 && _win.ChemG9A != null)
        {
            if (_win.ChemG9A.ChemTermMode == 1)
            {
                int itemB = (_win.PanelChemG9ACapstone != null && _win.PanelChemG9ACapstone.Visibility == Visibility.Visible)
                    ? 99 : (_win.ChemG9A.StoreB.CurrentLesson != null ? (_win.ChemG9A.StoreB.CurrentLesson.Chapter - 6) : 0);
                OpenBookDirect(1, 1, itemB);
                return;
            }
            int itemA = (_win.PanelChemG9ACapstone != null && _win.PanelChemG9ACapstone.Visibility == Visibility.Visible)
                ? 99 : (_win.ChemG9A.Store.CurrentLesson != null ? (_win.ChemG9A.Store.CurrentLesson.Chapter - 1) : 0);
            OpenBookDirect(1, 0, itemA);
            return;
        }
        // Physics
        if (_win.TermMode == 1 && _win.G8B != null)
        {
            int itemB = (_win.PanelG8BCapstone != null && _win.PanelG8BCapstone.Visibility == Visibility.Visible)
                ? 99 : (_win.G8B.Store.CurrentLesson != null ? (_win.G8B.Store.CurrentLesson.Chapter - 6) : 0);
            OpenBookDirect(0, 1, itemB);
            return;
        }
        int secP = _win.Study != null ? _win.Study.Section : 0;
        int chP = secP < 4 ? 0 : (secP < 8 ? 1 : (secP < 13 ? 2 : (secP < 18 ? 3 : 4)));
        int itemP = (_win.PanelCapstone != null && _win.PanelCapstone.Visibility == Visibility.Visible) ? 99 : chP;
        OpenBookDirect(0, 0, itemP);
    }

    private void ResumeSubject(int subj)
    {
        if (subj == 2 && _win.MathG8A != null) { _win.MathG8A.OpenCurrentLesson(); return; }
        if (subj == 1 && _win.ChemG9A != null) { _win.ChemG9A.OpenCurrentLesson(); return; }
        if (_win.TermMode == 1 && _win.G8B != null) { _win.G8B.OpenLesson(_win.G8B.Store.Section); return; }
        if (_win.Lessons != null && _win.Study != null) { _win.Lessons.OpenLesson(_win.Study.Section); }
    }

    private void ConfigureCanvasBooks(int subj)
    {
        if (_win.BookshelfCanvas == null) { return; }
        if (subj == 0)
        {
            _currentBookCount = 5;
            int g8a = _win.Study != null ? _win.Study.PassedCount() : 0;
            int g8b = (_win.G8B != null && _win.G8B.Store != null) ? _win.G8B.Store.PassedCount() : 0;
            int bm = _lastBook[0];
            _win.BookshelfCanvas.ConfigureSubject(0, "物理", "苏科版 · 全四册 + 压轴专题册", 5);
            _win.BookshelfCanvas.SetBookSlot(0, 0, "八年级 · 同步教材", "八年级上册", "物理 · 八上", "声光热运 · 5章22节", 0, 0, g8a, 22, false, false, bm == 0);
            _win.BookshelfCanvas.SetBookSlot(1, 0, "八年级 · 同步教材", "八年级下册", "物理 · 八下", "力压浮粒 · 5章21节", 1, 1, g8b, 21, false, false, bm == 1);
            _win.BookshelfCanvas.SetBookSlot(2, 1, "九年级 · 规划教材", "九年级上册", "物理 · 九上", "机械电路 · 4章大纲", 2, 2, 0, 17, true, false, false);
            _win.BookshelfCanvas.SetBookSlot(3, 1, "九年级 · 规划教材", "九年级下册", "物理 · 九下", "电热磁能 · 4章大纲", 3, 3, 0, 15, true, false, false);
            _win.BookshelfCanvas.SetBookSlot(4, 2, "中考冲刺 · 压轴专题", "金装压轴册", "物理中考压轴", "江苏高频 · 8大专题", 4, 4, 0, 8, false, true, bm == 4);
            return;
        }
        if (subj == 1)
        {
            _currentBookCount = 3;
            int cA = (_win.ChemG9A != null && _win.ChemG9A.Store != null) ? _win.ChemG9A.Store.PassedCount() : 0;
            int cB = (_win.ChemG9A != null && _win.ChemG9A.StoreB != null) ? _win.ChemG9A.StoreB.PassedCount() : 0;
            int bm = _lastBook[1];
            _win.BookshelfCanvas.ConfigureSubject(1, "化学", "沪教版（附人教映射）· 九上下 + 压轴专题册", 3);
            _win.BookshelfCanvas.SetBookSlot(0, 1, "九年级 · 同步教材", "九年级上册", "化学 · 九上", "气水反应 · 5章16节", 5, 3, cA, 16, false, false, bm == 0);
            _win.BookshelfCanvas.SetBookSlot(1, 1, "九年级 · 同步教材", "九年级下册", "化学 · 九下", "金溶酸碱 · 4章13节", 6, 0, cB, 13, false, false, bm == 1);
            _win.BookshelfCanvas.SetBookSlot(2, 2, "中考冲刺 · 压轴专题", "金装压轴册", "化学中考压轴", "流程推断 · 8大专题", 7, 4, 0, 8, false, true, bm == 2);
            return;
        }
        // Math
        _currentBookCount = 3;
        bool rj = (_win.MathG8A != null && _win.MathG8A.MathEditionMode == 1);
        string edText = rj ? "2024 人教版（南通适配）· 八上下 + 压轴专题册" : "2024 苏科版（江苏全覆盖）· 八上下 + 压轴专题册";
        int mA = (_win.MathG8A != null && _win.MathG8A.Store != null) ? _win.MathG8A.Store.PassedCount() : 0;
        int mB = (_win.MathG8A != null && _win.MathG8A.StoreB != null) ? _win.MathG8A.StoreB.PassedCount() : 0;
        int bmM = _lastBook[2];
        _win.BookshelfCanvas.ConfigureSubject(2, "数学", edText, 3);
        _win.BookshelfCanvas.SetBookSlot(0, 0, "八年级 · 同步教材", rj ? "八上 (人教)" : "八年级上册", "数学 · 八上", "几何函数 · 5章19节", 8, 5, mA, 19, false, false, bmM == 0);
        _win.BookshelfCanvas.SetBookSlot(1, 0, "八年级 · 同步教材", rj ? "八下 (人教)" : "八年级下册", "数学 · 八下", "对称分式 · 6章23节", 9, 3, mB, 23, false, false, bmM == 1);
        _win.BookshelfCanvas.SetBookSlot(2, 2, "中考冲刺 · 压轴专题", "金装压轴册", "数学中考压轴", "二次隐圆 · 8大专题", 10, 4, 0, 8, false, true, bmM == 2);
    }

    private void SyncShelfHeader()
    {
        if (ActiveSubject == 0)
        {
            _win.ShelfSubjectTitle = "物理（苏科版）";
            int done = (_win.Study != null ? _win.Study.PassedCount() : 0) + ((_win.G8B != null && _win.G8B.Store != null) ? _win.G8B.Store.PassedCount() : 0);
            int open = CountPhysicsOpenTags();
            int pct = (int)((float)done * 100.0f / 43.0f + 0.5f);
            if (_win.BtnShelfMathEdition != null) { _win.BtnShelfMathEdition.Visibility = Visibility.Collapsed; }
            if (_win.ShelfMasteryPillText != null) { _win.ShelfMasteryPillText.Text = "物理已学 " + done + " / 43 节 (" + pct + "%)"; }
            if (_win.ShelfBookAlertDot != null) { _win.ShelfBookAlertDot.Visibility = open > 0 ? Visibility.Visible : Visibility.Collapsed; }
            if (_win.ShelfResumeTitle != null) { _win.ShelfResumeTitle.Text = BuildRecentTitle(0); }
            if (_win.ShelfResumeSub != null) { _win.ShelfResumeSub.Text = open > 0 ? ("待攻克迷思 " + open + " 项") : ("当前进度 " + pct + "%"); }
        }
        else if (ActiveSubject == 1)
        {
            _win.ShelfSubjectTitle = "化学（沪教版）";
            int done = ((_win.ChemG9A != null && _win.ChemG9A.Store != null) ? _win.ChemG9A.Store.PassedCount() : 0)
                + ((_win.ChemG9A != null && _win.ChemG9A.StoreB != null) ? _win.ChemG9A.StoreB.PassedCount() : 0);
            int open = CountChemOpenTags();
            int pct = (int)((float)done * 100.0f / 29.0f + 0.5f);
            if (_win.BtnShelfMathEdition != null) { _win.BtnShelfMathEdition.Visibility = Visibility.Collapsed; }
            if (_win.ShelfMasteryPillText != null) { _win.ShelfMasteryPillText.Text = "化学已学 " + done + " / 29 节 (" + pct + "%)"; }
            if (_win.ShelfBookAlertDot != null) { _win.ShelfBookAlertDot.Visibility = open > 0 ? Visibility.Visible : Visibility.Collapsed; }
            if (_win.ShelfResumeTitle != null) { _win.ShelfResumeTitle.Text = BuildRecentTitle(1); }
            if (_win.ShelfResumeSub != null) { _win.ShelfResumeSub.Text = open > 0 ? ("待攻克迷思 " + open + " 项") : ("当前进度 " + pct + "%"); }
        }
        else
        {
            bool rj = (_win.MathG8A != null && _win.MathG8A.MathEditionMode == 1);
            _win.ShelfSubjectTitle = rj ? "数学（2024 人教版）" : "数学（2024 苏科版）";
            int done = ((_win.MathG8A != null && _win.MathG8A.Store != null) ? _win.MathG8A.Store.PassedCount() : 0)
                + ((_win.MathG8A != null && _win.MathG8A.StoreB != null) ? _win.MathG8A.StoreB.PassedCount() : 0);
            int open = CountMathOpenTags();
            int pct = (int)((float)done * 100.0f / 42.0f + 0.5f);
            if (_win.BtnShelfMathEdition != null) { _win.BtnShelfMathEdition.Visibility = Visibility.Visible; }
            if (_win.ShelfMasteryPillText != null) { _win.ShelfMasteryPillText.Text = "数学已学 " + done + " / 42 节 (" + pct + "%)"; }
            if (_win.ShelfBookAlertDot != null) { _win.ShelfBookAlertDot.Visibility = open > 0 ? Visibility.Visible : Visibility.Collapsed; }
            if (_win.ShelfResumeTitle != null) { _win.ShelfResumeTitle.Text = BuildRecentTitle(2); }
            if (_win.ShelfResumeSub != null) { _win.ShelfResumeSub.Text = open > 0 ? ("待攻克迷思 " + open + " 项") : ("当前进度 " + pct + "%"); }
        }
    }

    public string BookDisplayName(int subj, int bookIdx)
    {
        if (subj == 0)
        {
            if (bookIdx == 0) { return "八年级上册"; }
            if (bookIdx == 1) { return "八年级下册"; }
            if (bookIdx == 2) { return "九年级上册"; }
            if (bookIdx == 3) { return "九年级下册"; }
            return "中考压轴专题册";
        }
        if (subj == 1)
        {
            if (bookIdx == 0) { return "九年级上册"; }
            if (bookIdx == 1) { return "九年级下册"; }
            return "中考压轴专题册";
        }
        if (bookIdx == 0) { return "八年级上册"; }
        if (bookIdx == 1) { return "八年级下册"; }
        return "中考压轴专题册";
    }

    private string BookShortTab(int subj, int bookIdx)
    {
        if (subj == 0)
        {
            if (bookIdx == 0) { return "八上"; }
            if (bookIdx == 1) { return "八下"; }
            if (bookIdx == 2) { return "九上"; }
            if (bookIdx == 3) { return "九下"; }
            return "压轴";
        }
        if (subj == 1)
        {
            if (bookIdx == 0) { return "九上"; }
            if (bookIdx == 1) { return "九下"; }
            return "压轴";
        }
        if (bookIdx == 0) { return "八上"; }
        if (bookIdx == 1) { return "八下"; }
        return "压轴";
    }

    private void SyncShelfBreadcrumbs(bool bookOpen)
    {
        if (_win.ShelfCrumbBookWrap != null) { _win.ShelfCrumbBookWrap.Visibility = bookOpen ? Visibility.Visible : Visibility.Collapsed; }
        if (bookOpen && _win.ShelfCrumbBookTitle != null)
        {
            _win.ShelfCrumbBookTitle.Text = BookDisplayName(ActiveSubject, ActiveBookIndex);
        }
    }

    private void FlipBook(int delta)
    {
        int next = ActiveBookIndex + delta;
        if (next < 0 || next >= _currentBookCount) { return; }
        ActiveBookIndex = next;
        SelectedItemIndex = 0;
        _lastBook[ActiveSubject] = next;
        _lastItem[ActiveSubject] = 0;
        if (_win.BookshelfCanvas != null) { _win.BookshelfCanvas.SwitchBookWithFlip(next); }
        SyncShelfBreadcrumbs(true);
        PopulateSpread(next, 0, true);
        BindingEngine.Flush();
    }

    private void SelectItem(int itemIdx)
    {
        SelectedItemIndex = itemIdx;
        _lastItem[ActiveSubject] = itemIdx;
        if (_win.BookshelfCanvas != null) { _win.BookshelfCanvas.TriggerChapterPageFlash(); }
        PopulateSpread(ActiveBookIndex, itemIdx, false);
        BindingEngine.Flush();
    }

    private bool IsZhongkaoBook(int subj, int bookIdx)
    {
        if (subj == 0 && bookIdx == 4) { return true; }
        if (subj == 1 && bookIdx == 2) { return true; }
        if (subj == 2 && bookIdx == 2) { return true; }
        return false;
    }

    private void SetChapterRowVisible(Grid row, Border sel, Border bar, bool vis, bool selected, int accentKind)
    {
        if (row != null) { row.Visibility = vis ? Visibility.Visible : Visibility.Collapsed; }
        if (sel != null) { sel.Visibility = (vis && selected) ? Visibility.Visible : Visibility.Collapsed; }
        if (bar != null) { bar.Visibility = (vis && selected) ? Visibility.Visible : Visibility.Collapsed; }
    }

    private void SetSecItem(Border wrap, TextBlock txt, Button btn, bool vis, string label, bool enabled)
    {
        if (wrap != null) { wrap.Visibility = vis ? Visibility.Visible : Visibility.Collapsed; }
        if (txt != null) { txt.Text = vis ? label : ""; }
        if (btn != null) { btn.IsEnabled = enabled; }
    }

    private void HideAllSecItems()
    {
        SetSecItem(_win.BookSecWrap0, _win.BookSecText0, _win.BtnBookSec0, false, "", false);
        SetSecItem(_win.BookSecWrap1, _win.BookSecText1, _win.BtnBookSec1, false, "", false);
        SetSecItem(_win.BookSecWrap2, _win.BookSecText2, _win.BtnBookSec2, false, "", false);
        SetSecItem(_win.BookSecWrap3, _win.BookSecText3, _win.BtnBookSec3, false, "", false);
        SetSecItem(_win.BookSecWrap4, _win.BookSecText4, _win.BtnBookSec4, false, "", false);
        SetSecItem(_win.BookSecWrap5, _win.BookSecText5, _win.BtnBookSec5, false, "", false);
        SetSecItem(_win.BookSecWrap6, _win.BookSecText6, _win.BtnBookSec6, false, "", false);
        SetSecItem(_win.BookSecWrap7, _win.BookSecText7, _win.BtnBookSec7, false, "", false);
        SetSecItem(_win.BookSecWrap8, _win.BookSecText8, _win.BtnBookSec8, false, "", false);
    }

    private void SetSecItemAt(int slot, string label, bool enabled)
    {
        if (slot == 0) { SetSecItem(_win.BookSecWrap0, _win.BookSecText0, _win.BtnBookSec0, true, label, enabled); }
        else if (slot == 1) { SetSecItem(_win.BookSecWrap1, _win.BookSecText1, _win.BtnBookSec1, true, label, enabled); }
        else if (slot == 2) { SetSecItem(_win.BookSecWrap2, _win.BookSecText2, _win.BtnBookSec2, true, label, enabled); }
        else if (slot == 3) { SetSecItem(_win.BookSecWrap3, _win.BookSecText3, _win.BtnBookSec3, true, label, enabled); }
        else if (slot == 4) { SetSecItem(_win.BookSecWrap4, _win.BookSecText4, _win.BtnBookSec4, true, label, enabled); }
        else if (slot == 5) { SetSecItem(_win.BookSecWrap5, _win.BookSecText5, _win.BtnBookSec5, true, label, enabled); }
        else if (slot == 6) { SetSecItem(_win.BookSecWrap6, _win.BookSecText6, _win.BtnBookSec6, true, label, enabled); }
        else if (slot == 7) { SetSecItem(_win.BookSecWrap7, _win.BookSecText7, _win.BtnBookSec7, true, label, enabled); }
        else if (slot == 8) { SetSecItem(_win.BookSecWrap8, _win.BookSecText8, _win.BtnBookSec8, true, label, enabled); }
    }

    private void SetLeftRowState(int idx, bool vis, bool selected, string label)
    {
        if (idx == 0) { _win.BookChLabel0 = label; SetChapterRowVisible(_win.BookChRow0, _win.BookChSel0, _win.BookChBar0, vis, selected, 0); }
        else if (idx == 1) { _win.BookChLabel1 = label; SetChapterRowVisible(_win.BookChRow1, _win.BookChSel1, _win.BookChBar1, vis, selected, 0); }
        else if (idx == 2) { _win.BookChLabel2 = label; SetChapterRowVisible(_win.BookChRow2, _win.BookChSel2, _win.BookChBar2, vis, selected, 0); }
        else if (idx == 3) { _win.BookChLabel3 = label; SetChapterRowVisible(_win.BookChRow3, _win.BookChSel3, _win.BookChBar3, vis, selected, 0); }
        else if (idx == 4) { _win.BookChLabel4 = label; SetChapterRowVisible(_win.BookChRow4, _win.BookChSel4, _win.BookChBar4, vis, selected, 0); }
        else if (idx == 5) { _win.BookChLabel5 = label; SetChapterRowVisible(_win.BookChRow5, _win.BookChSel5, _win.BookChBar5, vis, selected, 0); }
        else if (idx == 6) { _win.BookChLabel6 = label; SetChapterRowVisible(_win.BookChRow6, _win.BookChSel6, _win.BookChBar6, vis, selected, 0); }
        else if (idx == 7) { _win.BookChLabel7 = label; SetChapterRowVisible(_win.BookChRow7, _win.BookChSel7, _win.BookChBar7, vis, selected, 0); }
    }

    private void PopulateSpread(int bookIdx, int itemIdx, bool resetItemIfInvalid)
    {
        // Prev/Next outer volume edge tabs
        if (_win.BtnBookPrev != null)
        {
            bool hasPrev = bookIdx > 0;
            _win.BtnBookPrev.Visibility = hasPrev ? Visibility.Visible : Visibility.Collapsed;
            _win.BookPrevLabel = hasPrev ? ("‹\n" + BookShortTab(ActiveSubject, bookIdx - 1)) : "";
        }
        if (_win.BtnBookNext != null)
        {
            bool hasNext = bookIdx + 1 < _currentBookCount;
            _win.BtnBookNext.Visibility = hasNext ? Visibility.Visible : Visibility.Collapsed;
            _win.BookNextLabel = hasNext ? (BookShortTab(ActiveSubject, bookIdx + 1) + "\n›") : "";
        }

        HideAllSecItems();
        if (IsZhongkaoBook(ActiveSubject, bookIdx))
        {
            PopulateZhongkaoSpread(ActiveSubject, itemIdx >= 0 && itemIdx < 8 ? itemIdx : 0);
            return;
        }
        if (_win.BookZhongkaoStemBox != null) { _win.BookZhongkaoStemBox.Visibility = Visibility.Collapsed; }
        if (_win.BookRightListHeader != null) { _win.BookRightListHeader.Visibility = Visibility.Visible; }
        if (_win.BookRightItemsList != null) { _win.BookRightItemsList.Visibility = Visibility.Visible; }

        if (ActiveSubject == 0) { PopulatePhysicsBookSpread(bookIdx, itemIdx); }
        else if (ActiveSubject == 1) { PopulateChemBookSpread(bookIdx, itemIdx); }
        else { PopulateMathBookSpread(bookIdx, itemIdx); }
    }

    private void PopulateZhongkaoSpread(int subj, int topicIdx)
    {
        SelectedItemIndex = topicIdx;
        if (_win.BookAppendixDivider != null) { _win.BookAppendixDivider.Visibility = Visibility.Collapsed; }
        if (_win.BookAppendixRow != null) { _win.BookAppendixRow.Visibility = Visibility.Collapsed; }
        if (_win.BookRightListHeader != null) { _win.BookRightListHeader.Visibility = Visibility.Collapsed; }
        if (_win.BookRightItemsList != null) { _win.BookRightItemsList.Visibility = Visibility.Collapsed; }
        if (_win.BookZhongkaoStemBox != null) { _win.BookZhongkaoStemBox.Visibility = Visibility.Visible; }

        string sName = subj == 0 ? "物理" : (subj == 1 ? "化学" : "数学");
        if (_win.BookLeftEdition != null) { _win.BookLeftEdition.Text = "金装压轴专题册 · 江苏中考冲刺"; }
        if (_win.BookLeftTitle != null) { _win.BookLeftTitle.Text = sName + "中考压轴"; }
        if (_win.BookLeftSummary != null) { _win.BookLeftSummary.Text = "精选江苏高频 8 大压轴母模型 · 含变式核验与复盘笔记"; }

        int i = 0;
        while (i < 8)
        {
            string lbl = "";
            if (subj == 0) { lbl = _phyZk[i].Code + "  " + _phyZk[i].Title; }
            else if (subj == 1) { lbl = _chemZk[i].Code + "  " + _chemZk[i].Title; }
            else
            {
                MathCapstoneModel zm = MathCapstoneModel.ForGrade9(i);
                lbl = zm.CoachId + "  " + ShortenMathZkTitle(zm.Title);
            }
            SetLeftRowState(i, true, i == topicIdx, lbl);
            i = i + 1;
        }

        string code = "";
        string title = "";
        string tag = "";
        string stem = "";
        string note = "";
        if (subj == 0)
        {
            PhysicsZhongkaoModel pm = _phyZk[topicIdx];
            code = pm.Code; title = pm.Title; tag = pm.ExamTag; stem = pm.ProblemStem;
            note = (_win.SciZhongkao != null) ? _win.SciZhongkao.PhysicsNotes[topicIdx] : "";
        }
        else if (subj == 1)
        {
            ChemZhongkaoModel cm = _chemZk[topicIdx];
            code = cm.Code; title = cm.Title; tag = cm.ExamTag; stem = cm.ProblemStem;
            note = (_win.SciZhongkao != null) ? _win.SciZhongkao.ChemNotes[topicIdx] : "";
        }
        else
        {
            MathCapstoneModel mm = MathCapstoneModel.ForGrade9(topicIdx);
            code = mm.CoachId; title = mm.Title; tag = mm.ExamTag; stem = mm.ProblemStem;
            note = (_win.MathG8A != null) ? _win.MathG8A.Grade9Notes[topicIdx] : "";
        }

        if (_win.BookRightTag != null) { _win.BookRightTag.Text = code + " · 江苏中考压轴"; }
        if (_win.BookRightTitle != null) { _win.BookRightTitle.Text = title; }
        if (_win.BookMasteryGauge != null) { _win.BookMasteryGauge.SetValue(note.Length > 0 ? 100 : 0, 5); }
        if (_win.BookRightBadge != null) { _win.BookRightBadge.Text = note.Length > 0 ? "已写复盘笔记" : "待攻克 · 金装专题"; }
        if (_win.BookRightProgress != null) { _win.BookRightProgress.Text = "第 " + (topicIdx + 1) + " / 8 专题"; }
        if (_win.BookRightDesc != null) { _win.BookRightDesc.Text = "包含审题译码、模型构造、满分规范步骤与高频避坑红线。"; }
        if (_win.BookRightCue != null) { _win.BookRightCue.Text = tag; }
        if (_win.BookZhongkaoStem != null) { _win.BookZhongkaoStem.Text = stem; }
        if (_win.BookZhongkaoNoteStatus != null) { _win.BookZhongkaoNoteStatus.Text = note.Length > 0 ? ("已保存笔记：" + note.Length + " 字") : "暂无复盘笔记，可在精讲台内记录。"; }

        _win.BookLaunchPrimaryLabel = "进入专题精讲 →";
        _win.BookLaunchSecondaryLabel = subj == 2 ? "打开专属教练台" : "进入关联实验台";
        if (_win.BtnBookLaunchPrimary != null) { _win.BtnBookLaunchPrimary.IsEnabled = true; }
        if (_win.BtnBookLaunchSecondary != null) { _win.BtnBookLaunchSecondary.IsEnabled = true; }
    }

    private string ShortenMathZkTitle(string full)
    {
        int dot = full.IndexOf("·");
        if (dot >= 0 && dot + 1 < full.Length) { return full.Substring(dot + 1).Trim(); }
        return full;
    }

    private void PopulatePhysicsBookSpread(int bookIdx, int itemIdx)
    {
        bool locked = (bookIdx == 2 || bookIdx == 3);
        int chCount = (bookIdx < 2) ? 5 : 4;
        int baseCh = bookIdx == 0 ? 0 : (bookIdx == 1 ? 5 : (bookIdx == 2 ? 10 : 14));
        int validItem = (itemIdx == 99 && !locked) ? 99 : ((itemIdx >= 0 && itemIdx < chCount) ? itemIdx : 0);
        SelectedItemIndex = validItem;

        string semName = BookDisplayName(0, bookIdx);
        if (_win.BookLeftEdition != null) { _win.BookLeftEdition.Text = locked ? "苏科版 · 规划待开放" : "苏科版 · 江苏新课标"; }
        if (_win.BookLeftTitle != null) { _win.BookLeftTitle.Text = "物理 · " + semName; }
        int bookPassed = bookIdx == 0 ? (_win.Study != null ? _win.Study.PassedCount() : 0)
            : (bookIdx == 1 ? ((_win.G8B != null && _win.G8B.Store != null) ? _win.G8B.Store.PassedCount() : 0) : 0);
        int bookTotal = bookIdx == 0 ? 22 : (bookIdx == 1 ? 21 : (bookIdx == 2 ? 17 : 15));
        if (_win.BookLeftSummary != null)
        {
            _win.BookLeftSummary.Text = locked ? ("共 " + chCount + " 章大纲 · 课程与电路/机械求解器筹备中")
                : ("共 " + chCount + " 章 " + bookTotal + " 节 · 已掌握 " + bookPassed + "/" + bookTotal + " 节");
        }

        int i = 0;
        while (i < 8)
        {
            if (i < chCount)
            {
                int chIdx = baseCh + i;
                int[] m = new int[3];
                PhysicsChapterMetrics(chIdx, m);
                string nm = PhysicsKnowledgeTreeCanvas.ChapterShortName(chIdx);
                string prefix = m[0] == 2 ? "✓ " : (m[0] == 1 ? "◐ " : (m[0] == 3 ? "○ " : "○ "));
                string tail = locked ? "" : ("  (" + m[1] + "/" + m[2] + ")");
                SetLeftRowState(i, true, validItem == i, prefix + (chIdx + 1) + ". " + nm + tail);
            }
            else
            {
                SetLeftRowState(i, false, false, "");
            }
            i = i + 1;
        }

        // Appendix row (only unlocked semesters)
        if (_win.BookAppendixDivider != null) { _win.BookAppendixDivider.Visibility = locked ? Visibility.Collapsed : Visibility.Visible; }
        if (_win.BookAppendixRow != null) { _win.BookAppendixRow.Visibility = locked ? Visibility.Collapsed : Visibility.Visible; }
        if (_win.BookAppendixSel != null) { _win.BookAppendixSel.Visibility = (!locked && validItem == 99) ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.BookAppendixBar != null) { _win.BookAppendixBar.Visibility = (!locked && validItem == 99) ? Visibility.Visible : Visibility.Collapsed; }
        _win.BookAppendixLabel = "★ 附录 · 进阶与跨学科实践 (9项)";

        if (validItem == 99 && !locked)
        {
            if (_win.BookRightTag != null) { _win.BookRightTag.Text = semName + " · 附录专题"; }
            if (_win.BookRightTitle != null) { _win.BookRightTitle.Text = "进阶探究与跨学科实践"; }
            if (_win.BookMasteryGauge != null) { _win.BookMasteryGauge.SetValue(0, 5); }
            if (_win.BookRightBadge != null) { _win.BookRightBadge.Text = "共 9 项拓展实践"; }
            if (_win.BookRightProgress != null) { _win.BookRightProgress.Text = "9 项任务"; }
            if (_win.BookRightDesc != null) { _win.BookRightDesc.Text = "包含引言科学探究、各章重难点进阶反证与生活跨学科制作。"; }
            if (_win.BookRightCue != null) { _win.BookRightCue.Text = "点击下方任意一项可直接进入对应进阶实践台。"; }
            if (_win.BookRightListHeader != null) { _win.BookRightListHeader.Text = "附录项目列表（点击直达）"; }
            int capDone = 0;
            i = 0;
            while (i < 9)
            {
                string[] cap = bookIdx == 0 ? G8ACapstone.At(i) : G8BCapstone.At(i);
                string ev = bookIdx == 0 ? (_win.Study != null ? _win.Study.CapstoneEvidence[i] : "") : (_win.G8B != null && _win.G8B.Store != null ? _win.G8B.Store.CapstoneEvidence[i] : "");
                if (ev != "") { capDone = capDone + 1; }
                SetSecItemAt(i, (ev != "" ? "✓ " : "") + cap[0] + " · " + cap[1], true);
                i = i + 1;
            }
            int capPct = (int)((float)capDone * 100.0f / 9.0f + 0.5f);
            if (_win.BookMasteryGauge != null) { _win.BookMasteryGauge.SetValue(capPct, 5); }
            if (_win.BookRightProgress != null) { _win.BookRightProgress.Text = capDone + " / 9 项已记录"; }
            _win.BookLaunchPrimaryLabel = "进入第 1 项实践 →";
            _win.BookLaunchSecondaryLabel = "合上返回书架";
            if (_win.BtnBookLaunchPrimary != null) { _win.BtnBookLaunchPrimary.IsEnabled = true; }
            if (_win.BtnBookLaunchSecondary != null) { _win.BtnBookLaunchSecondary.IsEnabled = true; }
            return;
        }

        int selCh = baseCh + validItem;
        int[] cm = new int[3];
        PhysicsChapterMetrics(selCh, cm);
        int pct = cm[2] > 0 ? (int)((float)cm[1] * 100.0f / (float)cm[2] + 0.5f) : 0;
        if (_win.BookRightTag != null) { _win.BookRightTag.Text = semName + " · 第 " + (selCh + 1) + " 章"; }
        if (_win.BookRightTitle != null) { _win.BookRightTitle.Text = PhysicsKnowledgeTreeCanvas.ChapterShortName(selCh); }
        if (_win.BookMasteryGauge != null) { _win.BookMasteryGauge.SetValue(pct, bookIdx == 0 ? 0 : (bookIdx == 1 ? 2 : (bookIdx == 2 ? 3 : 4))); }
        if (_win.BookRightBadge != null)
        {
            _win.BookRightBadge.Text = locked ? "规划中 · 敬请期待" : (cm[0] == 2 ? "已全部掌握" : (cm[0] == 1 ? "学习中 · 进行中" : "未学习 · 待开启"));
        }
        if (_win.BookRightProgress != null) { _win.BookRightProgress.Text = locked ? ("预计 " + cm[2] + " 节") : (cm[1] + " / " + cm[2] + " 节"); }
        if (_win.BookRightDesc != null)
        {
            _win.BookRightDesc.Text = locked ? "本章为九年级同步规划大纲，动态电路与力学求解器将在下一阶段开放。"
                : (cm[0] == 2 ? "本章全部同步课已通关！可随时重温实验或挑战附录进阶。"
                : "点击下方任一小节进入同步课程，或开启本章专属互动实验台。");
        }
        if (_win.BookRightCue != null) { _win.BookRightCue.Text = PhysicsMathCue(selCh); }
        if (_win.BookRightListHeader != null) { _win.BookRightListHeader.Text = locked ? "本章节大纲预告" : "本章节同步小节（点击直达）"; }

        if (locked)
        {
            string[] parts = PhysicsLockedSections(selCh).Split(" · ");
            i = 0;
            while (i < parts.Length && i < 9)
            {
                SetSecItemAt(i, parts[i], false);
                i = i + 1;
            }
            _win.BookLaunchPrimaryLabel = "敬请期待（规划中）";
            _win.BookLaunchSecondaryLabel = "合上返回书架";
            if (_win.BtnBookLaunchPrimary != null) { _win.BtnBookLaunchPrimary.IsEnabled = false; }
            if (_win.BtnBookLaunchSecondary != null) { _win.BtnBookLaunchSecondary.IsEnabled = true; }
            return;
        }

        int start = bookIdx == 0 ? PhysicsG8AStart(selCh) : PhysicsG8BStart(selCh);
        int len = bookIdx == 0 ? PhysicsG8ALen(selCh) : PhysicsG8BLen(selCh);
        i = 0;
        while (i < len && i < 9)
        {
            int sec = start + i;
            bool done = bookIdx == 0 ? (_win.Study != null && _win.Study.Phase[sec] == 3)
                : (_win.G8B != null && _win.G8B.Store != null && _win.G8B.Store.Phase[sec] == 3);
            string title = bookIdx == 0 ? (FallLesson.At(sec) != null ? FallLesson.At(sec).Title : "")
                : (SpringLesson.At(sec) != null ? SpringLesson.At(sec).Title : "");
            SetSecItemAt(i, (done ? "✓  " : "○  ") + title, true);
            i = i + 1;
        }
        _win.BookLaunchPrimaryLabel = "进入同步课程 →";
        _win.BookLaunchSecondaryLabel = "进入互动实验台";
        if (_win.BtnBookLaunchPrimary != null) { _win.BtnBookLaunchPrimary.IsEnabled = true; }
        if (_win.BtnBookLaunchSecondary != null) { _win.BtnBookLaunchSecondary.IsEnabled = true; }
    }

    private void PopulateChemBookSpread(int bookIdx, int itemIdx)
    {
        int chCount = bookIdx == 0 ? 5 : 4;
        int validItem = itemIdx == 99 ? 99 : ((itemIdx >= 0 && itemIdx < chCount) ? itemIdx : 0);
        SelectedItemIndex = validItem;
        string semName = BookDisplayName(1, bookIdx);
        int passedTot = bookIdx == 0
            ? ((_win.ChemG9A != null && _win.ChemG9A.Store != null) ? _win.ChemG9A.Store.PassedCount() : 0)
            : ((_win.ChemG9A != null && _win.ChemG9A.StoreB != null) ? _win.ChemG9A.StoreB.PassedCount() : 0);
        int totalSec = bookIdx == 0 ? 16 : 13;
        int appCount = bookIdx == 0 ? 9 : 6;

        if (_win.BookLeftEdition != null) { _win.BookLeftEdition.Text = "沪教版（附人教映射）· 江苏新课标"; }
        if (_win.BookLeftTitle != null) { _win.BookLeftTitle.Text = "化学 · " + semName; }
        if (_win.BookLeftSummary != null) { _win.BookLeftSummary.Text = "共 " + chCount + " 章 " + totalSec + " 节 · 已掌握 " + passedTot + "/" + totalSec + " 节"; }

        int i = 0;
        while (i < 8)
        {
            if (i < chCount)
            {
                int chNum = bookIdx == 0 ? (i + 1) : (i + 6);
                int start = ChemStart(bookIdx, i);
                int len = ChemLen(bookIdx, i);
                int p = ChemChapterPassed(bookIdx, start, len);
                string prefix = p >= len ? "✓ " : (p > 0 ? "◐ " : "○ ");
                SetLeftRowState(i, true, validItem == i, prefix + chNum + ". " + ChemChapterName(chNum) + "  (" + p + "/" + len + ")");
            }
            else { SetLeftRowState(i, false, false, ""); }
            i = i + 1;
        }

        if (_win.BookAppendixDivider != null) { _win.BookAppendixDivider.Visibility = Visibility.Visible; }
        if (_win.BookAppendixRow != null) { _win.BookAppendixRow.Visibility = Visibility.Visible; }
        if (_win.BookAppendixSel != null) { _win.BookAppendixSel.Visibility = validItem == 99 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.BookAppendixBar != null) { _win.BookAppendixBar.Visibility = validItem == 99 ? Visibility.Visible : Visibility.Collapsed; }
        _win.BookAppendixLabel = "★ 附录 · 进阶与跨学科实践 (" + appCount + "项)";

        if (validItem == 99)
        {
            if (_win.BookRightTag != null) { _win.BookRightTag.Text = semName + " · 附录专题"; }
            if (_win.BookRightTitle != null) { _win.BookRightTitle.Text = "进阶探究与跨学科实践"; }
            if (_win.BookMasteryGauge != null) { _win.BookMasteryGauge.SetValue(0, 5); }
            if (_win.BookRightBadge != null) { _win.BookRightBadge.Text = "共 " + appCount + " 项实验实践"; }
            if (_win.BookRightProgress != null) { _win.BookRightProgress.Text = appCount + " 项任务"; }
            if (_win.BookRightDesc != null) { _win.BookRightDesc.Text = "覆盖误差分析、装置故障排查与低碳/水质/除杂等跨学科实践。"; }
            if (_win.BookRightCue != null) { _win.BookRightCue.Text = "点击下方任意一项可直接进入对应实践页。"; }
            if (_win.BookRightListHeader != null) { _win.BookRightListHeader.Text = "附录项目列表（点击直达）"; }
            i = 0;
            while (i < appCount)
            {
                SetSecItemAt(i, ChemCapstoneLabel(bookIdx, i), true);
                i = i + 1;
            }
            _win.BookLaunchPrimaryLabel = "进入第 1 项实践 →";
            _win.BookLaunchSecondaryLabel = "合上返回书架";
            if (_win.BtnBookLaunchPrimary != null) { _win.BtnBookLaunchPrimary.IsEnabled = true; }
            if (_win.BtnBookLaunchSecondary != null) { _win.BtnBookLaunchSecondary.IsEnabled = true; }
            return;
        }

        int selChNum = bookIdx == 0 ? (validItem + 1) : (validItem + 6);
        int cStart = ChemStart(bookIdx, validItem);
        int cLen = ChemLen(bookIdx, validItem);
        int cPassed = ChemChapterPassed(bookIdx, cStart, cLen);
        int pct = cLen > 0 ? (int)((float)cPassed * 100.0f / (float)cLen + 0.5f) : 0;

        if (_win.BookRightTag != null) { _win.BookRightTag.Text = semName + " · 第 " + selChNum + " 章"; }
        if (_win.BookRightTitle != null) { _win.BookRightTitle.Text = ChemChapterName(selChNum); }
        if (_win.BookMasteryGauge != null) { _win.BookMasteryGauge.SetValue(pct, bookIdx == 0 ? 4 : 0); }
        if (_win.BookRightBadge != null) { _win.BookRightBadge.Text = cPassed >= cLen ? "已全部掌握" : (cPassed > 0 ? "学习中 · 进行中" : "未学习 · 待开启"); }
        if (_win.BookRightProgress != null) { _win.BookRightProgress.Text = cPassed + " / " + cLen + " 节"; }
        if (_win.BookRightDesc != null) { _win.BookRightDesc.Text = "宏观现象、微观粒子与化学符号三重表征联动教学。"; }
        if (_win.BookRightCue != null) { _win.BookRightCue.Text = ChemChapterCue(selChNum); }
        if (_win.BookRightListHeader != null) { _win.BookRightListHeader.Text = "本章节同步小节（点击直达）"; }

        i = 0;
        while (i < cLen && i < 9)
        {
            int sec = cStart + i;
            bool done = bookIdx == 0
                ? (_win.ChemG9A != null && _win.ChemG9A.Store != null && _win.ChemG9A.Store.Phase[sec] == 3)
                : (_win.ChemG9A != null && _win.ChemG9A.StoreB != null && _win.ChemG9A.StoreB.Phase[sec] == 3);
            string title = bookIdx == 0
                ? (ChemFallLesson.At(sec) != null ? ChemFallLesson.At(sec).Title : "")
                : (ChemSpringLesson.At(sec) != null ? ChemSpringLesson.At(sec).Title : "");
            SetSecItemAt(i, (done ? "✓  " : "○  ") + title, true);
            i = i + 1;
        }
        _win.BookLaunchPrimaryLabel = "进入同步课程 →";
        _win.BookLaunchSecondaryLabel = "进入化学实验台";
        if (_win.BtnBookLaunchPrimary != null) { _win.BtnBookLaunchPrimary.IsEnabled = true; }
        if (_win.BtnBookLaunchSecondary != null) { _win.BtnBookLaunchSecondary.IsEnabled = true; }
    }

    private void PopulateMathBookSpread(int bookIdx, int itemIdx)
    {
        bool rj = (_win.MathG8A != null && _win.MathG8A.MathEditionMode == 1);
        int chCount = bookIdx == 0 ? 5 : 6;
        int validItem = itemIdx == 99 ? 99 : ((itemIdx >= 0 && itemIdx < chCount) ? itemIdx : 0);
        SelectedItemIndex = validItem;
        string semName = BookDisplayName(2, bookIdx);
        int passedTot = bookIdx == 0
            ? ((_win.MathG8A != null && _win.MathG8A.Store != null) ? _win.MathG8A.Store.PassedCount() : 0)
            : ((_win.MathG8A != null && _win.MathG8A.StoreB != null) ? _win.MathG8A.StoreB.PassedCount() : 0);
        int totalSec = bookIdx == 0 ? 19 : 23;
        int appCount = bookIdx == 0 ? 9 : 6;

        if (_win.BookLeftEdition != null) { _win.BookLeftEdition.Text = rj ? "2024 人教版（南通适配）· 同步目录" : "2024 苏科版（江苏全覆盖）· 同步目录"; }
        if (_win.BookLeftTitle != null) { _win.BookLeftTitle.Text = "数学 · " + semName; }
        if (_win.BookLeftSummary != null) { _win.BookLeftSummary.Text = "共 " + chCount + " 章 " + totalSec + " 节 · 已掌握 " + passedTot + "/" + totalSec + " 节"; }

        int i = 0;
        while (i < 8)
        {
            if (i < chCount)
            {
                int chNum = bookIdx == 0 ? (i + 1) : (i + 6);
                int start = MathStart(bookIdx, i);
                int len = MathLen(bookIdx, i);
                int p = MathChapterPassed(bookIdx, start, len);
                string prefix = p >= len ? "✓ " : (p > 0 ? "◐ " : "○ ");
                SetLeftRowState(i, true, validItem == i, prefix + MathChapterName(chNum, rj) + "  (" + p + "/" + len + ")");
            }
            else { SetLeftRowState(i, false, false, ""); }
            i = i + 1;
        }

        if (_win.BookAppendixDivider != null) { _win.BookAppendixDivider.Visibility = Visibility.Visible; }
        if (_win.BookAppendixRow != null) { _win.BookAppendixRow.Visibility = Visibility.Visible; }
        if (_win.BookAppendixSel != null) { _win.BookAppendixSel.Visibility = validItem == 99 ? Visibility.Visible : Visibility.Collapsed; }
        if (_win.BookAppendixBar != null) { _win.BookAppendixBar.Visibility = validItem == 99 ? Visibility.Visible : Visibility.Collapsed; }
        _win.BookAppendixLabel = "★ 附录 · 江苏压轴模型与跨学科 (" + appCount + "项)";

        if (validItem == 99)
        {
            if (_win.BookRightTag != null) { _win.BookRightTag.Text = semName + " · 附录专题"; }
            if (_win.BookRightTitle != null) { _win.BookRightTitle.Text = bookIdx == 0 ? "江苏八上压轴模型与跨学科" : "江苏八下高频压轴模型"; }
            if (_win.BookMasteryGauge != null) { _win.BookMasteryGauge.SetValue(0, 5); }
            if (_win.BookRightBadge != null) { _win.BookRightBadge.Text = "共 " + appCount + " 项压轴模型"; }
            if (_win.BookRightProgress != null) { _win.BookRightProgress.Text = appCount + " 项模型"; }
            if (_win.BookRightDesc != null) { _win.BookRightDesc.Text = "精选本学期高频几何辅助线、函数交点与物理跨学科建模专题。"; }
            if (_win.BookRightCue != null) { _win.BookRightCue.Text = "点击下方任一模型即可进入压轴四步精讲。"; }
            if (_win.BookRightListHeader != null) { _win.BookRightListHeader.Text = "附录压轴模型列表（点击直达）"; }
            i = 0;
            while (i < appCount)
            {
                MathCapstoneModel m = bookIdx == 0 ? MathCapstoneModel.ForFall(i) : MathCapstoneModel.ForSpring(i);
                SetSecItemAt(i, m.CoachId + " · " + ShortenMathZkTitle(m.Title), true);
                i = i + 1;
            }
            _win.BookLaunchPrimaryLabel = "进入第 1 项压轴模型 →";
            _win.BookLaunchSecondaryLabel = "合上返回书架";
            if (_win.BtnBookLaunchPrimary != null) { _win.BtnBookLaunchPrimary.IsEnabled = true; }
            if (_win.BtnBookLaunchSecondary != null) { _win.BtnBookLaunchSecondary.IsEnabled = true; }
            return;
        }

        int selChNum = bookIdx == 0 ? (validItem + 1) : (validItem + 6);
        int cStart = MathStart(bookIdx, validItem);
        int cLen = MathLen(bookIdx, validItem);
        int cPassed = MathChapterPassed(bookIdx, cStart, cLen);
        int pct = cLen > 0 ? (int)((float)cPassed * 100.0f / (float)cLen + 0.5f) : 0;

        if (_win.BookRightTag != null) { _win.BookRightTag.Text = semName + " · " + (rj ? "人教对应单元" : ("第 " + selChNum + " 章")); }
        if (_win.BookRightTitle != null) { _win.BookRightTitle.Text = MathChapterName(selChNum, rj); }
        if (_win.BookMasteryGauge != null) { _win.BookMasteryGauge.SetValue(pct, bookIdx == 0 ? 0 : 4); }
        if (_win.BookRightBadge != null) { _win.BookRightBadge.Text = cPassed >= cLen ? "已全部掌握" : (cPassed > 0 ? "学习中 · 进行中" : "未学习 · 待开启"); }
        if (_win.BookRightProgress != null) { _win.BookRightProgress.Text = cPassed + " / " + cLen + " 节"; }
        if (_win.BookRightDesc != null) { _win.BookRightDesc.Text = "数形结合动态画板 + 严谨步骤校验与迷思反例教学。"; }
        if (_win.BookRightCue != null) { _win.BookRightCue.Text = MathChapterCue(selChNum); }
        if (_win.BookRightListHeader != null) { _win.BookRightListHeader.Text = "本章节同步小节（点击直达）"; }

        i = 0;
        while (i < cLen && i < 9)
        {
            int sec = cStart + i;
            bool done = bookIdx == 0
                ? (_win.MathG8A != null && _win.MathG8A.Store != null && _win.MathG8A.Store.Phase[sec] == 3)
                : (_win.MathG8A != null && _win.MathG8A.StoreB != null && _win.MathG8A.StoreB.Phase[sec] == 3);
            string rawTitle = "";
            if (bookIdx == 0)
            {
                MathFallLesson fl = MathFallLesson.At(sec);
                rawTitle = fl != null ? ((_win.MathG8A != null) ? _win.MathG8A.EditionTitle(fl.CoachId, fl.Title) : fl.Title) : "";
            }
            else
            {
                MathSpringLesson sl = MathSpringLesson.At(sec);
                rawTitle = sl != null ? ((_win.MathG8A != null) ? _win.MathG8A.EditionTitle(sl.CoachId, sl.Title) : sl.Title) : "";
            }
            SetSecItemAt(i, (done ? "✓  " : "○  ") + rawTitle, true);
            i = i + 1;
        }
        _win.BookLaunchPrimaryLabel = "进入同步课程 →";
        _win.BookLaunchSecondaryLabel = "进入动态教练台";
        if (_win.BtnBookLaunchPrimary != null) { _win.BtnBookLaunchPrimary.IsEnabled = true; }
        if (_win.BtnBookLaunchSecondary != null) { _win.BtnBookLaunchSecondary.IsEnabled = true; }
    }

    private void LaunchItemAtOffset(int offset)
    {
        if (IsZhongkaoBook(ActiveSubject, ActiveBookIndex)) { LaunchPrimary(); return; }
        if (ActiveSubject == 0)
        {
            if (ActiveBookIndex >= 2) { return; }
            if (SelectedItemIndex == 99)
            {
                if (ActiveBookIndex == 0 && _win.Capstone != null) { _win.Capstone.OpenCapstone(offset); }
                else if (ActiveBookIndex == 1 && _win.G8B != null) { _win.G8B.OpenCapstone(offset); }
                return;
            }
            int chIdx = (ActiveBookIndex == 0 ? 0 : 5) + SelectedItemIndex;
            int start = ActiveBookIndex == 0 ? PhysicsG8AStart(chIdx) : PhysicsG8BStart(chIdx);
            int len = ActiveBookIndex == 0 ? PhysicsG8ALen(chIdx) : PhysicsG8BLen(chIdx);
            if (offset < 0 || offset >= len) { return; }
            if (ActiveBookIndex == 0) { _win.SetSemesterSilent(0); _win.Lessons.OpenLesson(start + offset); }
            else { _win.SetSemesterSilent(1); if (_win.G8B != null) { _win.G8B.OpenLesson(start + offset); } }
            return;
        }
        if (ActiveSubject == 1 && _win.ChemG9A != null)
        {
            if (SelectedItemIndex == 99)
            {
                if (ActiveBookIndex == 0) { _win.ChemG9A.OpenCapstone(offset); }
                else { _win.ChemG9A.OpenSpringCapstone(offset); }
                return;
            }
            int start = ChemStart(ActiveBookIndex, SelectedItemIndex);
            int len = ChemLen(ActiveBookIndex, SelectedItemIndex);
            if (offset < 0 || offset >= len) { return; }
            if (ActiveBookIndex == 0) { _win.ChemG9A.OpenLesson(start + offset); }
            else { _win.ChemG9A.OpenSpringLesson(start + offset); }
            return;
        }
        if (ActiveSubject == 2 && _win.MathG8A != null)
        {
            if (SelectedItemIndex == 99)
            {
                if (ActiveBookIndex == 0) { _win.MathG8A.OpenCapstone(offset); }
                else { _win.MathG8A.OpenSpringCapstone(offset); }
                return;
            }
            int start = MathStart(ActiveBookIndex, SelectedItemIndex);
            int len = MathLen(ActiveBookIndex, SelectedItemIndex);
            if (offset < 0 || offset >= len) { return; }
            if (ActiveBookIndex == 0) { _win.MathG8A.OpenLesson(start + offset); }
            else { _win.MathG8A.OpenSpringLesson(start + offset); }
        }
    }

    private void LaunchPrimary()
    {
        if (IsZhongkaoBook(ActiveSubject, ActiveBookIndex))
        {
            int idx = (SelectedItemIndex >= 0 && SelectedItemIndex < 8) ? SelectedItemIndex : 0;
            if (ActiveSubject == 0 && _win.SciZhongkao != null) { _win.SciZhongkao.OpenPhysicsZhongkao(idx); }
            else if (ActiveSubject == 1 && _win.SciZhongkao != null) { _win.SciZhongkao.OpenChemZhongkao(idx); }
            else if (ActiveSubject == 2 && _win.MathG8A != null) { _win.MathG8A.OpenGrade9Capstone(idx); }
            return;
        }
        if (ActiveSubject == 0 && ActiveBookIndex >= 2) { return; }
        LaunchItemAtOffset(0);
    }

    private void LaunchSecondary()
    {
        if (IsZhongkaoBook(ActiveSubject, ActiveBookIndex))
        {
            int idx = (SelectedItemIndex >= 0 && SelectedItemIndex < 8) ? SelectedItemIndex : 0;
            if (ActiveSubject == 0 && _win.SciZhongkao != null)
            {
                _win.SciZhongkao.OpenPhysicsZhongkao(idx);
                _win.SciZhongkao.OpenRelatedLab();
            }
            else if (ActiveSubject == 1 && _win.SciZhongkao != null)
            {
                _win.SciZhongkao.OpenChemZhongkao(idx);
                _win.SciZhongkao.OpenRelatedLab();
            }
            else if (ActiveSubject == 2 && _win.MathG8A != null)
            {
                _win.MathG8A.OpenGrade9CoachForCapstone(idx);
            }
            return;
        }
        if (SelectedItemIndex == 99 || (ActiveSubject == 0 && ActiveBookIndex >= 2))
        {
            if (_win.BookshelfCanvas != null) { _win.BookshelfCanvas.CloseBookAnimated(); }
            return;
        }
        if (ActiveSubject == 0)
        {
            if (ActiveBookIndex == 0)
            {
                _win.SetSemesterSilent(0);
                _win.SwitchRoute(SelectedItemIndex + 1);
            }
            else if (_win.G8B != null)
            {
                _win.SetSemesterSilent(1);
                int chNum = 6 + SelectedItemIndex;
                int defSub = (chNum == 7 || chNum == 9) ? 1 : 0;
                _win.G8B.OpenLab(chNum, defSub);
            }
            return;
        }
        if (ActiveSubject == 1 && _win.ChemG9A != null)
        {
            if (ActiveBookIndex == 0) { _win.ChemG9A.OpenLab(1 + SelectedItemIndex, 0); }
            else
            {
                int chNum = 6 + SelectedItemIndex;
                int sub = (chNum == 6 || chNum == 8) ? 1 : 0;
                _win.ChemG9A.OpenSpringLab(chNum, sub);
            }
            return;
        }
        if (ActiveSubject == 2 && _win.MathG8A != null)
        {
            if (ActiveBookIndex == 0) { _win.MathG8A.OpenCoach(1 + SelectedItemIndex, 0); }
            else { _win.MathG8A.OpenSpringCoach(6 + SelectedItemIndex, 0); }
        }
    }

    // ---------- Progress & Metadata Helpers ----------

    private int CountPhysicsOpenTags()
    {
        DynamicMisconceptionBook g8aBook = DynamicMisconceptionBook.CreateGrade8FallCatalog();
        if (_win.StateCh1 != null && _win.StateCh1.ActiveMisconceptionTag != "") { g8aBook.UpdateStatus(_win.StateCh1.ActiveMisconceptionTag, _win.StateCh1.MisconceptionStatus, _win.StateCh1.TriggerCount, _win.StateCh1.RelapseCount); }
        if (_win.StateCh2 != null && _win.StateCh2.ActiveMisconceptionTag != "") { g8aBook.UpdateStatus(_win.StateCh2.ActiveMisconceptionTag, _win.StateCh2.MisconceptionStatus, _win.StateCh2.TriggerCount, _win.StateCh2.RelapseCount); }
        if (_win.StateCh3 != null && _win.StateCh3.ActiveMisconceptionTag != "") { g8aBook.UpdateStatus(_win.StateCh3.ActiveMisconceptionTag, _win.StateCh3.MisconceptionStatus, _win.StateCh3.TriggerCount, _win.StateCh3.RelapseCount); }
        if (_win.StateCh4 != null && _win.StateCh4.ActiveMisconceptionTag != "") { g8aBook.UpdateStatus(_win.StateCh4.ActiveMisconceptionTag, _win.StateCh4.MisconceptionStatus, _win.StateCh4.TriggerCount, _win.StateCh4.RelapseCount); }
        if (_win.StateCh5 != null && _win.StateCh5.ActiveMisconceptionTag != "") { g8aBook.UpdateStatus(_win.StateCh5.ActiveMisconceptionTag, _win.StateCh5.MisconceptionStatus, _win.StateCh5.TriggerCount, _win.StateCh5.RelapseCount); }
        if (_win.Tutor != null && _win.Tutor.PerTagBook != null)
        {
            MisconceptionBookEntry[] perTag = _win.Tutor.PerTagBook.SortedEntries();
            int i = 0;
            while (i < perTag.Length)
            {
                if (perTag[i] != null && perTag[i].State != "UNSEEN")
                {
                    g8aBook.UpdateStatus(perTag[i].TagId, perTag[i].State, perTag[i].TriggerCount, perTag[i].RelapseCount);
                }
                i = i + 1;
            }
        }
        int open = g8aBook.FilteredSortedEntries(1).Length;
        if (_win.G8B != null && _win.G8B.Book != null) { open = open + _win.G8B.Book.FilteredSortedEntries(1).Length; }
        return open;
    }

    private int CountChemOpenTags()
    {
        if (_win.ChemG9A == null || _win.ChemG9A.Book == null) { return 0; }
        return _win.ChemG9A.Book.OpenCount() + (_win.ChemG9A.BookB != null ? _win.ChemG9A.BookB.OpenCount() : 0);
    }

    private int CountMathOpenTags()
    {
        if (_win.MathG8A == null || _win.MathG8A.Book == null) { return 0; }
        return _win.MathG8A.Book.OpenCount() + (_win.MathG8A.BookB != null ? _win.MathG8A.BookB.OpenCount() : 0);
    }

    private string BuildRecentTitle(int subj)
    {
        if (subj == 2 && _win.MathG8A != null)
        {
            if (_win.MathG8A.MathTermMode == 1 && _win.MathG8A.StoreB != null && _win.MathG8A.StoreB.CurrentLesson != null)
            {
                return "数学八下 " + _win.MathG8A.StoreB.CurrentLesson.Title;
            }
            if (_win.MathG8A.Store != null && _win.MathG8A.Store.CurrentLesson != null)
            {
                return "数学八上 " + _win.MathG8A.Store.CurrentLesson.Title;
            }
            return "数学八上 1.1 三角形中的线段和角";
        }
        if (subj == 1 && _win.ChemG9A != null)
        {
            if (_win.ChemG9A.ChemTermMode == 1 && _win.ChemG9A.StoreB != null && _win.ChemG9A.StoreB.CurrentLesson != null)
            {
                return "化学九下 " + _win.ChemG9A.StoreB.CurrentLesson.Title;
            }
            if (_win.ChemG9A.Store != null && _win.ChemG9A.Store.CurrentLesson != null)
            {
                return "化学九上 " + _win.ChemG9A.Store.CurrentLesson.Title;
            }
            return "化学九上 1.1 认识化学科学";
        }
        if (_win.TermMode == 1 && _win.G8B != null && _win.G8B.Store != null)
        {
            SpringLesson sl = SpringLesson.At(_win.G8B.Store.Section);
            if (sl != null) { return "物理八下 " + sl.Title; }
        }
        if (_win.Study != null)
        {
            FallLesson fl = FallLesson.At(_win.Study.Section);
            if (fl != null) { return "物理八上 " + fl.Title; }
        }
        return "物理八上 1.1 声音是什么";
    }

    private int PhysicsG8AStart(int chIdx) { return chIdx == 0 ? 0 : (chIdx == 1 ? 4 : (chIdx == 2 ? 8 : (chIdx == 3 ? 13 : 18))); }
    private int PhysicsG8ALen(int chIdx) { return (chIdx == 2 || chIdx == 3) ? 5 : 4; }
    private int PhysicsG8BStart(int chIdx) { return chIdx == 5 ? 0 : (chIdx == 6 ? 4 : (chIdx == 7 ? 8 : (chIdx == 8 ? 11 : 16))); }
    private int PhysicsG8BLen(int chIdx) { return chIdx == 7 ? 3 : ((chIdx == 8 || chIdx == 9) ? 5 : 4); }

    private void PhysicsChapterMetrics(int chIdx, int[] outMetrics)
    {
        if (chIdx >= 10)
        {
            outMetrics[0] = 3;
            outMetrics[1] = 0;
            outMetrics[2] = chIdx == 10 ? 5 : (chIdx == 16 ? 3 : 4);
            return;
        }
        int start = chIdx < 5 ? PhysicsG8AStart(chIdx) : PhysicsG8BStart(chIdx);
        int len = chIdx < 5 ? PhysicsG8ALen(chIdx) : PhysicsG8BLen(chIdx);
        int passed = 0;
        bool started = false;
        int i = 0;
        while (i < len)
        {
            int sec = start + i;
            if (chIdx < 5 && _win.Study != null)
            {
                if (_win.Study.Phase[sec] == 3) { passed = passed + 1; }
                if (_win.Study.Phase[sec] > 0 || _win.Study.Observed[sec] == 7) { started = true; }
            }
            else if (chIdx >= 5 && _win.G8B != null && _win.G8B.Store != null)
            {
                if (_win.G8B.Store.Phase[sec] == 3) { passed = passed + 1; }
                if (_win.G8B.Store.Phase[sec] > 0 || _win.G8B.Store.Observed[sec] == 7) { started = true; }
            }
            i = i + 1;
        }
        outMetrics[1] = passed;
        outMetrics[2] = len;
        outMetrics[0] = passed >= len ? 2 : ((passed > 0 || started) ? 1 : 0);
    }

    private string PhysicsMathCue(int chIdx)
    {
        if (chIdx == 0) { return "前置数学：波形周期与时间窗口振幅对比"; }
        if (chIdx == 1) { return "前置数学：轴对称图形、互余角与相似三角形"; }
        if (chIdx == 2) { return "前置数学：倒数关系 (1/u+1/v=1/f) 与光束几何"; }
        if (chIdx == 3) { return "前置数学：T-t 分段函数与水平平台斜率"; }
        if (chIdx == 4) { return "前置数学：一次函数斜率与加权平均比值"; }
        if (chIdx == 5) { return "前置数学：正比例斜率 ρ=m/V 与分式误差方向"; }
        if (chIdx == 6) { return "前置数学：铅垂角分解 (cosθ) 与分段摩擦函数"; }
        if (chIdx == 7) { return "前置数学：极限外推与反比例减速度 |a|=F/m"; }
        if (chIdx == 8) { return "前置数学：面积换算、p=ρgh 线性关系与 F浮-h 分段图"; }
        if (chIdx == 9) { return "前置数学：科学记数法 (10^-15..10^26) 与正负守恒"; }
        if (chIdx == 10) { return "前置数学：点到直线垂距（力臂）与效率百分比"; }
        if (chIdx == 11) { return "前置数学：能量转化守恒比例与二次速度关系"; }
        if (chIdx == 12) { return "前置数学：图论串并联节点与电势降落"; }
        if (chIdx == 13) { return "前置数学：I-U 正反比例函数与动态电阻求解"; }
        if (chIdx == 14) { return "前置数学：电功率二次关系 P=I²R 与 kW·h 换算"; }
        if (chIdx == 15) { return "前置数学：三维空间右手定则与磁感线对称性"; }
        if (chIdx == 16) { return "前置数学：波速公式 c=λf 反比例频谱刻度"; }
        return "前置数学：能源转换效率链与可持续发展统计";
    }

    private string PhysicsLockedSections(int chIdx)
    {
        if (chIdx == 10) { return "11.1 杠杆 · 11.2 滑轮 · 11.3 功 · 11.4 功率 · 11.5 机械效率"; }
        if (chIdx == 11) { return "12.1 动能 势能 机械能 · 12.2 内能 热传递 · 12.3 比热容 · 12.4 机械能与内能转化"; }
        if (chIdx == 12) { return "13.1 初识家用电器和电路 · 13.2 电路连接方式 · 13.3 电流表 · 13.4 电压表"; }
        if (chIdx == 13) { return "14.1 电阻 · 14.2 变阻器 · 14.3 欧姆定律 · 14.4 欧姆定律的应用"; }
        if (chIdx == 14) { return "15.1 电能表与电功 · 15.2 电功率 · 15.3 电热器 电流的热效应 · 15.4 家庭安全用电"; }
        if (chIdx == 15) { return "16.1 磁体与磁场 · 16.2 电流的磁场 · 16.3 磁场对电流的作用 · 16.4 电磁感应"; }
        if (chIdx == 16) { return "17.1 信息与信息传播 · 17.2 电磁波及其传播 · 17.3 现代通信走进信息时代"; }
        return "18.1 能源利用与社会发展 · 18.2 核能 · 18.3 太阳能 · 18.4 能量转化的基本规律";
    }

    private int ChemStart(int bookIdx, int offset)
    {
        if (bookIdx == 0) { return offset == 0 ? 0 : (offset == 1 ? 3 : (offset == 2 ? 7 : (offset == 3 ? 10 : 13))); }
        return offset == 0 ? 0 : (offset == 1 ? 3 : (offset == 2 ? 6 : 9));
    }

    private int ChemLen(int bookIdx, int offset)
    {
        if (bookIdx == 0) { return offset == 1 ? 4 : 3; }
        return offset == 3 ? 4 : 3;
    }

    private int ChemChapterPassed(int bookIdx, int start, int len)
    {
        int n = 0;
        int i = 0;
        while (i < len)
        {
            if (bookIdx == 0 && _win.ChemG9A != null && _win.ChemG9A.Store != null && _win.ChemG9A.Store.Phase[start + i] == 3) { n = n + 1; }
            else if (bookIdx == 1 && _win.ChemG9A != null && _win.ChemG9A.StoreB != null && _win.ChemG9A.StoreB.Phase[start + i] == 3) { n = n + 1; }
            i = i + 1;
        }
        return n;
    }

    private string ChemChapterName(int chNum)
    {
        if (chNum == 1) { return "开启化学之门"; }
        if (chNum == 2) { return "空气与水资源"; }
        if (chNum == 3) { return "物质构成的奥秘"; }
        if (chNum == 4) { return "认识化学反应"; }
        if (chNum == 5) { return "奇妙的二氧化碳"; }
        if (chNum == 6) { return "金属资源综合利用"; }
        if (chNum == 7) { return "溶液"; }
        if (chNum == 8) { return "常见的酸、碱、盐"; }
        return "化学与社会发展";
    }

    private string ChemChapterCue(int chNum)
    {
        if (chNum == 1) { return "核心思维：物理/化学变化唯一判据（有无新物质）与量筒俯仰视误差"; }
        if (chNum == 2) { return "核心实验：红磷测氧装置压差分析与水电解微观守恒"; }
        if (chNum == 3) { return "核心工具：分子/原子/离子三重模型与化合价交叉写式"; }
        if (chNum == 4) { return "核心规律：质量守恒天平密闭对比与化学方程式配平"; }
        if (chNum == 5) { return "核心装置：启普类制气选择、验满检验与稀硫酸钝化排错"; }
        if (chNum == 6) { return "核心顺序：金属活动性“距远优先”分步置换与铁置换 +2 价"; }
        if (chNum == 7) { return "核心图表：溶解度曲线析晶、溶质质量分数与配制误差"; }
        if (chNum == 8) { return "核心模型：酸碱中和 pH—V 曲线与粗盐提纯除杂顺序"; }
        return "跨学科实践：清洁能源转换、材料识别与营养健康";
    }

    private string ChemCapstoneLabel(int bookIdx, int idx)
    {
        if (bookIdx == 0)
        {
            if (idx == 0) { return "INTRO-C · 新物质判据"; }
            if (idx == 1) { return "CAP-C01 · 量筒俯仰视误差"; }
            if (idx == 2) { return "CAP-C02 · 红磷测氧故障案"; }
            if (idx == 3) { return "CAP-C03 · 蒸发 vs 电解微账本"; }
            if (idx == 4) { return "CAP-C04 · 气球守恒与浮力"; }
            if (idx == 5) { return "CAP-C05 · 稀硫酸钝化哑火"; }
            if (idx == 6) { return "PRJ-C01 · 制作简易供氧器"; }
            if (idx == 7) { return "PRJ-C02 · 水质检测与净水器"; }
            return "PRJ-C03 · 碳中和低碳方案";
        }
        if (idx == 0) { return "CAP-C06 · 混合盐分步置换"; }
        if (idx == 1) { return "CAP-C07 · 溶解度析晶与误差"; }
        if (idx == 2) { return "CAP-C08 · 中和滴定与除杂"; }
        if (idx == 3) { return "PRJ-C04 · 土壤酸碱性改良"; }
        if (idx == 4) { return "PRJ-C05 · 海洋资源与粗盐提纯"; }
        return "PRJ-C06 · 垃圾分类与废金属回收";
    }

    private int MathStart(int bookIdx, int offset)
    {
        if (bookIdx == 0) { return offset == 0 ? 0 : (offset == 1 ? 5 : (offset == 2 ? 9 : (offset == 3 ? 12 : 14))); }
        return offset == 0 ? 0 : (offset == 1 ? 4 : (offset == 2 ? 7 : (offset == 3 ? 12 : (offset == 4 ? 17 : 20))));
    }

    private int MathLen(int bookIdx, int offset)
    {
        if (bookIdx == 0) { return offset == 0 ? 5 : (offset == 1 ? 4 : (offset == 2 ? 3 : (offset == 3 ? 2 : 5))); }
        return offset == 0 ? 4 : (offset == 1 ? 3 : ((offset == 2 || offset == 3) ? 5 : 3));
    }

    private int MathChapterPassed(int bookIdx, int start, int len)
    {
        int n = 0;
        int i = 0;
        while (i < len)
        {
            if (bookIdx == 0 && _win.MathG8A != null && _win.MathG8A.Store != null && _win.MathG8A.Store.Phase[start + i] == 3) { n = n + 1; }
            else if (bookIdx == 1 && _win.MathG8A != null && _win.MathG8A.StoreB != null && _win.MathG8A.StoreB.Phase[start + i] == 3) { n = n + 1; }
            i = i + 1;
        }
        return n;
    }

    private string MathChapterName(int chNum, bool rj)
    {
        if (chNum == 1) { return rj ? "13-15. 三角形/全等/轴对称" : "1. 三角形"; }
        if (chNum == 2) { return rj ? "08/七下. 实数前置巩固" : "2. 实数的初步认识"; }
        if (chNum == 3) { return rj ? "17/八下. 勾股定理培优" : "3. 勾股定理"; }
        if (chNum == 4) { return rj ? "09/七下. 平面直角坐标系" : "4. 平面直角坐标系"; }
        if (chNum == 5) { return rj ? "19/八下. 一次函数培优" : "5. 一次函数"; }
        if (chNum == 6) { return rj ? "10/七下. 数据收集与描述" : "6. 数据的收集、整理、描述"; }
        if (chNum == 7) { return rj ? "25/九上. 认识概率初步" : "7. 认识概率"; }
        if (chNum == 8) { return rj ? "18/23. 平行四边形与旋转" : "8. 中心对称与平行四边形"; }
        if (chNum == 9) { return rj ? "18/八上. 分式与分式方程" : "9. 分式"; }
        if (chNum == 10) { return rj ? "26/九下. 反比例函数" : "10. 反比例函数"; }
        return rj ? "16/八下. 二次根式" : "11. 二次根式";
    }

    private string MathChapterCue(int chNum)
    {
        if (chNum == 1) { return "核心门禁：严禁 SSA/AAA 伪全等，HL 须先声明 90°；联动光学最短路径。"; }
        if (chNum == 2) { return "核心门禁：区分平方根(±)与算术平方根；无理数保留精确根式表达。"; }
        if (chNum == 3) { return "核心门禁：直角边/斜边未指明须分类讨论；折叠问题方程建元。"; }
        if (chNum == 4) { return "核心方法：外接矩形割补求面积与坐标系 90° K字旋转坐标。"; }
        if (chNum == 5) { return "核心门禁：分段函数边界与双车 s-t 折线图斜率（物理速度同源）。"; }
        if (chNum == 6) { return "核心细节：样本容量不带单位，直方图严格“上限不在内”。"; }
        if (chNum == 7) { return "核心规律：大数试验频率稳定于理论概率，区分放回与不放回。"; }
        if (chNum == 8) { return "核心门禁：特殊四边形判定链严防条件混用，中点结构联动倍长。"; }
        if (chNum == 9) { return "核心门禁：解分式方程必验增根，含参无解分增根与系数为 0 双支。"; }
        if (chNum == 10) { return "核心图像：|k| 矩形/三角形面积不变量与四区间大小比较。"; }
        return "核心门禁：隐含非负约束 √a²=|a| 与分母有理化最简标准。";
    }
}
