// プレハブの頭素データ: 頭と塊の列の頭に書く JSON。アセットの識別子・木のノードの列(先行順)・次に発行するゲームオブジェクトの識別子と形の識別子・形ごとの名前と塊の識別子・モデルの骨格の塊の識別子・材質Mapと名前付きの画像Mapの目次(モデル編集のコアの `モデルの頭素データ`)を持つ。
// プレハブの塊の並び順は、形の塊を形の識別子の順に並べ、その後にモデルの骨格の塊1つ、その後に区画の塊の列(画像の識別子の順で、各画像の区画を格子の位置の順に)である。区画の塊は頭が指さず並び順で指されるので、区画の塊の列は、形の数と1つ(モデルの骨格)の後ろから始まる。形の塊とモデルの骨格の塊は、頭の塊の識別子が実際の塊の列の識別子と合うことを読むときに確認する。
// 参照: `_doc/設計/パーツとゲームの物の木.md` の判断4、`_doc/設計/パーツとゲームの物の木の実装/作戦と境目の契約.md` の契約3。

use blitz_editor_core::{塊の識別子, 識別子の付いた塊};
use blitz_model_editing_core::{モデルの頭素データ, 形の識別子};
use serde::{Deserialize, Serialize};

use super::ノード素データdef::ノード素データ;
use super::{プレハブのreadError, 今のプレハブの塊};
use crate::プレハブ;

#[derive(Serialize, Deserialize)]
pub(super) struct プレハブの頭素データ {
    pub(super) アセットの識別子: String,
    pub(super) ノードlist: Vec<ノード素データ>,
    pub(super) 次に発行するゲームオブジェクトの識別子: u32,
    pub(super) 次に発行する形の識別子: u32,
    pub(super) 形list: Vec<形の目次素データ>, // 形の識別子の順
    pub(super) モデルの骨格の塊: u64,
    pub(super) モデル: モデルの頭素データ,
}

// 形の目次素データとは、頭の JSON の形1つの項目(識別子・名前・その形の塊の識別子)のことである。
#[derive(Serialize, Deserialize)]
pub(super) struct 形の目次素データ {
    pub(super) 識別子: u32,
    pub(super) 名前: String,
    pub(super) 塊: u64,
}

impl 形の目次素データ {
    // 形と、その形の今の塊から作る。形の塊は形Mapの形から組んだものなので、形Mapにある。
    fn from形と塊(プレハブ: &プレハブ, 形: 形の識別子, 形の塊: &識別子の付いた塊) -> Self {
        let Some(項目) = プレハブ.形map().find(形) else {
            panic!("形の塊は形Mapの形{}から組んだ(破れたのはバグである)", 形.番号());
        };
        Self {
            識別子: 形.番号(),
            名前: 項目.名前().文字列().to_owned(),
            塊: 形の塊.識別子().番号(),
        }
    }
}

impl プレハブの頭素データ {
    // プレハブと、今のプレハブに合わせた塊の識別子から、頭の素データを作る。
    pub(super) fn fromプレハブと塊(プレハブ: &プレハブ, 塊: &今のプレハブの塊) -> Self {
        let 木 = プレハブ.木();
        Self {
            アセットの識別子: プレハブ.アセットの識別子().to表記(),
            ノードlist: 木
                .calc先行順の識別子list()
                .into_iter()
                .filter_map(|識別子| 木.findノード(識別子).map(|ノード| ノード素データ::from識別子とノード(識別子, ノード)))
                .collect(),
            次に発行するゲームオブジェクトの識別子: 木.次に発行する識別子().番号(),
            次に発行する形の識別子: プレハブ.形map().次に発行する識別子().番号(),
            形list: 塊.形の塊list.iter().map(|(形, 形の塊)| 形の目次素データ::from形と塊(プレハブ, *形, 形の塊)).collect(),
            モデルの骨格の塊: 塊.モデルの骨格の塊.識別子().番号(),
            モデル: モデルの頭素データ::fromモデル全体の値(プレハブ.モデル全体の値()),
        }
    }

    pub(super) fn toバイト列(&self) -> Vec<u8> {
        serde_json::to_vec(self).unwrap_or_else(|理由| panic!("プレハブの頭素データは JSON へ書ける(書けなかったのはバグである): {理由}"))
    }

    pub(super) fn try_parseバイト列(バイト列: &[u8]) -> Result<Self, プレハブのreadError> {
        Ok(serde_json::from_slice(バイト列)?)
    }

    // 形の目次の、形の識別子と塊の識別子。
    pub(super) fn iter形と塊の識別子(&self) -> impl Iterator<Item = (形の識別子, 塊の識別子)> + '_ {
        self.形list.iter().map(|目次| (形の識別子::from番号(目次.識別子), 塊の識別子::from番号(目次.塊)))
    }
}
