//! メニューの見出し: メニューバーと操作の一覧に共通の並びと名前。
use blitz_design::{MValueObject, M不変Data};

/// メニューの見出しとは、メニューバーに並ぶ5つのメニューのどれかのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum メニューの見出し {
    /// ファイル。
    ファイル,
    /// 編集。
    編集,
    /// 表示。
    表示,
    /// 道具。
    道具,
    /// ヘルプ。
    ヘルプ,
}
impl M不変Data for メニューの見出し {}
impl MValueObject for メニューの見出し {}
impl メニューの見出し {
    /// 左から並べる順の見出し。
    pub const 全部: [Self; 5] = [Self::ファイル, Self::編集, Self::表示, Self::道具, Self::ヘルプ];
    /// メニューの名前。
    pub fn 表記(self) -> &'static str {
        match self {
            Self::ファイル => "ファイル",
            Self::編集 => "編集",
            Self::表示 => "表示",
            Self::道具 => "道具",
            Self::ヘルプ => "ヘルプ",
        }
    }
}
