//! @explain ワーカーが返す地形のシーンと中身、読込量、所要時間と型付き失敗。

use std::time::Duration;

use crate::streaming::リセット世代def::リセット世代;
use crate::{シーンデータ, チャンク座標, 実行時シーンのreadError};

use super::チャンクの中身の読込Result;

/// @contract 読込量は地形と読めた中身の2つのファイルの長さの和である。
#[derive(Debug)]
pub struct チャンク読込成果 {
    pub 地形: シーンデータ,
    pub 中身: チャンクの中身の読込Result,
    pub 読込バイト数: usize,
    pub 所要時間: Duration,
}

#[derive(Debug)]
pub struct チャンク読込完了 {
    チャンク: チャンク座標,
    世代: リセット世代,
    結果: Result<チャンク読込成果, 実行時シーンのreadError>,
}

impl チャンク読込完了 {
    pub(super) fn new(チャンク: チャンク座標, 世代: リセット世代, 結果: Result<チャンク読込成果, 実行時シーンのreadError>) -> Self {
        Self { チャンク, 世代, 結果 }
    }

    pub fn チャンク(&self) -> チャンク座標 {
        self.チャンク
    }

    /// @explain @purpose 読込を投入した時点のリセット世代。座標だけでは、リセットの前後で同じ座標へ並んだ2件の読込を区別できない。
    pub fn 世代(&self) -> リセット世代 {
        self.世代
    }

    /// @contract 地形を読めなかったときだけ失敗を返す。中身を読めなかったことは成果の`中身`が運ぶ。
    pub fn try_結果(self) -> Result<チャンク読込成果, 実行時シーンのreadError> {
        self.結果
    }
}
