//! @explain @purpose 音の波形の実行時形式の読み書きで返す型付きエラー。共通ヘッダー・境界検査の失敗と、標本化周波数・チャンネルの数・標本の数の範囲・整合の失敗をまとめる。
//! 種別ごとの検査を種別ごとの語彙へ置く理由は、`高さ場の実行時形式の読み書きerror.rs` と同じである。

use blitz_audio::音の波形の生成Error;

use super::アセットの実行時形式の読み書きError;
use super::バイト列の読み書きerror::バイト列の読み書きError;
use super::共通ヘッダーの読み書きerror::共通ヘッダーの読み書きError;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 音の波形の実行時形式の読み書きError {
    /// @explain 共通ヘッダーかバイト列の境界の失敗。
    #[error(transparent)]
    共通形式の失敗(#[from] アセットの実行時形式の読み書きError),
    /// @explain 標本化周波数・チャンネルの数・標本の数のどれかが、音の波形として成り立たなかった。
    #[error(transparent)]
    音の波形の内容の失敗(#[from] 音の波形の生成Error),
    /// @explain チャンネルの数の値が `u16` の範囲に収まらなかった。
    #[error("音の波形のチャンネルの数が `u16` の範囲に収まらない: {値}")]
    チャンネルの数が範囲外 {
        値: u32,
    },
    /// @explain 宣言された標本の数に必要なバイト数が、残りのバイト数と合わなかった。
    #[error("音の波形の標本の列は{期待}バイトのはずだが、残りは{実際}バイトである")]
    標本の列の長さが合わない {
        /// @explain 標本の数から求めたバイト数。
        期待: u64,
        /// @explain 残りのバイト数。
        実際: usize,
    },
}

impl From<共通ヘッダーの読み書きError> for 音の波形の実行時形式の読み書きError {
    fn from(エラー: 共通ヘッダーの読み書きError) -> Self {
        Self::共通形式の失敗(エラー.into())
    }
}

impl From<バイト列の読み書きError> for 音の波形の実行時形式の読み書きError {
    fn from(エラー: バイト列の読み書きError) -> Self {
        Self::共通形式の失敗(エラー.into())
    }
}
