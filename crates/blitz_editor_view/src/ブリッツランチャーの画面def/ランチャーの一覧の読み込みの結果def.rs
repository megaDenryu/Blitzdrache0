use crate::画面の文;
use blitz_design::{MValueObject, M不変Data};

/// @explain @contract 一覧のファイルを読んだ結果。起動のときと、ウインドウが前に出たときの読み直しで決まる。利用者の操作の結果の知らせとは別に持ち、次の知らせに上書きされない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ランチャーの一覧の読み込みの結果 {
    読めた,
    /// @explain 一覧のファイルを読めず、一覧は空で開いている。読めなかった理由を持つ。
    読めなかった(画面の文),
}
impl M不変Data for ランチャーの一覧の読み込みの結果 {}
impl MValueObject for ランチャーの一覧の読み込みの結果 {}
impl ランチャーの一覧の読み込みの結果 {
    /// @explain 読めなかったときの理由。読めたときは無い。
    pub fn 読めなかった理由(&self) -> Option<&画面の文> {
        match self {
            Self::読めた => None,
            Self::読めなかった(理由) => Some(理由),
        }
    }
}
