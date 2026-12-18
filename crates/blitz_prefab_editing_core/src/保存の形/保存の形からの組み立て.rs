// @explain @contract @purpose 保存の形からの組み立て: 先頭データの素データと塊の列から、値を確認してプレハブと符号化結果を作る工程。受け取るのは先頭データの素データ・塊の列・塊の識別子の発行元、返すのはプレハブと使い回す符号化結果か、読めない理由である。
// 全部を読んだ後に、木の不変条件(列から木を作るとき)と、形Mapの不変条件(判断4の5)と、形をまたぐ不変条件(モデル編集のコアの `check形をまたぐ不変条件`。材質の層の材質)を1回まとめて確認する。材質が名前付きの画像Mapに無い画像を指さないことは、ファイル全体の値を作るときに確認する。
// スキンの層が指す骨は確認しない。骨は指す骨格のファイルの骨であり、どこにも無い骨を指す重みがあっても、読む所が除いて読み、プレハブは消さずに持つためである。指す骨格のファイルは、存在を確認せずに、アセットの識別子のまま持つ。

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use blitz_editor_core::{ファイルと使い回す符号化結果, 塊の識別子の発行元, 識別子の付いた塊};
use blitz_model_editing_core::{形, 形の識別子};

use super::ノード素データdef::ノード素データ;
use super::{プレハブのreadError, プレハブの値の確認Error, プレハブの先頭データの素データ, プレハブの符号化結果};
use crate::{アセットの識別子, ゲームオブジェクトの木, ゲームオブジェクトの識別子, プレハブ, 共有される形, 形Map, 形の名前, 形の項目};

impl プレハブの先頭データの素データ {
    pub(super) fn try_intoプレハブと符号化結果(self, 塊list: &[識別子の付いた塊], 発行元: 塊の識別子の発行元) -> Result<ファイルと使い回す符号化結果<プレハブ>, プレハブのreadError> {
        let (形の塊list, 区画の塊list) = 塊list.split_at_checked(self.形list.len()).ok_or(プレハブの値の確認Error::塊の列が先頭データと合わない)?;
        let (形map, 形の塊map) = self.try_into形mapと塊map(形の塊list)?;
        let 指す骨格のファイル = self.try_to指す骨格のファイル().map_err(プレハブの値の確認Error::from)?;
        let (全体の値, 区画) = self.モデル.try_intoモデル全体の値と区画の符号化結果(区画の塊list).map_err(プレハブの値の確認Error::from)?.intoモデル全体の値と区画の符号化結果();
        let ノードlist = self.ノードlist.into_iter().map(ノード素データ::try_into先行順のノード).collect::<Result<Vec<_>, _>>()?;
        let 木 = ゲームオブジェクトの木::try_from先行順のノードlist(ノードlist, ゲームオブジェクトの識別子::from番号(self.次に発行するゲームオブジェクトの識別子)).map_err(プレハブの値の確認Error::from)?;
        check形mapの不変条件(&木, &形map)?;
        全体の値.check形をまたぐ不変条件(形map.項目map()).map_err(プレハブの値の確認Error::from)?;
        let アセットの識別子 = アセットの識別子::try_from表記(&self.アセットの識別子).map_err(プレハブの値の確認Error::from)?;
        let 符号化結果 = プレハブの符号化結果::from読んだ塊(区画, 形の塊map, 発行元);
        let 宣言 = crate::公開パラメータの宣言Map::try_from保存した宣言(self.宣言list, self.次に発行する公開パラメータの識別子).map_err(プレハブの値の確認Error::宣言の識別子が使えない)?;
        Ok(ファイルと使い回す符号化結果::fromファイルと使い回す符号化結果(
            プレハブ::from部品(アセットの識別子, 木, 形map, 全体の値, 指す骨格のファイル, 宣言),
            符号化結果,
        ))
    }

    // @explain @contract 形の目次と形の塊の列(同じ順)から、形Mapと、形ごとの読んだ塊の表を作る。塊の識別子が目次と合わないか、形の識別子が重なるか次に発行する識別子以上なら断る。
    fn try_into形mapと塊map(&self, 形の塊list: &[識別子の付いた塊]) -> Result<(形Map, BTreeMap<形の識別子, 識別子の付いた塊>), プレハブの値の確認Error> {
        let 次に発行する形 = 形の識別子::from番号(self.次に発行する形の識別子);
        let mut 項目map = BTreeMap::new();
        let mut 形の塊map = BTreeMap::new();
        for ((目次, (形, 塊の識別子)), 塊) in self.形list.iter().zip(self.iter形と塊の識別子()).zip(形の塊list) {
            if 塊.識別子() != 塊の識別子 {
                return Err(プレハブの値の確認Error::塊の列が先頭データと合わない);
            }
            if 形 >= 次に発行する形 || 項目map.contains_key(&形) {
                return Err(プレハブの値の確認Error::形の識別子が使えない { 形 });
            }
            let 形の値 = 形::try_parse保存の形のバイト列(塊.バイト列()).map_err(|理由| プレハブの値の確認Error::形の塊を読めない { 形, 理由 })?;
            項目map.insert(形, 形の項目::from名前と形(形の名前::try_from文字列(&目次.名前)?, Arc::new(共有される形::from形(形の値))));
            形の塊map.insert(形, 塊.clone());
        }
        Ok((形Map::from項目mapと次に発行する識別子(項目map, 次に発行する形), 形の塊map))
    }
}

// @contract Transform付きゲームオブジェクトが指す形は形Mapにあり、形Mapにある形は1つ以上のゲームオブジェクトから指されることを確認する(判断4の5)。
fn check形mapの不変条件(木: &ゲームオブジェクトの木, 形map: &形Map) -> Result<(), プレハブの値の確認Error> {
    let mut 指されている形 = BTreeSet::new();
    for 識別子 in 木.calc先行順の識別子list() {
        for 形 in 木.findゲームオブジェクト(識別子).into_iter().flat_map(|ゲームオブジェクト| ゲームオブジェクト.iter指す形()) {
            if 形map.find(形).is_none() {
                return Err(プレハブの値の確認Error::形が形mapに無い { ゲームオブジェクト: 識別子, 形 });
            }
            指されている形.insert(形);
        }
    }
    match 形map.iter().map(|(形, _)| 形).find(|形| !指されている形.contains(形)) {
        Some(形) => Err(プレハブの値の確認Error::形を指すゲームオブジェクトが無い { 形 }),
        None => Ok(()),
    }
}
