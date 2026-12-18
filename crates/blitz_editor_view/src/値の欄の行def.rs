//! @explain 値の欄の行: 値の欄(`確定前の欄の変更::値の欄を組む`)の1行の記述。名前と値の行と、軸3つの行の2つがある。
//! どちらも、左に見出し、右に値の部品を1行に置き、見出しの列の幅は同じ値の欄の中でそろえる。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::インスペクターの欄;

use crate::軸3つの欄の行;

#[derive(Debug, Clone, PartialEq)]
pub enum 値の欄の行<欄の識別子> {
    /// @explain 左に見出し、右に欄の値に合う部品を置く1行。色の欄は、色の見本と赤・緑・青の3つの数の欄を置く。
    名前と値(インスペクターの欄<欄の識別子>),
    /// @explain @purpose 左に見出し、右に軸の表記を前に添えた3つの数の欄を置く1行。大きさが名前と値の行と大きく違うため、箱に入れて持つ。
    軸3つ(Box<軸3つの欄の行<欄の識別子>>),
}

impl<欄の識別子: M不変Data> M不変Data for 値の欄の行<欄の識別子> {}
impl<欄の識別子: MValueObject> MValueObject for 値の欄の行<欄の識別子> {}
