// @explain @contract @see プレハブの先頭データの素データ: 先頭データと塊の列の先頭データに書く JSON。アセットの識別子・指す骨格のファイルのアセットの識別子(指さなければ null)・木のノードの列(先行順)・次に発行するゲームオブジェクトの識別子と形の識別子・形ごとの名前と塊の識別子・材質Mapと名前付きの画像Mapの目次(モデル編集のコアの `モデルの先頭データの素データ`)を持つ。
// プレハブの塊の並び順は、形の塊を形の識別子の順に並べ、その後に区画の塊の列(画像の識別子の順で、各画像の区画を格子の位置の順に)である。区画の塊は先頭データが指さず並び順で指されるので、区画の塊の列は、形の数の後ろから始まる。形の塊は、先頭データの塊の識別子が実際の塊の列の識別子と合うことを読むときに確認する。
// 参照: `_doc/設計/パーツとゲームの物の木.md` の判断4、`_doc/設計/パーツとゲームの物の木の実装/作戦と境目の契約.md` の契約3。

use blitz_editor_core::{塊の識別子, 識別子の付いた塊};
use blitz_model_editing_core::{モデルの先頭データの素データ, 形の識別子};
use serde::{Deserialize, Serialize};

use super::ノード素データdef::ノード素データ;
use super::{ノード列の素データ, プレハブのreadError, 今のプレハブの塊};
use crate::{アセットの識別子, アセットの識別子の生成Error, プレハブ};

#[derive(Serialize, Deserialize)]
pub(crate) struct プレハブの先頭データの素データ {
    pub(super) アセットの識別子: String,
    pub(super) 骨格のファイル: Option<String>, // 指す骨格のファイルのアセットの識別子の表記。見つからなくても読めなくても、そのまま書き戻す
    pub(super) 宣言list: Vec<crate::公開パラメータの宣言>,
    pub(super) 次に発行する公開パラメータの識別子: crate::公開パラメータの識別子,
    pub(super) ノードlist: Vec<ノード素データ>,
    pub(super) 次に発行するゲームオブジェクトの識別子: u32,
    pub(super) 次に発行する形の識別子: u32,
    pub(super) 形list: Vec<形の目次素データ>, // 形の識別子の順
    pub(super) モデル: モデルの先頭データの素データ,
}

// @explain 形の目次素データとは、先頭データの JSON の形1つの項目(識別子・名前・その形の塊の識別子)のことである。
#[derive(Serialize, Deserialize)]
pub(super) struct 形の目次素データ {
    pub(super) 識別子: u32,
    pub(super) 名前: String,
    pub(super) 塊: u64,
}

impl 形の目次素データ {
    // @explain @contract 形と、その形の今の塊から作る。形の塊は形Mapの形から組んだものなので、形Mapにある。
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

impl プレハブの先頭データの素データ {
    // @explain プレハブと、今のプレハブに合わせた塊の識別子から、先頭データの素データを作る。
    pub(super) fn fromプレハブと塊(プレハブ: &プレハブ, 塊: &今のプレハブの塊) -> Self {
        let 木 = プレハブ.木();
        Self {
            アセットの識別子: プレハブ.アセットの識別子().to表記(),
            骨格のファイル: プレハブ.指す骨格のファイル().map(|識別子| 識別子.to表記()),
            宣言list: プレハブ.公開パラメータの宣言の表().values().cloned().collect(),
            次に発行する公開パラメータの識別子: プレハブ.次に発行する公開パラメータの識別子(),
            ノードlist: ノード列の素データ::from木(木).intoノード素データlist(),
            次に発行するゲームオブジェクトの識別子: 木.次に発行する識別子().番号(),
            次に発行する形の識別子: プレハブ.形map().次に発行する識別子().番号(),
            形list: 塊.形の塊list.iter().map(|(形, 形の塊)| 形の目次素データ::from形と塊(プレハブ, *形, 形の塊)).collect(),
            モデル: モデルの先頭データの素データ::fromモデル全体の値(プレハブ.モデル全体の値()),
        }
    }

    pub(crate) fn toバイト列(&self) -> Vec<u8> {
        serde_json::to_vec(self).unwrap_or_else(|理由| panic!("プレハブの先頭データの素データは JSON へ書ける(書けなかったのはバグである): {理由}"))
    }

    pub(crate) fn try_parseバイト列(バイト列: &[u8]) -> Result<Self, プレハブのreadError> {
        Ok(serde_json::from_slice(バイト列)?)
    }

    pub(crate) fn try_to参照先set(&self) -> Result<std::collections::BTreeSet<アセットの識別子>, アセットの識別子の生成Error> {
        self.ノードlist
            .iter()
            .filter_map(ノード素データ::インスタンスの参照先の表記)
            .map(アセットの識別子::try_from表記)
            .chain(self.ノードlist.iter().flat_map(ノード素データ::iter値の参照先).map(Ok))
            .collect()
    }

    // @explain @contract 先頭データから、開かずに型を求めるための材料を作る。根の子は、先行順の列のうち親が根のノードであり、兄弟の順に並ぶ。参照先の表記が正しくなければ断る。
    pub(crate) fn try_toプレハブの型の材料(&self) -> Result<crate::プレハブの型の材料, アセットの識別子の生成Error> {
        let 根の子list = self.ノードlist.iter().filter_map(ノード素データ::try_to根の子の型の出どころ).collect::<Result<_, _>>()?;
        Ok(crate::プレハブの型の材料::from根の子と宣言(根の子list, &self.宣言list))
    }

    // @explain @contract 先頭データに書いてあるアセットの識別子。32桁の16進の表記でなければ断る。
    pub(crate) fn try_toアセットの識別子(&self) -> Result<アセットの識別子, アセットの識別子の生成Error> {
        アセットの識別子::try_from表記(&self.アセットの識別子)
    }

    // @explain @contract 先頭データに書いてある、指す骨格のファイルのアセットの識別子。書いていなければ None。32桁の16進の表記でなければ断る。
    pub(super) fn try_to指す骨格のファイル(&self) -> Result<Option<アセットの識別子>, アセットの識別子の生成Error> {
        self.骨格のファイル.as_deref().map(アセットの識別子::try_from表記).transpose()
    }

    // @explain アセットの識別子だけを替えた先頭データの素データ。ほかの項目は変えない。
    #[must_use]
    pub(crate) fn withアセットの識別子(self, 識別子: アセットの識別子) -> Self {
        Self {
            アセットの識別子: 識別子.to表記(), ..self
        }
    }

    // @explain 形の目次の、形の識別子と塊の識別子。
    pub(super) fn iter形と塊の識別子(&self) -> impl Iterator<Item = (形の識別子, 塊の識別子)> + '_ {
        self.形list.iter().map(|目次| (形の識別子::from番号(目次.識別子), 塊の識別子::from番号(目次.塊)))
    }
}
