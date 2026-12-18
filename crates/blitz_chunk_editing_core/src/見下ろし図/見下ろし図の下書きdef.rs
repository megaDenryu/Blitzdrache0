//! @explain @see 見下ろし図の下書き: 1つのチャンクの等高線の一覧と粗マスの塗りの一覧の組。高さ場と地表材質の重み(正本)を作る入力であり、正本ではない。
//! 下書きを変える操作は、等高線の一覧か粗マスの塗りの一覧のどちらか一方を置き換えた新しい下書きを返す。
//! 参照: `_doc/計画/ユビキタス言語/エディター/ゲーム開発用エディター/確定した語.md`「見下ろし図の下書き」、`_doc/設計/ネイティブ版エディター基盤.md`「見下ろし図の約束」。

use blitz_design::{MValueObject, M不変Data};

use super::等高線の一覧def::等高線List;
use super::粗マスの塗りの一覧def::粗マスの塗りの一覧;

#[derive(Debug, Clone, PartialEq)]
pub struct 見下ろし図の下書き {
    等高線: 等高線List,
    粗マス: 粗マスの塗りの一覧,
}

impl M不変Data for 見下ろし図の下書き {}
impl MValueObject for 見下ろし図の下書き {}

impl 見下ろし図の下書き {
    /// @explain @contract 新しいチャンクの下書き。等高線は0本、粗マスの一辺は升目8つ、塗りは0件である。下書きの区画を持たないチャンクもこの下書きとして読む。
    pub fn empty() -> Self {
        Self {
            等高線: 等高線List::new(Vec::new()),
            粗マス: 粗マスの塗りの一覧::empty(),
        }
    }

    pub fn new(等高線: 等高線List, 粗マス: 粗マスの塗りの一覧) -> Self {
        Self { 等高線, 粗マス }
    }

    pub fn 等高線の一覧(&self) -> &等高線List {
        &self.等高線
    }

    pub fn 粗マスの塗りの一覧(&self) -> &粗マスの塗りの一覧 {
        &self.粗マス
    }

    /// @explain @contract 空の下書きと同じか。保存の形は、空の下書きのチャンクの区画を書かない。
    pub fn 空か(&self) -> bool {
        *self == Self::empty()
    }

    // @explain 等高線の一覧を置き換えた下書きを返す。
    pub(crate) fn with等高線の一覧(self, 等高線: 等高線List) -> Self {
        Self { 等高線, ..self }
    }

    // @explain 粗マスの塗りの一覧を置き換えた下書きを返す。
    pub(crate) fn with粗マスの塗りの一覧(self, 粗マス: 粗マスの塗りの一覧) -> Self {
        Self { 粗マス, ..self }
    }
}
