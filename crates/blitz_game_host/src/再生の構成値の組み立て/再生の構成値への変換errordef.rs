//! シーンの既定へホストの上書きを当てて再生の構成値を組めなかった失敗。
//! 起動引数の誤りの型をこのクレートへ入れないため、失敗は見え方の方式と天空配線の型のまま返し、ホストが自分の誤りへ写す。

use blitz_appearance::フレームの組み立ての整合の確認Error;
use blitz_render::レンダラーError;
use thiserror::Error;

/// シーンの既定へホストの上書きを当てて再生の構成値を組めなかった失敗。
#[derive(Debug, Error)]
pub enum 再生の構成値への変換Error {
    /// 上書きを当てた見え方の方式が、互いに組み合わせられない選択を持つ。
    #[error(transparent)]
    見え方の方式が組み合わせられない(#[from] フレームの組み立ての整合の確認Error),
    /// 天空の見え方を作れず、天空配線を組めない。
    #[error(transparent)]
    天空配線を組めない(#[from] レンダラーError),
}
