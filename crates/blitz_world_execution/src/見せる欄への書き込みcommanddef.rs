//! 見せる欄へ新しい値を書き込む命令と、その命令を断る誤り。

#[path = "見せる欄への書き込みcommanddef/見せる欄への書き込みerrordef.rs"]
mod 見せる欄への書き込みerrordef;

pub use 見せる欄への書き込みerrordef::見せる欄への書き込みError;

use crate::見せる欄def::{見せる欄の値, 見せる欄の指し先};

/// 見せる欄の指し先の欄へ、新しい値を書き込む命令。エディターが作り、ゲームの側が自分の状態へ当てる。
#[derive(Debug, Clone, PartialEq)]
pub struct 見せる欄への書き込みCommand {
    指し先: 見せる欄の指し先,
    値: 見せる欄の値,
}

impl blitz_design::M不変Data for 見せる欄への書き込みCommand {}

impl 見せる欄への書き込みCommand {
    /// 書き込み先の物と欄の組と、書き込む値から命令を作る。
    pub fn new(指し先: 見せる欄の指し先, 値: 見せる欄の値) -> Self {
        Self { 指し先, 値 }
    }

    /// 書き込み先の物と欄の組を貸す。
    pub fn 指し先(&self) -> &見せる欄の指し先 {
        &self.指し先
    }

    /// 書き込む値を貸す。
    pub fn 値(&self) -> &見せる欄の値 {
        &self.値
    }

    /// 書き込み先の見せる物が無いときの誤り。
    pub fn to物が無いerror(&self) -> 見せる欄への書き込みError {
        見せる欄への書き込みError::見せる物が無い {
            物の名前: self.指し先.物の名前().clone()
        }
    }

    /// 書き込み先の見せる欄が無いときの誤り。
    pub fn to欄が無いerror(&self) -> 見せる欄への書き込みError {
        見せる欄への書き込みError::欄が無い { 指し先: self.指し先.clone() }
    }

    /// 書き込み先の欄が読むだけのときの誤り。
    pub fn to書き換えられない欄error(&self) -> 見せる欄への書き込みError {
        見せる欄への書き込みError::書き換えられない欄 { 指し先: self.指し先.clone() }
    }

    /// 書き込む値の種類が欄と合わないときの誤り。
    pub fn to値の種類が欄と合わないerror(&self) -> 見せる欄への書き込みError {
        見せる欄への書き込みError::値の種類が欄と合わない { 指し先: self.指し先.clone() }
    }

    /// 書き込む値が欄の範囲の外のときの誤り。範囲は利用者へ見せる説明の文で渡す。
    pub fn to値が範囲の外error(&self, 範囲: String) -> 見せる欄への書き込みError {
        見せる欄への書き込みError::値が範囲の外 { 指し先: self.指し先.clone(), 範囲 }
    }
}
