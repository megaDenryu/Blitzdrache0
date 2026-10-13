//! メインでないウインドウの集まり: 即時のビューポートを描く役と共有するメインでないビューポートの表と、ビューポートごとにレンダラーが作ったウインドウの描画先の番号を持つ型。
//! 要求のあったビューポートの OS のウインドウを、メインのウインドウを持ち主として作り(いつもメインのウインドウより前に出る)、レンダラーにその描画先を作らせる。
//! 描画の後に、egui が外したビューポートの描画先をレンダラーへ返し、この描画で描いたビューポートのUIを作る。そのウインドウの寸法の変更は、そのウインドウの描画先だけへ知らせ、ほかのウインドウの描画を止めない。
//! 番号はレンダラーより先に消す必要があるため、表示の据え付けの破棄が `全部をレンダラーへ返す` を呼ぶ。
//! 参照: `_doc/設計/レンダラーと表示の据え付けのAPI.md`「操作」の「ウインドウの描画先を作る・消す」と「表示の据え付け」。

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use blitz_render::{UI描画データ, ウィンドウ寸法, ウインドウの描画先の番号, レンダラー};
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::{Window, WindowAttributes, WindowId};

use super::super::{点あたり画素数, 表示の据え付けError};
use super::メインでないウインドウのUI;
use super::メインでないビューポートの表def::{ビューポートが受けた出来事, メインでないビューポートの表, 入れ子の描画の図形, 開いたビューポート};
use super::即時のビューポートを描く役::即時のビューポートを描く役を登録する;

/// メインでないウインドウの集まりとは、メインでないビューポートの表と、ビューポートごとのウインドウの描画先の番号の組のことである。開き閉じのたびに書き換え、使い切る番号を持つため、設計解釈マーカーを付けない。
pub struct メインでないウインドウの集まり {
    表: Rc<RefCell<メインでないビューポートの表>>, // 即時のビューポートを描く役と共有する
    描画先: egui::ViewportIdMap<ウインドウの描画先の番号>,
}

impl メインでないウインドウの集まり {
    // メインでないビューポートを OS のウインドウとして開くよう egui を設定し、空の集まりを作る。
    pub(in crate::表示の据え付けdef) fn new(本体: &egui::Context) -> Self {
        let 表 = Rc::new(RefCell::new(メインでないビューポートの表::default()));
        即時のビューポートを描く役を登録する(本体, &表);
        Self {
            表, 描画先: egui::ViewportIdMap::default()
        }
    }

    pub(in crate::表示の据え付けdef) fn 表(&self) -> &RefCell<メインでないビューポートの表> {
        &self.表
    }

    /// ビューポートのウインドウの描画先。まだ OS のウインドウを作っていなければ無い。
    pub fn 描画先(&self, 識別子: egui::ViewportId) -> Option<&ウインドウの描画先の番号> {
        self.描画先.get(&識別子)
    }

    // OS の出来事をそのウインドウのビューポートへ渡し、寸法の変更ならそのウインドウの描画先へ知らせる。表に無いウインドウなら無い。
    pub(in crate::表示の据え付けdef) fn try_on出来事(
        &mut self, ウインドウ: WindowId, 出来事: &WindowEvent, レンダラー: &mut レンダラー
    ) -> Result<Option<ビューポートが受けた出来事>, 表示の据え付けError> {
        let Some(受けた) = self.表.borrow_mut().on出来事(ウインドウ, 出来事) else {
            return Ok(None);
        };
        if let (WindowEvent::Resized(寸法), Some(番号)) = (出来事, self.描画先.get(&受けた.識別子())) {
            レンダラー.try_ウインドウの描画先のサイズ変更を通知する(番号, ウィンドウ寸法::new(寸法.width, 寸法.height))?;
        }
        Ok(Some(受けた))
    }

    // 表に作る要求のあるビューポートごとに、OS のウインドウを積み重ねた設定で作り、レンダラーに描画先を作らせて、表へ開いたものとして渡す。作ったウインドウがあったかを返す。
    pub(in crate::表示の据え付けdef) fn try_要求されたウインドウを開く(
        &mut self, イベントループ: &ActiveEventLoop, 本体: &egui::Context, レンダラー: &mut レンダラー, 持ち主: &Window
    ) -> Result<bool, 表示の据え付けError> {
        let 要求 = self.表.borrow().作る要求();
        for (識別子, 設定) in &要求 {
            let 属性 = 持ち主にする(egui_winit::create_winit_window_attributes(本体, 設定.clone()), 持ち主);
            let ウインドウ = Arc::new(イベントループ.create_window(属性)?);
            egui_winit::apply_viewport_builder_to_window(本体, &ウインドウ, 設定);
            let 寸法 = ウィンドウ寸法::new(ウインドウ.inner_size().width, ウインドウ.inner_size().height);
            let ハンドルの元: Arc<dyn blitz_render::ウィンドウのハンドルの元> = ウインドウ.clone();
            self.描画先.insert(*識別子, レンダラー.try_ウインドウの描画先を作る(ハンドルの元, 寸法)?);
            self.表.borrow_mut().ウインドウを開いた(*識別子, 開いたビューポート::new(本体, *識別子, ウインドウ));
        }
        Ok(!要求.is_empty())
    }

    // 描画の後に、egui が外したビューポートの描画先をレンダラーへ返し(GPU の完了を待たない)、この描画で描いたビューポートの図形を描画データにしてUIを作る。
    pub(in crate::表示の据え付けdef) fn try_描画を終えてuiを作る(
        &mut self,
        レンダラー: &mut レンダラー,
        描画データにする: impl Fn(入れ子の描画の図形) -> (UI描画データ, 点あたり画素数),
    ) -> Result<Vec<メインでないウインドウのUI>, 表示の据え付けError> {
        let 外した = self.表.borrow_mut().描かれなかったビューポートを外す();
        for 識別子 in 外した {
            if let Some(番号) = self.描画先.remove(&識別子) {
                レンダラー.try_ウインドウの描画先を消す(番号)?;
            }
        }
        let 描いた = self.表.borrow_mut().描いた順の図形を引き取る();
        Ok(描いた
            .into_iter()
            .map(|(識別子, 図形, 寸法)| {
                let (描画データ, 倍率) = 描画データにする(図形);
                メインでないウインドウのUI::new(識別子, 描画データ, 倍率, 寸法)
            })
            .collect())
    }

    /// OS のウインドウを開いたメインでないウインドウの今の物理寸法の並び。検証の計画が、寸法の変更が届いたかを確かめるために読む。
    pub fn 物理寸法の並び(&self) -> Vec<ウィンドウ寸法> {
        self.表.borrow().iter開いたビューポート().map(開いたビューポート::物理寸法).collect()
    }

    /// OS のウインドウを開いたメインでないウインドウのそれぞれへ、中の大きさの変更を OS へ頼む。変わった寸法は、後で届く寸法の変更の出来事がそのウインドウの描画先へ知らせる。検証の計画が使う。
    pub fn 寸法の変更を頼む(&self, 寸法: ウィンドウ寸法) {
        for 開いた in self.表.borrow().iter開いたビューポート() {
            let _ = 開いた.ウインドウ().request_inner_size(winit::dpi::PhysicalSize::new(寸法.幅(), 寸法.高さ()));
        }
    }

    /// この描画で egui がメインでないビューポートを開いた順。OS のウインドウを作る前のビューポートも含む。
    pub(in crate::表示の据え付けdef) fn この描画で開いた順(&self) -> Vec<egui::ViewportId> {
        self.表.borrow().描いた順()
    }

    /// 全部の描画先をレンダラーへ返す。表示の据え付けの破棄のときに、レンダラーより先に1回だけ呼ぶ。失敗を返す先が無いため、失敗したときはレンダラーの破棄の検査が残った番号を報告する。
    pub(in crate::表示の据え付けdef) fn 全部をレンダラーへ返す(&mut self, レンダラー: &mut レンダラー) {
        for (_, 番号) in self.描画先.drain() {
            let _ = レンダラー.try_ウインドウの描画先を消す(番号);
        }
    }
}

// メインでないウインドウを、メインのウインドウを持ち主とする OS のウインドウにする。持ち主のあるウインドウは、いつも持ち主より前に出る。
#[cfg(windows)]
fn 持ち主にする(属性: WindowAttributes, 持ち主: &Window) -> WindowAttributes {
    use winit::platform::windows::WindowAttributesExtWindows;
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match 持ち主.window_handle().map(|ハンドル| ハンドル.as_raw()) {
        Ok(RawWindowHandle::Win32(ハンドル)) => 属性.with_owner_window(ハンドル.hwnd.get()),
        _ => 属性,
    }
}

// 持ち主のウインドウを作る手段を Windows でしか使わないため、ほかの OS では属性をそのまま使う。
#[cfg(not(windows))]
fn 持ち主にする(属性: WindowAttributes, _持ち主: &Window) -> WindowAttributes {
    属性
}
