//! @explain @purpose @coupled 編集モードの番号: 道具の編集モードの並びの何番目かを、1から9までで表す値。数字キー1〜9とメニューの編集モードの行が、この番号でモードを選ぶ。
//!
//! 層4は道具の編集モード(選択・造成など)を知らないため、番号だけを渡し、番号をモードへ写すのと、モードの名前を答えるのは道具の画面である。
//! 番号は、道具の画面がツールバーに並べる編集モードの並びの順と同じである。

use blitz_design::{MValueObject, M不変Data};

/// @explain 編集モードの番号とは、道具の編集モードの並びの何番目かを1から数えた、1以上9以下の数のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 編集モードの番号 {
    番号: u8,
}

impl M不変Data for 編集モードの番号 {}
impl MValueObject for 編集モードの番号 {}

impl 編集モードの番号 {
    /// @explain 選べる番号の上限。数字キーの1から9までに当たる。
    pub const 上限: u8 = 9;

    /// @explain 1以上9以下の数から作る。範囲の外なら無い。
    pub fn new(番号: u8) -> Option<Self> {
        (1..=Self::上限).contains(&番号).then_some(Self { 番号 })
    }

    // @purpose @contract エディターの操作の一覧が、定数の表の中で1から9までの番号を書くために使う。
    // 注意: 範囲の外の番号を渡すと、定数の評価が止まってコンパイルが通らない。
    pub(crate) const fn 一覧の番号(番号: u8) -> Self {
        assert!(番号 >= 1 && 番号 <= Self::上限, "編集モードの番号は1以上9以下である");
        Self { 番号 }
    }

    /// @explain 1から数えた番号。
    pub fn 番号(&self) -> u8 {
        self.番号
    }

    /// @explain 0から数えた並びの位置。道具の画面が編集モードの並びから取り出すときに使う。
    pub fn 並びの位置(&self) -> usize {
        usize::from(self.番号 - 1)
    }
}
