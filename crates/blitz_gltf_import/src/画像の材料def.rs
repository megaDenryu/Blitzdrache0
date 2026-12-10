//! 画像の材料: 契約a1 の4。取り込む材質が基本色の画像として使う画像1枚。まだ復号しない。

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::画像の名前;

/// 画像の材料とは、画像の名前と、符号化したバイト列(PNG か JPEG。まだ復号しない)の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 画像の材料 {
    名前: 画像の名前,
    符号化したバイト列: Vec<u8>,
}

impl M不変Data for 画像の材料 {}
impl MValueObject for 画像の材料 {}

impl 画像の材料 {
    /// 名前と符号化したバイト列から作る。
    pub(crate) fn from名前と符号化したバイト列(名前: 画像の名前, 符号化したバイト列: Vec<u8>) -> Self {
        Self { 名前, 符号化したバイト列 }
    }

    /// 画像の名前。
    pub(crate) fn 名前(&self) -> &画像の名前 {
        &self.名前
    }

    /// 符号化したバイト列。
    pub(crate) fn 符号化したバイト列(&self) -> &[u8] {
        &self.符号化したバイト列
    }
}
