//! 試験用の配置情報: `配置情報の種類の一覧!` の試験が使う2つの種類(石と木)が共有する、識別子と配置情報と固有の欄と、置き場が作るコマンド。
//! 作ったコマンドが受け取った値を運ぶことを試験が見られるよう、置き場はコマンドを、受け取った値から計算した角度を向きに持つ建物の「回す」コマンドにする(`試験用の識別子::試験用の回すコマンドを作る`)。
#![allow(clippy::unwrap_used)]

use std::fmt;

use blitz_design::{MEntity, MEntityIdentifier, MValueObject, M不変Data};
use blitz_math::{ラジアン, 大域メートル, 大域ワールド位置};

use crate::{チャンク座標, 世界のファイル, 世界のファイルCommand, 建物Command, 建物の識別子, 画面に出す名前, 配置情報のTransform, 配置情報の回転, 配置情報の大きさ};

/// 試験用の識別子とは、試験用の種類の配置情報を番号で見分ける値のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct 試験用の識別子(u8);

impl M不変Data for 試験用の識別子 {}
impl MValueObject for 試験用の識別子 {}
impl MEntityIdentifier for 試験用の識別子 {}

impl 試験用の識別子 {
    pub(crate) fn new(番号: u8) -> Self {
        Self(番号)
    }

    /// 並びの中から、この識別子の配置情報を探す。石と木の配置情報置き場の `find配置情報` が使う。
    pub(crate) fn find並びの中の配置情報<回転, 大きさ>(self, 並び: Vec<試験用の配置情報<回転, 大きさ>>) -> Option<試験用の配置情報<回転, 大きさ>> {
        並び.into_iter().find(|配置情報| 配置情報.識別子 == self)
    }

    /// この識別子の表記の建物を角度へ回す建物のコマンド。置き場が受け取った値を、試験がコマンドの向きとして読むために使う。
    pub(crate) fn 試験用の回すコマンドを作る(self, ファイル: &世界のファイル, 角度: ラジアン) -> 世界のファイルCommand {
        let 範囲 = ファイル.区画割り().チャンクの格子点の範囲(チャンク座標::原点()).unwrap();
        建物Command::回す {
            範囲,
            識別子: 建物の識別子::try_new(self.to_string()).unwrap(),
            向き: 角度,
        }
        .into()
    }
}

impl fmt::Display for 試験用の識別子 {
    fn fmt(&self, 書き出し先: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(書き出し先, "番号{}", self.0)
    }
}

/// 試験用の配置情報とは、識別子と画面に出す名前とTransformの組のことである。定義はどれも「試験用の定義」であり、位置は番号を東の成分に持つ。
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct 試験用の配置情報<回転, 大きさ> {
    識別子: 試験用の識別子,
    名前: 画面に出す名前,
    transform: 配置情報のTransform<回転, 大きさ>,
}

impl<回転: 配置情報の回転, 大きさ: 配置情報の大きさ> 試験用の配置情報<回転, 大きさ> {
    pub(crate) fn new(番号: u8, 名前: &str, 回転: 回転, 大きさ: 大きさ) -> Self {
        let 位置 = 大域ワールド位置::new(大域メートル::new(f64::from(番号)), 大域メートル::new(0.0), 大域メートル::new(0.0));
        Self {
            識別子: 試験用の識別子::new(番号),
            名前: 画面に出す名前::try_new(名前.to_owned()).unwrap(),
            transform: 配置情報のTransform::new(位置, 回転, 大きさ),
        }
    }
}

impl<回転, 大きさ> MEntity for 試験用の配置情報<回転, 大きさ> {
    type 識別子 = 試験用の識別子;

    fn 識別子(&self) -> &試験用の識別子 {
        &self.識別子
    }
}

impl<回転: 配置情報の回転 + 'static, 大きさ: 配置情報の大きさ + 'static> crate::配置情報::配置情報 for 試験用の配置情報<回転, 大きさ> {
    type 定義の識別子 = &'static str;
    type 回転 = 回転;
    type 大きさ = 大きさ;

    fn 定義の識別子(&self) -> &'static str {
        "試験用の定義"
    }

    fn 定義の表示名(&self) -> &str {
        "試験用の定義の表示名"
    }

    fn transform(&self) -> 配置情報のTransform<回転, 大きさ> {
        self.transform
    }

    fn 画面に出す名前(&self) -> &画面に出す名前 {
        &self.名前
    }
}

/// 試験用の固有の欄とは、石が持つ固有の欄のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum 試験用の固有の欄 {
    /// 石の重さの欄。
    重さ,
}

impl M不変Data for 試験用の固有の欄 {}
impl MValueObject for 試験用の固有の欄 {}
