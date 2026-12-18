//! @purpose @contract 自動露出の時間適応へ渡す経過秒の作り方。呼び出し側は実行の種類から選び、この層へ起動モードを持ち込まない。

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 自動露出の経過秒の進め方 {
    /// @explain @contract 経過秒源は前フレームからの実時間を使い、初回は0秒、上限は0.25秒とする。
    実時間で進める,
    /// @explain 経過秒源は実時間を読まず、毎フレーム1/60秒を使う。
    固定の刻みで進める,
}
