//! @purpose @explain 起動時に読むシーンの識別。担当するのは「`--scene`の文字列を起動の入口で1回だけ世界の種別へ解き、
//! 以降の設定の引き当てを網羅`match`で書けるようにする」ことである。文字列の正本と見分けの工程は`parse`が、
//! 種別の数え上げは`世界の種別`が、文字列の正本は`シーンの名前`が、ホットリロード検収の差し替えの対は`差し替える生成物の対def`が持つ。
//!
//! 文字列を入口で1回だけ解くのは、同じ名前の比較が設定ごとに散ると、世界を1つ足したときに
//! どの設定が判断を求められているのかを機械が指摘できなくなるためである。

#[path = "シーンの選択/parse.rs"]
mod parse;
#[path = "シーンの選択/シーンの名前.rs"]
mod シーンの名前;
#[path = "シーンの選択/世界の種別.rs"]
mod 世界の種別;
#[path = "シーンの選択/差し替える生成物の対def.rs"]
mod 差し替える生成物の対def;

pub(crate) use シーンの名前::{地形の夜灯り世界のシーン名, 石の小屋の屋内の小物世界のシーン名};
pub(crate) use 世界の種別::{世界Kind, 地形世界Kind, 小物世界Kind, 植生の検収世界Kind};
pub(crate) use 差し替える生成物の対def::差し替える生成物の対;

use std::slice::Iter;

use blitz_engine::アセットID;

use super::{値の引数::try_次の値を読む, 実行の指定の解析Error};

/// @explain 起動時に読むシーン。安定idは実行時アセットの論理名そのものであり、どの世界かの判別は種別が持つ。
pub(crate) struct 起動時シーン {
    安定id: アセットID,
    種別: 世界Kind,
}

impl Default for 起動時シーン {
    /// @explain `--scene`の指定が無い起動が読むシーン。
    fn default() -> Self {
        Self::try_from文字列(シーンの名前::平面板のシーン名).unwrap_or_else(|エラー| panic!("既定のシーンの文字列の定数が不正だった: {エラー}"))
    }
}

impl 起動時シーン {
    /// @explain @contract `--scene`の文字列から起動時シーンを解く。空の文字列は安定idになれないため、ここで型付きの失敗になる。
    pub(crate) fn try_from文字列(文字列: &str) -> Result<Self, 実行の指定の解析Error> {
        let 安定id = アセットID::try_new(文字列).map_err(|エラー| 実行の指定の解析Error::シーン名不正(エラー.to_string()))?;
        Ok(Self {
            安定id,
            種別: parse::文字列から世界の種別を見分ける(文字列),
        })
    }

    /// @explain `--scene`の次の値を読んで、起動時シーンへ解く。値が欠けていれば型付きの失敗になる。
    pub(in crate::cli) fn try_from引数(引数: &mut Iter<String>) -> Result<Self, 実行の指定の解析Error> {
        Self::try_from文字列(try_次の値を読む(引数, "--scene", 実行の指定の解析Error::シーン名不正)?)
    }

    pub(crate) fn 安定id(&self) -> &アセットID {
        &self.安定id
    }

    pub(crate) fn 種別(&self) -> 世界Kind {
        self.種別
    }

    /// @explain ホットリロードの検収がこの世界で上書きする生成物の対。
    pub(crate) fn 差し替える生成物の対(&self) -> 差し替える生成物の対 {
        差し替える生成物の対::from世界の種別(self.種別)
    }
}
