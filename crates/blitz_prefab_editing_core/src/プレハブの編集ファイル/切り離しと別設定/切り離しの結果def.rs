//! @explain @see 切り離しの結果: インスタンスを切り離すコマンドを組んだ結果。コマンドと、コピーへ反映できずに捨てる値と、切り離すと対象を失う置く側の宣言を持つ。画面は、捨てる値と対象を失う宣言を確認の画面に並べてから、コマンドを適用する。
//! 参照: `_doc/設計/プレハブの公開パラメータの実装の設計.md` の決め10・契約5の4。

use blitz_design::{MValueObject, M不変Data};

use super::{インスタンスの切り離し, 捨てる値};
use crate::{プレハブCommand, 公開パラメータの識別子};

#[derive(Debug, Clone, PartialEq)]
pub struct 切り離しの結果 {
    切り離し: インスタンスの切り離し,
    捨てる値list: Vec<捨てる値>,
    対象を失う宣言list: Vec<公開パラメータの識別子>,
}

impl M不変Data for 切り離しの結果 {}
impl MValueObject for 切り離しの結果 {}

impl 切り離しの結果 {
    pub(super) fn from切り離しと捨てる値listと対象を失う宣言list(切り離し: インスタンスの切り離し, 捨てる値list: Vec<捨てる値>, 対象を失う宣言list: Vec<公開パラメータの識別子>) -> Self {
        Self {
            切り離し, 捨てる値list, 対象を失う宣言list
        }
    }

    pub fn 切り離し(&self) -> &インスタンスの切り離し {
        &self.切り離し
    }

    /// @explain コピーへ反映できずに捨てる、インスタンスの値。識別子の順である。
    pub fn 捨てる値list(&self) -> &[捨てる値] {
        &self.捨てる値list
    }

    /// @explain 切り離すと対象を失う置く側の宣言(切り離すインスタンスを差し込み口にした宣言と、コピーの中へ付け替えられない内側の公開パラメータの宣言)。識別子の順である。
    pub fn 対象を失う宣言list(&self) -> &[公開パラメータの識別子] {
        &self.対象を失う宣言list
    }

    pub fn intoコマンド(self) -> プレハブCommand {
        プレハブCommand::インスタンスを切り離す(self.切り離し)
    }
}
