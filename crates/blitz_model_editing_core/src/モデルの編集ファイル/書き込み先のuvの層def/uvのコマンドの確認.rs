//! UV の層の今の結果を読み、投影と移動のコマンドを確かめて、控えを取り直した置き換えを作る。
//! 根拠(`.claude/規約/コード/分割.md` の切り出しの根拠義務の条5): 確認済みの書き込み先で、投影か指定の面の角と移動量から、書き換えか失敗の理由を返す。
//! 参照: `_doc/設計/モデル編集の道具のUVの展開/境目の契約の設計.md` の判断7・判断9。

use std::collections::{BTreeSet, HashMap};

use super::書き込み先のUVの層;
use crate::uvの投影::calc6方向へ投影したuvlist;
use crate::{UVのコマンドの確認Error, UVの移動量, モデルの書き換え, 面の角のUV, 面の角の識別子};

impl 書き込み先のUVの層<'_> {
    // UV の層の今の結果の全部の面の角を6方向へ投影し直し、その UV で控えを取り直した UV の層への置き換えにする。今の UV は土台にしない。
    pub(in crate::モデルの編集ファイル) fn check_uvを投影する(&self) -> Result<モデルの書き換え, UVのコマンドの確認Error> {
        let uvlist = calc6方向へ投影したuvlist(self.今の結果のメッシュ());
        Ok(self.to控えを取り直した書き換え(uvlist))
    }

    // 今の UV のうち、動かす面の角の UV を移動量だけ動かし、その UV で控えを取り直した UV の層への置き換えにする。
    // 動かす面の角が無いとき・移動量が零のとき・面の角が今の結果に無いとき・UV が未設定のとき・動かした UV が有限でないときは断る。
    pub(in crate::モデルの編集ファイル) fn check_uvを動かす(&self, 面の角set: &BTreeSet<面の角の識別子>, 移動量: UVの移動量) -> Result<モデルの書き換え, UVのコマンドの確認Error> {
        if 面の角set.is_empty() {
            return Err(UVのコマンドの確認Error::動かす面の角が無い);
        }
        if 移動量.零か() {
            return Err(UVのコマンドの確認Error::UVの移動量が零);
        }
        let 識別子list = self.今の結果のメッシュ().calc面の角の識別子list();
        let 添字map: HashMap<&面の角の識別子, usize> = 識別子list.iter().enumerate().map(|(添字, 識別子)| (識別子, 添字)).collect();
        let mut uvlist = self.calc今のuvlist();
        for 面の角 in 面の角set {
            let Some(&添字) = 添字map.get(面の角) else {
                return Err(UVのコマンドの確認Error::UVの層の結果に無い面の角を動かそうとした { 層: self.層 });
            };
            let 面の角のUV::置いた(位置) = uvlist[添字] else {
                return Err(UVのコマンドの確認Error::未設定のUVを動かそうとした { 層: self.層 });
            };
            let Ok(動かした位置) = 位置.try_with動かした(移動量) else {
                return Err(UVのコマンドの確認Error::動かしたUVが有限でない { 層: self.層 });
            };
            uvlist[添字] = 面の角のUV::置いた(動かした位置);
        }
        Ok(self.to控えを取り直した書き換え(uvlist))
    }
}
