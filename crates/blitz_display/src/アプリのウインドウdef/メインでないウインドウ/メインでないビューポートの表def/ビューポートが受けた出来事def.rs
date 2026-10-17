//! ビューポートが受けた出来事: メインでないウインドウへ来た OS の出来事1つを、そのウインドウの egui の入力へ渡すか、メインのウインドウの入力へも渡すか、入力欄が受けたものとするかに振り分ける値。
//! 参照: `_doc/設計/ネイティブ版エディターの使い方.md`「2.5 キーが効くとき」。

#[path = "ビューポートが受けた出来事def/受けたキーの種類def.rs"]
mod 受けたキーの種類def;

use blitz_design::{MValueObject, M不変Data};
use winit::event::WindowEvent;
use 受けたキーの種類def::受けたキーの種類;

/// ビューポートが受けた出来事とは、OS の出来事を受けたビューポートの識別子と、受けたキーの種類と、egui がその出来事で再描画を求めたかと、そのウインドウの入力欄が直前の描画で文字を受け付けていたかの組のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::アプリのウインドウdef) struct ビューポートが受けた出来事 {
    識別子: egui::ViewportId,
    キー: 受けたキーの種類,
    再描画を求めたか: bool,
    文字を打っているか: bool,
}

impl M不変Data for ビューポートが受けた出来事 {}
impl MValueObject for ビューポートが受けた出来事 {}

impl ビューポートが受けた出来事 {
    // 2つの真偽を取り違えないよう、識別子と出来事だけから作り、真偽は名前の付いたメソッドで1つずつ置き換える。
    pub(super) fn from出来事(識別子: egui::ViewportId, 出来事: &WindowEvent, 修飾キー: egui::Modifiers) -> Self {
        Self::from識別子とキー(識別子, 受けたキーの種類::from出来事(出来事, 修飾キー))
    }

    fn from識別子とキー(識別子: egui::ViewportId, キー: 受けたキーの種類) -> Self {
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

    pub(super) fn with文字を打っているか(self, 文字を打っているか: bool) -> Self {
        Self { 文字を打っているか, ..self }
    }

    pub(in crate::アプリのウインドウdef) fn 識別子(&self) -> egui::ViewportId {
        self.識別子
    }

    pub(in crate::アプリのウインドウdef) fn 再描画を求めたか(&self) -> bool {
        self.再描画を求めたか
    }

    /// そのウインドウの egui の入力へ渡す出来事か。文字を打っている最中の取り消しとやり直しのキーは、入力欄の中の取り消しにせずファイルの取り消しとやり直しにするため、渡さない。
    pub(super) fn このウインドウのuiへ渡すか(&self) -> bool {
        !(self.文字を打っているか && self.キー == 受けたキーの種類::取り消しかやり直しのキー)
    }

    /// そのウインドウの入力欄が文字を受け付けているあいだに来たキーの入力か。この入力は、近道のキーとして読まない。
    pub(in crate::アプリのウインドウdef) fn 入力欄が受けたか(&self) -> bool {
        self.文字を打っているか && self.キー == 受けたキーの種類::ほかのキーの入力
    }

    /// メインのウインドウの入力へも渡す出来事か。修飾キーの変化と、取り消しとやり直しのキーと、入力欄が受けていないキーの入力を渡し、近道のキーをどのウインドウからでも効かせる。
    pub(in crate::アプリのウインドウdef) fn メインへも渡すか(&self) -> bool {
        match self.キー {
            受けたキーの種類::修飾キーの変化 | 受けたキーの種類::取り消しかやり直しのキー => true,
            受けたキーの種類::ほかのキーの入力 => !self.文字を打っているか,
            受けたキーの種類::キーでない => false,
        }
    }
}

#[cfg(test)]
#[path = "ビューポートが受けた出来事def/ビューポートが受けた出来事tests.rs"]
mod ビューポートが受けた出来事tests;
