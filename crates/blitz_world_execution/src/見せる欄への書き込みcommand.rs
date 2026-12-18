//! @explain 見せる欄へ新しい値を書き込む命令と、その命令を断るエラー。

#[path = "見せる欄への書き込みcommand/見せる欄への書き込みerror.rs"]
mod 見せる欄への書き込みerror;

pub use 見せる欄への書き込みerror::見せる欄への書き込みError;

use crate::見せる欄def::{見せる欄の値, 見せる欄の指し先};

/// @explain @contract 見せる欄の指し先の欄へ、新しい値を書き込む命令。エディターが作り、世界実行が見せる物の一覧と突き合わせて確認し、ゲームの側が自分の状態へ当てる。
/// 値が選択肢のとき、ゲームが読むのは今の名前だけであり、選べる名前の一覧は読まない(一覧の食い違いはゲームが扱わない)。
#[derive(Debug, Clone, PartialEq)]
pub struct 見せる欄への書き込みCommand {
    指し先: 見せる欄の指し先,
    値: 見せる欄の値,
}

impl blitz_design::M不変Data for 見せる欄への書き込みCommand {}

impl 見せる欄への書き込みCommand {
    pub fn from指し先と値(指し先: 見せる欄の指し先, 値: 見せる欄の値) -> Self {
        Self { 指し先, 値 }
    }

    pub fn 指し先(&self) -> &見せる欄の指し先 {
        &self.指し先
    }

    pub fn 値(&self) -> &見せる欄の値 {
        &self.値
    }

    pub fn to物が無いerror(&self) -> 見せる欄への書き込みError {
        見せる欄への書き込みError::見せる物が無い {
            物の名前: self.指し先.物の名前().clone()
        }
    }

    pub fn to欄が無いerror(&self) -> 見せる欄への書き込みError {
        見せる欄への書き込みError::欄が無い { 指し先: self.指し先.clone() }
    }

    pub fn to書き換えられない欄error(&self) -> 見せる欄への書き込みError {
        見せる欄への書き込みError::書き換えられない欄 { 指し先: self.指し先.clone() }
    }

    pub fn to値の種類が欄と合わないerror(&self) -> 見せる欄への書き込みError {
        見せる欄への書き込みError::値の種類が欄と合わない { 指し先: self.指し先.clone() }
    }

    /// @explain 書き込む値が欄の範囲の外のときのエラー。範囲は利用者へ見せる説明の文で渡す。
    pub fn to値が範囲の外error(&self, 範囲: String) -> 見せる欄への書き込みError {
        見せる欄への書き込みError::値が範囲の外 { 指し先: self.指し先.clone(), 範囲 }
    }
}
