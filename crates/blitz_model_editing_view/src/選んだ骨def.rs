//! @explain @contract @see 選んだ骨: 選んでいる骨の識別子と、その骨のうち選んでいる部分の組。
//! 選んだ骨は保存しない画面の状態であり、ファイルに書かず、取り消しの対象にしない。持ち主は層6であり、骨格のファイルごとの姿勢とアニメーションの状態(`姿勢とアニメーションの状態`)が持つ。選んだ骨がモデルの骨格から無くなると、揃える規則が外す。
//! 参照: `_doc/設計/モデル編集の道具の骨格とスキンウェイト/任務2aの設計.md` の決め3と契約5。

use crate::骨の操作の種類def::骨の操作の種類;
use blitz_design::{MValueObject, M不変Data};
use blitz_editor_view::道具の識別子;
use blitz_model_editing_core::{モデルの骨格, 骨の識別子};

use crate::骨の部分def::骨の部分;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 選んだ骨 {
    骨: 骨の識別子,
    部分: 骨の部分,
}

impl M不変Data for 選んだ骨 {}
impl MValueObject for 選んだ骨 {}

impl 選んだ骨 {
    pub(crate) fn 消せるか(self, モード: 道具の識別子, モデルの骨格: &モデルの骨格) -> bool {
        骨の操作の種類::使えるモードか(モード) && モデルの骨格.find骨(self.骨).is_some()
    }

    pub fn from骨と部分(骨: 骨の識別子, 部分: 骨の部分) -> Self {
        Self { 骨, 部分 }
    }

    /// @explain @purpose 選んだ部分だけを替えた値。扱う形が、試しの姿勢を見せるモードで部分を骨全体に読み替えるために使う。
    #[must_use]
    pub(crate) fn with部分(self, 部分: 骨の部分) -> Self {
        Self { 部分, ..self }
    }

    pub fn 骨(&self) -> 骨の識別子 {
        self.骨
    }

    pub fn 部分(&self) -> 骨の部分 {
        self.部分
    }
}
