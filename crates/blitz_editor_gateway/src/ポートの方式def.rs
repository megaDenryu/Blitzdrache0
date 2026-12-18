//! @explain ポートの方式。待ち受けるポート番号の決め方。

use crate::ポート番号;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ポートの方式 {
    /// @explain OS が空き番号を選ぶ。
    ランダム,
    /// @explain @contract 指定した番号で待ち受ける。その番号を使えない(使用中・OS の除外範囲・排他で使われているなど)なら起動を失敗させる。
    固定(ポート番号),
    /// @explain @contract 指定した番号で待ち受ける。どの理由でも使えなければランダムにする。ランダムも失敗したときだけ起動を失敗させる。
    優先(ポート番号),
}
