//! UVの層の計算: UV の層を下の層の結果へ当てる計算と、控えから今のメッシュの面の角の UV を写し直す計算。
//! 根拠(`.claude/規約/コード/分割.md` の切り出しの根拠義務の条5): UV の層の値は `uvの層def.rs` が持ち、このファイルは、入力(下の層の結果のメッシュ)から答え(層の計算の結果か、今の面の角の UV の列)を返す計算だけを持つ。
//! 参照: `_doc/設計/モデル編集の道具のUVの展開/境目の契約の設計.md` の判断5・判断6。

use std::collections::HashMap;
use std::sync::Arc;

use blitz_design::{MEntity, MValueObject, M不変Data};

use super::UVの層;
use super::借りた面の角の識別子def::借りた面の角の識別子;
use crate::要素の識別子::{識別子のハッシュ器, 識別子を鍵にするMap};
use crate::{位相つきのメッシュ, 属性の値List, 属性の名前, 属性の鍵, 属性の領域, 層の状態, 層の計算の結果, 面の角のUV, 面の角のUVList};

// 控えから今のメッシュへ写し直した、面の角の並び順の UV の列と、控えで `置いた` だった値を持ち越せずに未設定になった面の角の数。
#[derive(Debug, Clone, PartialEq)]
struct 写し直したUV {
    uvlist: Vec<面の角のUV>,
    失った数: usize,
}

impl M不変Data for 写し直したUV {}
impl MValueObject for 写し直したUV {}

impl 写し直したUV {
    // 判断5に基づく層の状態を返す。失った数が0であるか面の角が無ければ「当てた」、全部の面の角を失えば「当て先の全部を失った」、それ以外は「当て先の一部を失った」とする。
    fn calc層の状態(&self) -> 層の状態 {
        if self.失った数 == 0 || self.uvlist.is_empty() {
            層の状態::当てた
        } else if self.失った数 < self.uvlist.len() {
            層の状態::当て先の一部を失った
        } else {
            層の状態::当て先の全部を失った
        }
    }
}

impl UVの層 {
    // 下の層の結果のメッシュへ、面の角の UV の属性を置いた結果(入力に既に UV の属性があれば置き換えた結果)を作る。空の層と、当て先の全部を失った層は、入力をそのまま渡す。ほかの層の中身と違い、層の識別子を読まない(UV の層は要素を作らず、由来を付けないため)。
    pub(crate) fn apply(&self, 入力: &Arc<位相つきのメッシュ>) -> 層の計算の結果 {
        if self.空か() {
            return 層の計算の結果::from入力のまま(入力, 層の状態::当てた);
        }
        let 写し直した = self.calc写し直したuv(入力);
        let 状態 = 写し直した.calc層の状態();
        if 状態 == 層の状態::当て先の全部を失った {
            return 層の計算の結果::from入力のまま(入力, 状態);
        }
        let メッシュ = crate::段の時間の計測足場::測る("UV 属性を置いたメッシュ", || 入力
            .複製する()
            .with属性を置いた(属性の鍵::from名前と領域(属性の名前::UV, 属性の領域::面の角), 属性の値List::UV(Arc::new(面の角のUVList::from_uvlist(写し直した.uvlist)))));
        層の計算の結果::from共有メッシュと状態(Arc::new(メッシュ), 状態)
    }

    // 控えから今のメッシュへ写し直した、面の角の並び順の UV の列を返す。層の状態が「当てた」でない場合、コマンド実行時に「今の UV」として読む値である。入力の UV の属性は読まない(下の別の UV の層の値を読んで控えを取り直さないため)。
    pub(crate) fn calc写し直したuvlist(&self, 入力: &位相つきのメッシュ) -> Vec<面の角のUV> {
        self.calc写し直したuv(入力).uvlist
    }

    // 第1段階は面の角の識別子で控えの値を探し、第2段階は追えない面の角を位置で写し直す。入力が控えた形と同じ形なら、控えの列をそのまま使う。
    fn calc写し直したuv(&self, 入力: &位相つきのメッシュ) -> 写し直したUV {
        if crate::段の時間の計測足場::測る("UV 控えと同じ形か", || self.形().メッシュと同じ形か(入力)) {
            return 写し直したUV {
                uvlist: self.uvlist().to_vec(), 失った数: 0
            };
        }
        // 面の角の識別子は作らず、面と頂点の識別子を借りた値で表から探す(識別子を複製しない)。
        let mut 控えmap: 識別子を鍵にするMap<借りた面の角の識別子<'_>, 面の角のUV> = HashMap::with_capacity_and_hasher(self.uvlist().len(), 識別子のハッシュ器::default());
        crate::段の時間の計測足場::測る("UV 控えの表", || 控えmap.extend(self.形().iter借りた面の角の識別子().zip(self.uvlist().iter().copied())));
        let 識別子で追えたlist: Vec<Option<面の角のUV>> = crate::段の時間の計測足場::測る("UV 識別子で追う", || 入力
            .iter面の角()
            .map(|(_, 面, 頂点)| 控えmap.get(&借りた面の角の識別子::from面と頂点(入力.面(面).識別子(), 入力.頂点(頂点).識別子())).copied())
            .collect());
        let uvlist = crate::段の時間の計測足場::測る("UV 位置で写し直す", || self.calc位置で写し直した面の角のuvlist(入力, &識別子で追えたlist));
        let 失った数 = uvlist.iter().zip(&識別子で追えたlist).filter(|(値, 追えた値)| **値 == 面の角のUV::未設定 && **追えた値 != Some(面の角のUV::未設定)).count();
        写し直したUV { uvlist, 失った数 }
    }
}
