//! 書き込み先の UV の層と今の結果を借りて、投影と移動のコマンドを確かめ、同じ規則で控えを取り直した層への書き換えを作る。
//! 参照: `_doc/設計/モデル編集の道具のUVの展開/境目の契約の設計.md` の判断5・判断7・判断9。

use std::collections::{BTreeSet, HashMap};

use blitz_design::MEntity;

use super::操作の層の編集に使う参照def::操作の層の編集に使う参照;
use crate::uvの投影::calc6方向へ投影したuvlist;
use crate::{
    UVのコマンドの確認Error, UVの層, UVの移動量, モデルの書き換え, 位相つきのメッシュ, 層の状態, 層の識別子, 操作の層, 操作の層の中身, 操作の層の添字, 積み重ねの書き換え, 面の角のUV, 面の角の識別子,
};

/// 書き込み先のUVの層とは、確認を通った UV の層と、その層の今の結果と今の UV を持つ値のことである。
#[derive(Debug)]
pub(crate) struct 書き込み先のUVの層<'a> {
    添字: 操作の層の添字,
    層: 層の識別子,
    uvの層: &'a UVの層,
    今の結果: &'a 位相つきのメッシュ,
    今のuvlist: Vec<面の角のUV>,
    次に足す層: 層の識別子,
}

impl<'a> 書き込み先のUVの層<'a> {
    // 名指した層が操作の層にあり UV の層であることを確かめ、層の今の結果と今の UV を読む。
    // 今の UV は、空の層なら全部未設定、層の状態が当てたなら今の結果のメッシュの UV(無ければ全部未設定)、当てたでなければ控えから写し直した値である。空の層と、入力をそのまま渡した結果の UV には下の別の UV の層の値が入りうるので、それをこの層が置いた UV として読んで動かしたり控えを取り直したりしないためである。
    pub(super) fn try_from操作の層(参照: 操作の層の編集に使う参照<'a>) -> Result<Self, UVのコマンドの確認Error> {
        let 層 = *参照.操作の層().識別子();
        let uvの層 = match 参照.操作の層().中身() {
            操作の層の中身::UVの層(uvの層) => uvの層,
            操作の層の中身::手作業の箱(_) | 操作の層の中身::単独の操作(_) | 操作の層の中身::属性の層(_) => return Err(UVのコマンドの確認Error::名指した層がUVの層でない { 層 }),
        };
        let 今の結果 = 参照.今の結果();
        let 今のuvlist = if uvの層.空か() {
            vec![面の角のUV::未設定; 今の結果.メッシュ().calc面の角の数()]
        } else if 今の結果.状態() == 層の状態::当てた {
            今の結果.メッシュ().uvlist().map_or_else(|| vec![面の角のUV::未設定; 今の結果.メッシュ().calc面の角の数()], <[面の角のUV]>::to_vec)
        } else {
            uvの層.calc写し直したuvlist(今の結果.メッシュ())
        };
        Ok(Self {
            添字: 参照.添字(),
            層,
            uvの層,
            今の結果: 今の結果.メッシュ(),
            今のuvlist,
            次に足す層: 参照.次に足す層(),
        })
    }
}

impl 書き込み先のUVの層<'_> {
    fn 今の結果のメッシュ(&self) -> &位相つきのメッシュ {
        self.今の結果
    }

    fn calc今のuvlist(&self) -> Vec<面の角のUV> {
        self.今のuvlist.clone()
    }

    // 新しい UV の列で控えを取り直した UV の層への、操作の層の置き換え。UV の列が今と同じなら、控えを取り直さない。
    // 前提: UV の列の長さが、今の結果の面の角の数に等しい。
    fn to控えを取り直した書き換え(&self, uvlist: Vec<面の角のUV>) -> モデルの書き換え {
        let uvの層 = if uvlist == self.今のuvlist {
            self.uvの層.clone()
        } else {
            self.uvの層.with控えを取り直した(self.今の結果, uvlist)
        };
        let 層 = 操作の層::from識別子と中身(self.層, 操作の層の中身::UVの層(uvの層));
        モデルの書き換え::from積み重ねの書き換え(積み重ねの書き換え::from操作の層の置き換え(self.添字, 層, self.次に足す層))
    }

    // UV の層の今の結果の全部の面の角を6方向へ投影し直し、その UV で控えを取り直した UV の層への置き換えにする。今の UV は土台にしない。
    pub(super) fn check_uvを投影する(&self) -> Result<モデルの書き換え, UVのコマンドの確認Error> {
        let uvlist = calc6方向へ投影したuvlist(self.今の結果のメッシュ());
        Ok(self.to控えを取り直した書き換え(uvlist))
    }

    // 今の UV のうち、動かす面の角の UV を移動量だけ動かし、その UV で控えを取り直した UV の層への置き換えにする。
    // 動かす面の角が無いとき・移動量が零のとき・面の角が今の結果に無いとき・UV が未設定のとき・動かした UV が有限でないときは断る。
    pub(super) fn check_uvを動かす(&self, 面の角set: &BTreeSet<面の角の識別子>, 移動量: UVの移動量) -> Result<モデルの書き換え, UVのコマンドの確認Error> {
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
