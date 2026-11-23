//! uvのコマンドの確認: 名指した層が UV の層であることと、動かす面の角が UV の層の今の結果にあり UV が置かれていることを確かめ、控えを取り直した UV の層への置き換えにする計算。
//! 根拠(`.claude/規約/コード/分割.md` の切り出しの根拠義務の条5): ファイルの値は `モデルのファイルdef.rs` が持ち、このファイルは、入力(層と、投影か、動かす面の角と移動量)から答え(断る理由か書き換え)を返す計算だけを持つ。UV の層の今の結果を `check書き込み先のuvの層` を通して読む。
//! 参照: `_doc/設計/モデル編集の道具のUVの展開/境目の契約の設計.md` の判断7・判断9。

use std::collections::{BTreeSet, HashMap};

use crate::uvの投影::calc6方向へ投影したuvlist;
use crate::{UVの移動量, モデルのコマンドの確認Error, モデルのファイル, モデルの書き換え, 層の識別子, 面の角のUV, 面の角の識別子};

impl モデルのファイル {
    // UV の層の今の結果の全部の面の角を6方向へ投影し直し、その UV で控えを取り直した UV の層への置き換えにする。今の UV は土台にしない。
    pub(crate) fn check_uvを投影する(&self, 層: 層の識別子) -> Result<モデルの書き換え, モデルのコマンドの確認Error> {
        let 書き込み先の層 = self.check書き込み先のuvの層(層)?;
        let uvlist = calc6方向へ投影したuvlist(書き込み先の層.今の結果のメッシュ());
        Ok(書き込み先の層.to控えを取り直した書き換え(uvlist))
    }

    // 今の UV のうち、動かす面の角の UV を移動量だけ動かし、その UV で控えを取り直した UV の層への置き換えにする。
    // 動かす面の角が無いとき・移動量が零のとき・面の角が今の結果に無いとき・UV が未設定のとき・動かした UV が有限でないときは断る。
    pub(crate) fn check_uvを動かす(&self, 層: 層の識別子, 面の角set: &BTreeSet<面の角の識別子>, 移動量: UVの移動量) -> Result<モデルの書き換え, モデルのコマンドの確認Error> {
        let 書き込み先の層 = self.check書き込み先のuvの層(層)?;
        if 面の角set.is_empty() {
            return Err(モデルのコマンドの確認Error::動かす面の角が無い);
        }
        if 移動量.零か() {
            return Err(モデルのコマンドの確認Error::UVの移動量が零);
        }
        let 識別子list = 書き込み先の層.今の結果のメッシュ().calc面の角の識別子list();
        let 添字map: HashMap<&面の角の識別子, usize> = 識別子list.iter().enumerate().map(|(添字, 識別子)| (識別子, 添字)).collect();
        let mut uvlist = 書き込み先の層.calc今のuvlist();
        for 面の角 in 面の角set {
            let Some(&添字) = 添字map.get(面の角) else {
                return Err(モデルのコマンドの確認Error::UVの層の結果に無い面の角を動かそうとした { 層 });
            };
            let 面の角のUV::置いた(位置) = uvlist[添字] else {
                return Err(モデルのコマンドの確認Error::未設定のUVを動かそうとした { 層 });
            };
            let Ok(動かした位置) = 位置.try_with動かした(移動量) else {
                return Err(モデルのコマンドの確認Error::動かしたUVが有限でない { 層 });
            };
            uvlist[添字] = 面の角のUV::置いた(動かした位置);
        }
        Ok(書き込み先の層.to控えを取り直した書き換え(uvlist))
    }
}
