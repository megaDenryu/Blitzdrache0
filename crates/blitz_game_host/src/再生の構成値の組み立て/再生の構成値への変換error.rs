//! @explain @purpose シーンの既定へホストの上書きを当てて再生の構成値を組めなかった失敗。
//! 起動引数のエラー型をこのクレートへ入れないため、失敗は見え方の方式・基準ライティング・天空配線の型のまま返し、ホストが自分のエラーへ変換する。

use blitz_appearance::フレームの組み立ての整合の確認Error;
use blitz_render::{ライティング入力Error, レンダラーError};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum 再生の構成値への変換Error {
    #[error(transparent)]
    見え方の方式が組み合わせられない(#[from] フレームの組み立ての整合の確認Error),
    /// @explain 上書きしたキャスター余白か最大影距離が検証を満たさず、基準ライティングを組めない。
    #[error("基準ライティングの多段設定の上書きが検証を満たさない: {0}")]
    基準ライティングを組めない(#[from] ライティング入力Error),
    /// @explain 天空の見え方を作れず、天空配線を組めない。
    #[error(transparent)]
    天空配線を組めない(#[from] レンダラーError),
}
