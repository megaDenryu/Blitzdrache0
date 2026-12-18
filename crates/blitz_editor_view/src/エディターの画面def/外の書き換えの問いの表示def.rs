//! @explain @purpose 外の書き換えの問いの表示: 外で書き換えられていたために断られた保存の問いのうち、エディターの中の確認の画面が出す材料。層6が、答え待ちの問いの列の先頭から作って画面へ渡す。
//! 画面は列を知らない。渡された値を描くだけであり、どのファイルの問いか(シーンのファイルかパネルのファイルか)も知らない。答えは `画面の操作::外の書き換えの問いに答えた` で層6へ戻る。

use crate::画面の文;
use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::外の書き換えKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 外の書き換えの問いの表示 {
    保存先の表記: 画面の文,
    起きたこと: 外の書き換えKind,
    ほかの件数: usize,
}

impl M不変Data for 外の書き換えの問いの表示 {}
impl MValueObject for 外の書き換えの問いの表示 {}

impl 外の書き換えの問いの表示 {
    /// @explain 保存先の表記と、断った理由の種類と、先頭のほかに答え待ちの問いが何件あるかから作る。
    pub fn new(保存先の表記: 画面の文, 起きたこと: 外の書き換えKind, ほかの件数: usize) -> Self {
        Self {
            保存先の表記, 起きたこと, ほかの件数
        }
    }

    pub(super) fn 保存先の表記(&self) -> &画面の文 {
        &self.保存先の表記
    }

    pub(super) fn 起きたこと(&self) -> 外の書き換えKind {
        self.起きたこと
    }

    /// @explain 先頭のほかに答え待ちの問いが何件あるか。
    pub(super) fn ほかの件数(&self) -> usize {
        self.ほかの件数
    }
}
