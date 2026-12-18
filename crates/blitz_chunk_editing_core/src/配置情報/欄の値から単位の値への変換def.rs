//! @proof @explain @contract @purpose 欄の値から単位の値への変換: 層3の `欄の値` を、配置情報の値に要る単位の値(文字列・大域メートル・ラジアン・単精度の倍率)へ変換するメソッドを `欄の値` へ足すトレイト。
//! 欄の値の種類が欄と違えば `欄の値の種類が違う`、値が有限でなければ対応する生成の失敗を返す。
//! 層3の型へ固有のメソッドを足せないため、このクレートの中だけのトレイトで `欄の値` へ足す。

use blitz_editor_core::欄の値;
use blitz_math::{try_to単精度の無次元量, ラジアン, 大域メートル};

use crate::{配置情報の値の生成Error, 配置情報の欄の適用Error};

// @proof 欄の値から単位の値への変換とは、欄の値を、配置情報の値に要る単位の値へ変換するメソッドの組のことである。
pub(crate) trait 欄の値から単位の値への変換 {
    // @explain 文字列の欄の文字列。
    fn try_to文字列(&self) -> Result<&str, 配置情報の欄の適用Error>;
    // @explain メートルの欄の有限の長さ。
    fn try_to大域メートル(&self) -> Result<大域メートル, 配置情報の欄の適用Error>;
    // @explain 度の欄の有限の角度。
    fn try_toラジアン(&self) -> Result<ラジアン, 配置情報の欄の適用Error>;
    // @contract 倍率の欄から取り出す単精度の値。正の値かどうかは、大きさの型を作るときに確認する。
    fn try_to単精度の倍率(&self) -> Result<f32, 配置情報の欄の適用Error>;
}

impl 欄の値から単位の値への変換 for 欄の値 {
    fn try_to文字列(&self) -> Result<&str, 配置情報の欄の適用Error> {
        self.as文字列().ok_or(配置情報の欄の適用Error::欄の値の種類が違う)
    }

    fn try_to大域メートル(&self) -> Result<大域メートル, 配置情報の欄の適用Error> {
        let 数 = self.asメートル().ok_or(配置情報の欄の適用Error::欄の値の種類が違う)?;
        大域メートル::try_new(数.値()).map_err(|_| 配置情報の値の生成Error::位置が有限でない.into())
    }

    fn try_toラジアン(&self) -> Result<ラジアン, 配置情報の欄の適用Error> {
        let 数 = self.as度().ok_or(配置情報の欄の適用Error::欄の値の種類が違う)?;
        try_to単精度の無次元量(数.値()).map(ラジアン::度から).map_err(|_| 配置情報の値の生成Error::角度が有限でない.into())
    }

    fn try_to単精度の倍率(&self) -> Result<f32, 配置情報の欄の適用Error> {
        let 数 = self.as倍率().ok_or(配置情報の欄の適用Error::欄の値の種類が違う)?;
        try_to単精度の無次元量(数.値()).map_err(|_| 配置情報の値の生成Error::倍率が正の有限値でない.into())
    }
}
