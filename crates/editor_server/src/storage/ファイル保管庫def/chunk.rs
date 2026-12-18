//! @explain @contract チャンクの構造・高さ格子・材質重みの読み書き。持つのはチャンクを並べる親ディレクトリのパスだけであり、大域世界側のパスには触れない。

use super::jsonの入出力::{try_json構造体を保存する, try_json構造体を読む, try_バイナリを保存する, try_バイナリを読む};
use super::編集データディレクトリdef::{チャンクディレクトリの親のパス, 編集データディレクトリ};
use crate::resource::{チャンクの高さ編集, チャンク座標, チャンク構造, 地表材質の重み, 読み込んだチャンク構造の版};
use crate::storage::{保存要求Error, 正本ファイルのreadError};

#[derive(Clone)]
pub(super) struct チャンクの保管係 {
    チャンク置き場: チャンクディレクトリの親のパス,
}

impl チャンクの保管係 {
    pub(super) fn new(ディレクトリ: &編集データディレクトリ) -> Self {
        Self {
            チャンク置き場: ディレクトリ.チャンクディレクトリの親のパス().clone(),
        }
    }

    /// @purpose @explain @see 保存済みのJSONは道路が1本だけだった頃の形のこともあるため、版を判別してから最新の形へ変換する
    /// (参照: `resource/チャンクの構造の版.rs`)。
    pub(super) fn try_構造を読む(&self, 座標: チャンク座標) -> Result<Option<チャンク構造>, 正本ファイルのreadError> {
        let 読み込んだ版: Option<読み込んだチャンク構造の版> = try_json構造体を読む(self.チャンク置き場.チャンク(座標).構造())?;
        読み込んだ版.map(読み込んだチャンク構造の版::try_into最新の形).transpose().map_err(Into::into)
    }

    /// @contract @purpose 上書きの前に既存の正本を読み直し、読めないチャンクへの保存を拒む。移行できない旧版が残っているチャンクは、
    /// 画面が中身を読めないまま新しい内容で上書きすると、旧版だけが持っていた建物(塔・宝箱)の位置が復元不能に消える。
    pub(super) fn try_構造を検証して保存する(&self, 座標: チャンク座標, データ: チャンク構造) -> Result<(), 保存要求Error> {
        self.try_構造を読む(座標)?;
        データ.check()?;
        try_json構造体を保存する(self.チャンク置き場.チャンク(座標).構造(), &データ)
    }

    pub(super) fn try_高さ格子を読む(&self, 座標: チャンク座標) -> Result<Option<Vec<u8>>, 正本ファイルのreadError> {
        try_バイナリを読む(self.チャンク置き場.チャンク(座標).高さ格子())
    }

    pub(super) fn try_高さ格子を検証して保存する(&self, 座標: チャンク座標, 格子: チャンクの高さ編集) -> Result<(), 保存要求Error> {
        try_バイナリを保存する(self.チャンク置き場.チャンク(座標).高さ格子(), 格子.バイト列())
    }

    pub(super) fn try_材質重みを読む(&self, 座標: チャンク座標) -> Result<Option<Vec<u8>>, 正本ファイルのreadError> {
        try_バイナリを読む(self.チャンク置き場.チャンク(座標).材質重み())
    }

    pub(super) fn try_材質重みを検証して保存する(&self, 座標: チャンク座標, 重み: 地表材質の重み) -> Result<(), 保存要求Error> {
        try_バイナリを保存する(self.チャンク置き場.チャンク(座標).材質重み(), 重み.バイト列())
    }
}
