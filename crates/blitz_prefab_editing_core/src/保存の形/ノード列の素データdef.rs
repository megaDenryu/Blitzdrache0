// @explain @purpose ノード列の素データ: ゲームオブジェクトの木を、深さ優先の先行順に並べたノードの列の JSON。プレハブの先頭データの木の部分と同じ形であり、プレハブの先頭データの素データと、形を持たない木の保存の形の両方が使う。
// 列は JSON の配列そのものであり、プレハブの先頭データの欄 `ノードlist` の中身と同じバイト列になる。形を持たない木の保存の形を、プレハブの保存の形と別に持たないためである。

use serde::{Deserialize, Serialize};

use super::ノード素データdef::ノード素データ;
use super::プレハブの値の確認Error;
use crate::ゲームオブジェクトの木;
use crate::木の形::先行順のノード;

#[derive(Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct ノード列の素データ(Vec<ノード素データ>);

impl ノード列の素データ {
    // @explain 木の全部のノードを、根から深さ優先の先行順に並べた列。
    pub(crate) fn from木(木: &ゲームオブジェクトの木) -> Self {
        Self(
            木.calc先行順の識別子list()
                .into_iter()
                .filter_map(|識別子| 木.findノード(識別子).map(|ノード| ノード素データ::from識別子とノード(識別子, ノード)))
                .collect(),
        )
    }

    pub(super) fn intoノード素データlist(self) -> Vec<ノード素データ> {
        self.0
    }

    pub(crate) fn toバイト列(&self) -> Vec<u8> {
        serde_json::to_vec(self).unwrap_or_else(|理由| panic!("ノード列の素データは JSON へ書ける(書けなかったのはバグである): {理由}"))
    }

    pub(crate) fn try_parseバイト列(バイト列: &[u8]) -> Result<Self, serde_json::Error> {
        serde_json::from_slice(バイト列)
    }

    // @explain @contract 値を1つずつ確認して、先行順のノードの列にする。木の不変条件は、列から木を作るときに確認する。
    pub(crate) fn try_into先行順のノードlist(self) -> Result<Vec<先行順のノード>, プレハブの値の確認Error> {
        self.0.into_iter().map(ノード素データ::try_into先行順のノード).collect()
    }
}
