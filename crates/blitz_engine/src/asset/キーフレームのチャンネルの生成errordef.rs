//! キーフレームのチャンネルの生成が返す失敗型。

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum チャンネルの生成Error {
    #[error("チャンネルの時刻列の{添字}番目が非有限である")]
    時刻が非有限 { 添字: usize },
    #[error("チャンネルの時刻が{時刻数}件、値が{値数}件で、数が食い違う")]
    時刻数と値数が食い違う { 時刻数: usize, 値数: usize },
    #[error("チャンネルの時刻列の{添字}番目が、1つ前の時刻より大きくない")]
    時刻が昇順でない { 添字: usize },
}
