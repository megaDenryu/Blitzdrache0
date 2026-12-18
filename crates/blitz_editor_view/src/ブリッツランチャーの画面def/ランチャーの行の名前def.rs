use super::ランチャーの表示行def::ランチャーの表示文;
use blitz_design::{MValueObject, M不変Data};

/// @explain @contract 行の1行目に出す名前と、その名前の出どころ。目印を読めた行は目印のプロジェクトの名前を出し、見つからない行と読めない行はフォルダーの名前(フォルダーの場所の最後の成分)を出す。
/// 目印の名前は、ランチャーが新しく作るときにフォルダーの名前から決めた値であり、その後にフォルダーの名前を変えると、2つは違う。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ランチャーの行の名前 {
    目印の名前(ランチャーの表示文),
    /// @explain フォルダーの名前。目印の名前を読めない行に出す。
    フォルダーの名前(ランチャーの表示文),
}
impl M不変Data for ランチャーの行の名前 {}
impl MValueObject for ランチャーの行の名前 {}
impl ランチャーの行の名前 {
    pub fn 文字列(&self) -> &str {
        match self {
            Self::目印の名前(名前) | Self::フォルダーの名前(名前) => 名前.文字列(),
        }
    }
    /// @explain 目印の名前か。フォルダーの名前を出しているときは偽である。
    pub fn 目印の名前か(&self) -> bool {
        matches!(self, Self::目印の名前(_))
    }
}
