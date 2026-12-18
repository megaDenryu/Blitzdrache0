//! @explain @contract @see @purpose @coupled 選んだUVの層と面の角の選択: UV のパネルが UV の層を選んでいるあいだだけ有る、選んだ層と、その層で選んだ面の角の識別子の集合と、欄で左ボタンを押してから離すまでのドラッグの途中の組。保存せず、コマンドにせず、取り消しの対象にしない(作戦の決め4)。
//! 選んだ面の角とドラッグの途中は、選んだ層の面の角を指すので、層を選んでいないときには持てない。3つを別々のフィールドで持つと、層を選んでいないのに面の角を選んでいる組が型の上で表せてしまい、層を選び替えるか外すたびに、残りの2つを捨て忘れないように書く必要があった。1つの値にして、層を選び替えるか外すと値ごと替わり、前の層の選択が残らないようにする。
//! 選んだ面の角の集合は、`Arc` で共有して持つ。欄の出来事(ポインタが動くたびを含む)ごとにパネルの値を作り直すとき、集合の複製を作らず、参照の数を増やすだけで済ませるためである。
//! 選んだ層が映しているファイルの UV の層かの検査は、ファイルを読むたびに UV のパネルが行う(`UVのパネル::withファイルに揃えた値`)。

#[path = "選んだuvの層と面の角の選択def/左ボタンを離した結果の計算.rs"]
mod 左ボタンを離した結果の計算;
#[path = "選んだuvの層と面の角の選択def/描く位置を揃える.rs"]
mod 描く位置を揃える;

use std::collections::BTreeSet;
use std::sync::Arc;

use super::uvの層の控えdef::{UVの層の控え, 選んだUVの位置List};
use super::uvの層の控えの元def::UVの層の控えの元;
use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::面の角の識別子;
use sengen_egui::欄の上の位置;

use super::uvの選び方def::UVの選び方;
use super::ドラッグの区間def::拾う範囲;
use super::共有される面の角の識別子set::共有される面の角の識別子Set;
use super::左ボタンのドラッグの途中def::左ボタンのドラッグの途中;
use super::面の角を拾えるuvの層def::面の角を拾えるUVの層;
use crate::選んだ層def::選んだ層;

/// @proof 選んだUVの層と面の角の選択とは、UV のパネルが選んでいる UV の層と、その層で選んだ面の角の識別子の集合と、欄で左ボタンを押してから離すまでのドラッグの途中(押していなければ無い)の組のことである。
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct 選んだUVの層と面の角の選択 {
    表示: UVの層の表示,
    面の角set: Arc<共有される面の角の識別子Set>, // 選んだ層の面の角の識別子
    ドラッグ: Option<左ボタンのドラッグの途中>,  // 欄で左ボタンを押してから離すまでだけ有る
}

#[derive(Debug, Clone, PartialEq)]
enum UVの層の表示 {
    未取得(選んだ層),
    取得済み { 控え: Arc<UVの層の控え>, 選んだ位置: Arc<選んだUVの位置List> },
}

impl M不変Data for 選んだUVの層と面の角の選択 {}
impl MValueObject for 選んだUVの層と面の角の選択 {}

impl 選んだUVの層と面の角の選択 {
    /// @explain 層を選んだばかりの、面の角を選んでいない、ドラッグしていない値。
    pub(crate) fn from選んだ層(選んだ層: 選んだ層) -> Self {
        Self {
            表示: UVの層の表示::未取得(選んだ層),
            面の角set: Arc::default(),
            ドラッグ: None,
        }
    }

    pub(crate) fn 選んだ層(&self) -> 選んだ層 {
        match &self.表示 {
            UVの層の表示::未取得(層) => *層,
            UVの層の表示::取得済み { 控え, .. } => match 控え.元() {
                UVの層の控えの元::選んだUVの層(層) => 層,
                UVの層の控えの元::積み重ねの一番上 => panic!("選んだ UV の層の選択が持つ控えは、選んだ UV の層を元にして作る(`UVの層の控え::find`)という不変条件が破れた"),
            },
        }
    }

    pub(crate) fn 面の角set(&self) -> &BTreeSet<面の角の識別子> {
        self.面の角set.面の角set()
    }

    pub(crate) fn 選んだ面の角の数(&self) -> usize {
        self.面の角set.面の角set().len()
    }

    /// @explain 欄で左ボタンを押してから離すまでのドラッグの途中。押していなければ無い。
    pub(crate) fn ドラッグ(&self) -> Option<&左ボタンのドラッグの途中> {
        self.ドラッグ.as_ref()
    }

    #[must_use]
    pub(crate) fn withドラッグ(&self, ドラッグ: 左ボタンのドラッグの途中) -> Self {
        Self {
            ドラッグ: Some(ドラッグ), ..self.clone()
        }
    }

    /// @explain ポインタが動いた後の値。ドラッグの途中が無ければ変えない。
    #[must_use]
    pub(crate) fn withドラッグの今の位置(&self, 位置: 欄の上の位置) -> Self {
        Self {
            ドラッグ: self.ドラッグ.as_ref().map(|ドラッグ| ドラッグ.with今の位置(位置)),
            ..self.clone()
        }
    }

    /// @explain ドラッグの途中の値を捨てた値。選んだ面の角は変えない。
    #[must_use]
    pub(crate) fn withドラッグを取りやめた値(&self) -> Self {
        Self { ドラッグ: None, ..self.clone() }
    }

    /// @explain 拾う範囲で面の角を拾い、選んだ面の角を置き換えた値。ドラッグの途中の状態は変えない。
    #[must_use]
    pub(crate) fn with拾った面の角(&self, 範囲: 拾う範囲, 選び方: UVの選び方, 拾える層: &面の角を拾えるUVの層<'_>) -> Self {
        let 面の角set = 拾える層.calc選んだ面の角set(範囲, 選び方);
        Self {
            表示: UVの層の表示::from控え(拾える層.控え().clone(), &面の角set),
            面の角set: Arc::new(共有される面の角の識別子Set::new(面の角set)),
            ドラッグ: self.ドラッグ.clone(),
        }
    }
}
