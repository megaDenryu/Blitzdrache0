//! @explain @contract @see メインでないウインドウの集まり: 即時のビューポートを描く役と共有するメインでないビューポートの表と、ビューポートごとにレンダラーが作ったウインドウの描画先の番号を持つ型。
//! 要求のあったビューポートの OS のウインドウを、メインのウインドウを持ち主として作り(いつもメインのウインドウより前に出る)、レンダラーにその描画先を作らせる。
//! 描画の後に、egui が外したビューポートの描画先をレンダラーへ返し、この描画で描いたビューポートのUIを作る。そのウインドウの寸法の変更は、そのウインドウの描画先だけへ知らせ、ほかのウインドウの描画を止めない。
//! 番号はレンダラーより先に消す必要があるため、アプリのウインドウの破棄が `全部をレンダラーへ返す` を呼ぶ。
//! 参照: `_doc/設計/レンダラーとアプリのウインドウのAPI.md`「操作」の「ウインドウの描画先を作る・消す」と「アプリのウインドウ」。

use blitz_render::{UI描画データ, ウインドウの描画先の番号, ウインドウ寸法, シーンの側, レンダラー};
use std::cell::RefCell;
use std::rc::Rc;
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::{Window, WindowId};

use super::super::アプリのウインドウError;
use super::メインでないウインドウのUI;
use super::メインでないウインドウの描画先map::メインでないウインドウの描画先Map;
use super::メインでないビューポートの表def::{ビューポートが受けた出来事, メインでないビューポートの表, 入れ子の描画の図形, 開いたビューポート};
use super::即時のビューポートを描く役::即時のビューポートを描く役を登録する;

/// @explain @purpose メインでないウインドウの集まりとは、メインでないビューポートの表と、ビューポートごとのウインドウの描画先の番号の表の組のことである。開閉のたびに書き換えるため、設計解釈マーカーを付けない。
pub struct メインでないウインドウの集まり {
    表: Rc<RefCell<メインでないビューポートの表>>, // 即時のビューポートを描く役と共有する
    描画先: メインでないウインドウの描画先Map,
}

impl メインでないウインドウの集まり {
    // @explain メインでないビューポートを OS のウインドウとして開くよう egui を設定し、空の集まりを作る。
    pub(in crate::アプリのウインドウdef) fn new(本体: &egui::Context, テクスチャの辺の上限: Option<usize>) -> Self {
        let 表 = Rc::new(RefCell::new(メインでないビューポートの表::default()));
        即時のビューポートを描く役を登録する(本体, &表, テクスチャの辺の上限);
        Self { 表, 描画先: Default::default() }
    }

    pub(in crate::アプリのウインドウdef) fn 表(&self) -> &RefCell<メインでないビューポートの表> {
        &self.表
    }

    pub(in crate::アプリのウインドウdef) fn set題名の末尾に付ける文字列(&self, 題名の末尾に付ける文字列: String) {
        self.表.borrow_mut().set題名の末尾に付ける文字列(題名の末尾に付ける文字列);
    }

    /// @explain ビューポートのウインドウの描画先。まだ OS のウインドウを作っていなければ無い。
    pub fn 描画先(&self, 識別子: egui::ViewportId) -> Option<&ウインドウの描画先の番号> {
        self.描画先.番号(識別子)
    }

    // @explain OS のウインドウを開いているメインでないビューポートを、egui の入力へ何も渡さずに探す。表に無いウインドウなら `None` を返す。
    pub(in crate::アプリのウインドウdef) fn findウインドウのビューポート(&self, ウインドウ: WindowId) -> Option<egui::ViewportId> {
        self.表.borrow().findウインドウのビューポート(ウインドウ)
    }

    // @explain OS の出来事を、それが来たウインドウを開いているビューポートへ渡し、寸法の変更ならそのウインドウの描画先へ知らせる。表に無いビューポートなら `Ok(None)` を返す。
    pub(in crate::アプリのウインドウdef) fn try_onウインドウイベント<S: シーンの側>(
        &mut self,
        ビューポートの識別子: egui::ViewportId,
        出来事: &WindowEvent,
        レンダラー: &mut レンダラー<S>,
    ) -> Result<Option<ビューポートが受けた出来事>, アプリのウインドウError> {
        let Some(受けた出来事) = self.表.borrow_mut().on出来事(ビューポートの識別子, 出来事) else {
            return Ok(None);
        };
        if let WindowEvent::Resized(寸法) = 出来事 {
            self.描画先.try_寸法の変更を知らせる(受けた出来事.識別子(), ウインドウ寸法::new(寸法.width, 寸法.height), レンダラー)?;
        }
        Ok(Some(受けた出来事))
    }

    // @explain 表に作る要求のあるビューポートごとに、OS のウインドウをメインのウインドウより手前に重なる設定で作り、レンダラーに描画先を作らせて、表へ開いたものとして渡す。作ったウインドウがあったかを返す。
    pub(in crate::アプリのウインドウdef) fn try_要求されたウインドウを開く<S: シーンの側>(
        &mut self,
        イベントループ: &ActiveEventLoop,
        本体: &egui::Context,
        レンダラー: &mut レンダラー<S>,
        持ち主: &Window,
    ) -> Result<bool, アプリのウインドウError> {
        let 要求 = self.表.borrow().作る要求();
        for (識別子, 設定) in &要求 {
            let 開いたビューポート = 開いたビューポート::try_ウインドウを作って開く(イベントループ, 本体, *識別子, 設定, 持ち主)?;
            self.描画先.try_描画先を作る(*識別子, &開いたビューポート, レンダラー)?;
            self.表.borrow_mut().ウインドウを開いた(本体, *識別子, 開いたビューポート);
        }
        Ok(!要求.is_empty())
    }

    // @explain @purpose 描画の後に、egui が外したビューポートの描画先をレンダラーへ返し(GPU の完了を待たない)、この描画で描いたビューポートの図形を描画データにしてUIを作る。
    // 描画データにする閉包は、変換器が持つ変換済みの使い回すメッシュを書き換えるため`FnMut`である。
    pub(in crate::アプリのウインドウdef) fn try_描画を終えてuiを作る<S: シーンの側>(
        &mut self,
        レンダラー: &mut レンダラー<S>,
        mut 描画データにする: impl FnMut(入れ子の描画の図形) -> UI描画データ,
    ) -> Result<Vec<メインでないウインドウのUI>, アプリのウインドウError> {
        self.描画先.try_外した分を返す(self.表.borrow_mut().描かれなかったビューポートを外す(), レンダラー)?;
        let 描いた順の図形list = self.表.borrow_mut().take描いた順の図形();
        Ok(描いた順の図形list
            .into_iter()
            .map(|(識別子, 図形, 寸法)| {
                let 倍率 = 図形.論理画素あたりの物理画素数;
                let 描画データ = 描画データにする(図形);
                メインでないウインドウのUI::new(識別子, 描画データ, 倍率, 寸法)
            })
            .collect())
    }

    /// @explain @purpose OS のウインドウを開いたメインでないウインドウの今の物理寸法のListを返す。テストで寸法の変更が届いたかを確認するために読む。
    pub fn 物理寸法list(&self) -> Vec<ウインドウ寸法> {
        self.表.borrow().iter開いたビューポート().map(|(_, 開いた)| 開いた.物理寸法()).collect()
    }

    /// @explain OS のウインドウを開いている各メインでないウインドウについて、内側の大きさの変更を OS へ頼む。変わった寸法は、後で届く寸法の変更の出来事がそのウインドウの描画先へ知らせる。テストが使う。
    pub fn 寸法の変更を頼む(&self, 寸法: ウインドウ寸法) {
        for (_, 開いた) in self.表.borrow().iter開いたビューポート() {
            let _ = 開いた.ウインドウ().request_inner_size(winit::dpi::PhysicalSize::new(寸法.幅(), 寸法.高さ()));
        }
    }

    /// @explain @contract OS のウインドウを開いたメインでないウインドウのそれぞれへ、閉じるボタンを押したときと同じ閉じる要求を渡す。次の描画で画面がウインドウを閉じる操作を返し、その次の描画の終わりまでに OS のウインドウと描画先が消える。メインのウインドウには渡さない。テストが使う。
    pub fn 閉じる要求を渡す(&self) {
        let 開いた識別子list: Vec<egui::ViewportId> = self.表.borrow().iter開いたビューポート().map(|(識別子, _)| 識別子).collect();
        let mut 表 = self.表.borrow_mut();
        for 識別子 in 開いた識別子list {
            let _ = 表.on出来事(識別子, &WindowEvent::CloseRequested);
        }
    }

    /// @explain @contract 全部の描画先をレンダラーへ返す。アプリのウインドウの破棄のときに、レンダラーより先に1回だけ呼ぶ。
    pub(in crate::アプリのウインドウdef) fn 全部をレンダラーへ返す<S: シーンの側>(&mut self, レンダラー: &mut レンダラー<S>) {
        self.描画先.全部をレンダラーへ返す(レンダラー);
    }
}
