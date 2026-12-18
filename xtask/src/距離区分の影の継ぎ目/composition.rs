//! @explain @contract どの世界のどの構図で継ぎ目を見るかと、構図ごとに変わる起動の材料。
//! 受け取るのは引数の文字列、返すのは構図と、その構図が要る世界・アセットルート・視点・判定の強さである。
//!
//! 検証用地形世界は5×5チャンクの受光面へ植生の群が影を落とす構図であり、4距離区分すべてに影の画素が出る。

#[path = "composition/アセットの準備.rs"]
mod アセットの準備;
#[path = "composition/継ぎ目を見る構図が課す判定の強さ.rs"]
mod 継ぎ目を見る構図が課す判定の強さ;

use super::error::距離区分の継ぎ目の検収Error;
use crate::verify::{コード健康診断の出力ルート, 多段影の継ぎ目の検収のパス};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum 継ぎ目を見る構図 {
    検証用地形世界, // 5×5チャンクの検証用地形世界
}

impl 継ぎ目を見る構図 {
    pub(super) fn try_引数を読む(引数一覧: &[String]) -> Result<Self, 距離区分の継ぎ目の検収Error> {
        match 引数一覧 {
            [] => Ok(Self::検証用地形世界),
            _ => Err(距離区分の継ぎ目の検収Error::引数が不正(引数一覧.join(" "))),
        }
    }

    /// @explain 絵と由来の出力先。
    pub(super) fn 出力ディレクトリ(self, 出力ルート: &コード健康診断の出力ルート) -> &多段影の継ぎ目の検収のパス {
        match self {
            Self::検証用地形世界 => 出力ルート.出力先().多段影の継ぎ目の検収(),
        }
    }

    /// @explain @purpose 人が読む構図の名前。由来と要約が名指し、成果物のディレクトリを取り違えられないようにする。
    pub(super) fn 呼び名(self) -> &'static str {
        match self {
            Self::検証用地形世界 => "検証用地形世界(5×5チャンク・箱の植生)",
        }
    }

    /// @explain @purpose 開く世界の文字列と時刻。由来がそのまま書き、人が絵と突き合わせられるようにする。
    pub(super) fn シーン名の文字列(self) -> &'static str {
        match self {
            Self::検証用地形世界 => super::run::検証用地形世界のシーン名の文字列,
        }
    }

    pub(super) fn 一日内秒(self) -> &'static str {
        match self {
            Self::検証用地形世界 => super::run::検証用地形世界の一日内秒,
        }
    }
}
