//! 操作の区分: 操作登録表の行が属する区分。全部の機能の一覧が見出しを並べる順と名前を持つ。
//! 参照: `_doc/設計/エディターの起動とメニューの設計.md`「1. 操作登録表」、`_doc/設計/ネイティブ版エディターの使い方.md`「2.2 すべての機能とツールバー」。
use blitz_design::{MValueObject, M不変Data};

/// 操作の区分とは、操作登録表の行が属する、ファイル・編集・表示・道具・再生・ヘルプのどれかのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 操作の区分 {
    /// ファイル。
    ファイル,
    /// 編集。
    編集,
    /// 表示。
    表示,
    /// 道具。
    道具,
    /// 再生。再生を持つエディターだけが出す。
    再生,
    /// ヘルプ。
    ヘルプ,
}
impl M不変Data for 操作の区分 {}
impl MValueObject for 操作の区分 {}
impl 操作の区分 {
    /// 上から並べる順の区分。
    pub const 全部: [Self; 6] = [Self::ファイル, Self::編集, Self::表示, Self::道具, Self::再生, Self::ヘルプ];
    /// 区分の名前。
    pub fn 表記(self) -> &'static str {
        match self {
            Self::ファイル => "ファイル",
            Self::編集 => "編集",
            Self::表示 => "表示",
            Self::道具 => "道具",
            Self::再生 => "再生",
            Self::ヘルプ => "ヘルプ",
        }
    }
}
