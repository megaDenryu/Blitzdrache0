//! @explain @see ビューポートが受けた出来事: メインでないウインドウへ来た OS の出来事1つを、そのウインドウの egui の入力へ渡すか、メインのウインドウの入力へも渡すか、入力欄が受けたものとするかに振り分ける値。
//! 参照: `_doc/設計/ネイティブ版エディターの使い方.md`「2.5 キーが効くとき」。

#[path = "ビューポートが受けた出来事def/受けたキーの種類def.rs"]
mod 受けたキーの種類def;

use blitz_design::{MValueObject, M不変Data};
use winit::event::WindowEvent;

use crate::アプリのウインドウdef::ui描画::UI描画の入力と変換;
use crate::アプリのウインドウdef::{UIイベントの応答, UI入力の扱い, 再描画の要求};
pub(crate) use 受けたキーの種類def::受けたキーの種類;

/// @explain ビューポートが受けた出来事とは、OS の出来事を受けたビューポートの識別子と、受けたキーの種類と、egui がその出来事で再描画を求めたかと、そのウインドウの入力欄が直前の描画で文字を受け付けていたかの組のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ビューポートが受けた出来事 {
    識別子: egui::ViewportId,
    キー: 受けたキーの種類,
    再描画を求めたか: bool,
    文字を打っているか: bool,
}

impl M不変Data for ビューポートが受けた出来事 {}
impl MValueObject for ビューポートが受けた出来事 {}

impl ビューポートが受けた出来事 {
    // @purpose 2つの真偽を取り違えないよう、識別子と出来事だけから作り、真偽は名前の付いたメソッドで1つずつ置き換える。
    pub(super) fn from出来事(識別子: egui::ViewportId, 出来事: &WindowEvent, 修飾キー: egui::Modifiers) -> Self {
        Self::from識別子とキー(識別子, 受けたキーの種類::from出来事(出来事, 修飾キー))
    }

    pub(crate) fn from識別子とキー(識別子: egui::ViewportId, キー: 受けたキーの種類) -> Self {
        Self {
            識別子,
            キー,
            再描画を求めたか: false,
            文字を打っているか: false,
        }
    }

    pub(super) fn with再描画を求めたか(self, 再描画を求めたか: bool) -> Self {
        Self { 再描画を求めたか, ..self }
    }

    pub(crate) fn with文字を打っているか(self, 文字を打っているか: bool) -> Self {
        Self { 文字を打っているか, ..self }
    }

    pub(in crate::アプリのウインドウdef) fn 識別子(&self) -> egui::ViewportId {
        self.識別子
    }

    pub(in crate::アプリのウインドウdef) fn 再描画を求めたか(&self) -> bool {
        self.再描画を求めたか
    }

    /// @explain @purpose そのウインドウの egui の入力へ渡す出来事か。文字を打っている最中の取り消しとやり直しのキーは、入力欄の中の取り消しにせずファイルの取り消しとやり直しにするため、渡さない。
    pub(crate) fn このウインドウのuiへ渡すか(&self) -> bool {
        !(self.文字を打っているか && self.キー == 受けたキーの種類::取り消しかやり直しのキー)
    }

    /// @explain @contract そのウインドウの入力欄が文字を受け付けているあいだに来たキーの入力か。この入力は、ショートカットキーとして読まない。
    pub(crate) fn 入力欄が受けたか(&self) -> bool {
        self.文字を打っているか && self.キー == 受けたキーの種類::ほかのキーの入力
    }

    /// @explain @purpose メインのウインドウの入力へも渡す出来事か。修飾キーの変化と、取り消しとやり直しのキーと、入力欄が受けていないキーの入力を渡し、ショートカットキーをどのウインドウからでも効かせる。
    pub(crate) fn メインへも渡すか(&self) -> bool {
        match self.キー {
            受けたキーの種類::修飾キーの変化 | 受けたキーの種類::取り消しかやり直しのキー => true,
            受けたキーの種類::ほかのキーの入力 => !self.文字を打っているか,
            受けたキーの種類::キー以外 => false,
        }
    }

    /// @explain @see 受けた出来事から、アプリのウインドウが返す UI の応答を作る。メインのウインドウの入力へも渡すものなら、メインのウインドウの UI へも渡し、そこで求めた再描画を合わせる(参照: `_doc/設計/ネイティブ版エディターの使い方.md`「2.5 キーが効くとき」)。
    pub(in crate::アプリのウインドウdef) fn メインのuiへ渡して応答にする(self, 出来事: &WindowEvent, メインのui: &mut UI描画の入力と変換) -> UIイベントの応答 {
        let メインの再描画 = self.メインへも渡すか() && メインのui.uiへウインドウイベントを渡す(出来事, UI入力の扱い::渡す).再描画の要求() != 再描画の要求::要求なし;
        UIイベントの応答::fromメインでないウインドウ(self.入力欄が受けたか(), self.再描画を求めたか() || メインの再描画)
    }
}
