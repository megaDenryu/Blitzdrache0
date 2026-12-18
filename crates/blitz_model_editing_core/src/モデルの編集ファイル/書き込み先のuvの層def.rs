//! @explain @see 書き込み先の UV の層と今の結果を参照し、投影と移動のコマンドを確認して、控えを取り直した層への書き換えを作る。
//! 参照: `_doc/設計/モデル編集の道具のUVの展開/境目の契約の設計.md` の判断5・判断7・判断9。

use std::collections::{BTreeSet, HashMap};

use super::操作の層の編集に使う参照def::操作の層の編集に使う参照;
use crate::uvの投影::calc6方向へ投影したuvlist;
use crate::{UVのコマンドの確認Error, UVの層, UVの移動量, モデルのUVCommand, 層の状態, 形の書き換え, 操作の層の中身, 面の角のUV, 面の角の識別子};

/// @explain 書き込み先のUVの層とは、確認を通った UV の層と、その層の今の UV を持つ値のことである。
#[derive(Debug)]
pub(crate) struct 書き込み先のUVの層<'a> {
    参照: 操作の層の編集に使う参照<'a>,
    uvの層: &'a UVの層,
    今のuvlist: Vec<面の角のUV>,
}

impl<'a> 書き込み先のUVの層<'a> {
    // @explain @purpose 名指した層が操作の層にあり UV の層であるかを確認し、層の今の結果と今の UV を読む。
    // 今の UV は、空の層ならすべて未設定にする。空でない層は、層の状態で分ける。この層が置いた値を結果が持つ状態(`層の状態::この層が置いた値を持つか`)なら、層を適用したときに置いた UV(控えから写し直した列そのもの)が今の結果のメッシュにあるので、それを読む(無ければすべて未設定)。持たない状態のうち「当て先の全部を失った」なら、全部の面の角が未設定になっているので、写し直さずにすべて未設定にする。それ以外(大きさの上限を超えた層など、入力をそのまま渡した層)の結果の UV には、下の別の UV の層の値が入りうるので、控えから写し直した値にする。
    // このように分けるのは、入力をそのまま渡した層の結果の UV をこの層が置いた UV として読み取って動かしたり控えを取り直したりしないためと、層を適用したときに済ませた写し直しを繰り返さないためである。
    pub(super) fn try_from操作の層(参照: 操作の層の編集に使う参照<'a>) -> Result<Self, UVのコマンドの確認Error> {
        let uvの層 = match 参照.操作の層().中身() {
            操作の層の中身::UVの層(uvの層) => uvの層,
            操作の層の中身::手動編集(_) | 操作の層の中身::単独の操作(_) | 操作の層の中身::属性の層(_) => return Err(UVのコマンドの確認Error::名指した層がUVの層でない { 層: 参照.層() }),
        };
        let 今の結果 = 参照.今の結果();
        let 未設定の列を作る = || vec![面の角のUV::未設定; 今の結果.メッシュ().面の角list().calc面の角の数()];
        let 状態 = 今の結果.状態();
        let 今のuvlist = if uvの層.空か() || 状態 == 層の状態::当て先の全部を失った {
            未設定の列を作る()
        } else if 状態.この層が置いた値を持つか() {
            今の結果.メッシュ().属性map().uvlist().map_or_else(未設定の列を作る, <[面の角のUV]>::to_vec)
        } else {
            uvの層.calc写し直したuvlist(今の結果.メッシュ())
        };
        Ok(Self { 参照, uvの層, 今のuvlist })
    }
}

impl 書き込み先のUVの層<'_> {
    // @explain UV のコマンドを選択肢ごとの確認へ振り分ける。
    pub(super) fn checkコマンド(&self, コマンド: &モデルのUVCommand) -> Result<形の書き換え, UVのコマンドの確認Error> {
        match コマンド {
            モデルのUVCommand::UVを投影する { .. } => self.check_uvを投影する(),
            モデルのUVCommand::UVを動かす { 面の角set, 移動量, .. } => self.check_uvを動かす(面の角set, *移動量),
        }
    }

    // @explain @contract 新しい UV の列で控えを取り直した UV の層へ、操作の層を置き換える書き換えを作る。UV の列が今と同じなら、控えを取り直さない。
    // 前提: UV の列の長さが、今の結果の面の角の数に等しい。
    fn to控えを取り直した書き換え(&self, uvlist: Vec<面の角のUV>) -> 形の書き換え {
        let uvの層 = if uvlist == self.今のuvlist {
            self.uvの層.clone()
        } else {
            self.uvの層.with控えを取り直した(self.参照.今の結果().メッシュ(), uvlist)
        };
        self.参照.to層を置き換える書き換え(操作の層の中身::UVの層(uvの層))
    }

    // @explain 今の結果のメッシュにある全部の面の角へ 6 方向から UV を投影し直し、その結果で控えを取り直した UV の層への置き換えを作る。今の UV は引き継がない。
    fn check_uvを投影する(&self) -> Result<形の書き換え, UVのコマンドの確認Error> {
        let uvlist = calc6方向へ投影したuvlist(self.参照.今の結果().メッシュ());
        Ok(self.to控えを取り直した書き換え(uvlist))
    }

    // @explain @contract 今の UV のうち、指定された面の角の UV を移動量だけ動かし、その UV で控えを取り直した UV の層への置き換えにする。
    // 動かす面の角が無いとき・移動量が零のとき・面の角が今の結果に無いとき・UV が未設定のとき・動かした UV が有限でないときは断る。
    fn check_uvを動かす(&self, 面の角set: &BTreeSet<面の角の識別子>, 移動量: UVの移動量) -> Result<形の書き換え, UVのコマンドの確認Error> {
        if 面の角set.is_empty() {
            return Err(UVのコマンドの確認Error::動かす面の角が無い);
        }
        if 移動量.零か() {
            return Err(UVのコマンドの確認Error::UVの移動量が零);
        }
        let 識別子list = self.参照.今の結果().メッシュ().面の角list().calc面の角の識別子list();
        let 添字map: HashMap<&面の角の識別子, usize> = 識別子list.iter().enumerate().map(|(添字, 識別子)| (識別子, 添字)).collect();
        let mut uvlist = self.今のuvlist.clone();
        for 面の角 in 面の角set {
            let Some(&添字) = 添字map.get(面の角) else {
                return Err(UVのコマンドの確認Error::UVの層の結果に無い面の角を動かそうとした { 層: self.参照.層() });
            };
            let 面の角のUV::置いた(位置) = uvlist[添字] else {
                return Err(UVのコマンドの確認Error::未設定のUVを動かそうとした { 層: self.参照.層() });
            };
            let Ok(動かした位置) = 位置.try_with動かした(移動量) else {
                return Err(UVのコマンドの確認Error::動かしたUVが有限でない { 層: self.参照.層() });
            };
            uvlist[添字] = 面の角のUV::置いた(動かした位置);
        }
        Ok(self.to控えを取り直した書き換え(uvlist))
    }
}
