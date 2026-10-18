//! キーフレームのチャンネルの生成が返す失敗型。

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum チャンネルの生成Error {
    #[error("チャンネルの時刻列の{添字}番目が非有限である")]
    時刻が非有限 { 添字: usize },
}
