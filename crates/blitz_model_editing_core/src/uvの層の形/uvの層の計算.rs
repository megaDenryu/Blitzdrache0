//! UVの層の計算: UV の層を下の層の結果へ当てる計算と、記録から今のメッシュの面の角の UV を写し直す計算。
//! 根拠(`.claude/規約/コード/分割.md` の切り出しの根拠義務の条5): UV の層の値は `uvの層def.rs` が持ち、このファイルは、入力(下の層の結果のメッシュ)から答え(層の計算の結果か、今の面の角の UV の列)を返す計算だけを持つ。
//! 参照: `_doc/設計/モデル編集の道具のUVの展開/境目の契約の設計.md` の判断5・判断6。

use std::collections::HashMap;
use std::sync::Arc;

use blitz_design::{MValueObject, M不変Data};

use super::UVの層;
use super::位置で写し直す面の角::calc位置で写し直した面の角のuvlist;
use crate::{位相つきのメッシュ, 属性の値の列, 属性の名前, 属性の鍵, 属性の領域, 層の状態, 層の計算の結果, 層の識別子, 面の角のUV, 面の角の識別子};

// 記録から今のメッシュへ写し直した、面の角の並び順の UV の列と、記録で置いただった値を持ち越せずに未設定になった面の角の数。
#[derive(Debug, Clone, PartialEq)]
struct 写し直したuv {
    uvlist: Vec<面の角のUV>,
    失った数: usize,
}

impl M不変Data for 写し直したuv {}
impl MValueObject for 写し直したuv {}

impl 写し直したuv {
    // 判断5の層の状態。失った数が0か面の角が無ければ当てた、全部の面の角を失えば当て先の全部を失った、それ以外は当て先の一部を失ったである。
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
    // 下の層の結果のメッシュへ、面の角の UV の属性を置いた(入力に既にあれば置き換えた)結果を作る。空の層と、全部の面の角を失った層は、入力をそのまま渡す。
    pub(crate) fn apply(&self, 入力: &Arc<位相つきのメッシュ>, 層: 層の識別子) -> 層の計算の結果 {
        let _ = 層;
        if self.空か() {
            return 層の計算の結果::from入力のまま(入力, 層の状態::当てた);
        }
        let 写し直した = self.calc写し直したuv(入力);
        let 状態 = 写し直した.calc層の状態();
        if 状態 == 層の状態::当て先の全部を失った {
            return 層の計算の結果::from入力のまま(入力, 状態);
        }
        let メッシュ = 入力.複製する().with属性を置いた(属性の鍵::from名前と領域(属性の名前::UV, 属性の領域::面の角), 属性の値の列::UV(写し直した.uvlist));
        層の計算の結果::from共有メッシュと状態(Arc::new(メッシュ), 状態)
    }

    // 記録から今のメッシュへ写し直した、面の角の並び順の UV の列。層の状態が当てたでないときに、コマンドが「今の UV」として読む値である。入力の UV の属性は読まない(下の別の UV の層の値を読んで記録を取り直さないため)。
    pub(crate) fn calc写し直したuvlist(&self, 入力: &位相つきのメッシュ) -> Vec<面の角のUV> {
        self.calc写し直したuv(入力).uvlist
    }

    // 1段目は面の角の識別子で記録の値を引き、2段目は追えない面の角を位置で写し直す。入力が記録した形と同じ形なら、記録の列をそのまま使う。
    fn calc写し直したuv(&self, 入力: &位相つきのメッシュ) -> 写し直したuv {
        if self.形().メッシュと同じ形か(入力) {
            return 写し直したuv {
                uvlist: self.uvlist().to_vec(),
                失った数: 0,
            };
        }
        let 記録の識別子list = self.形().calc面の角の識別子list();
        let 記録map: HashMap<&面の角の識別子, 面の角のUV> = 記録の識別子list.iter().zip(self.uvlist().iter().copied()).collect();
        let 識別子で追えたlist: Vec<Option<面の角のUV>> = 入力.calc面の角の識別子list().iter().map(|識別子| 記録map.get(識別子).copied()).collect();
        let uvlist = calc位置で写し直した面の角のuvlist(self.形(), self.uvlist(), 入力, &識別子で追えたlist);
        let 失った数 = uvlist
            .iter()
            .zip(&識別子で追えたlist)
            .filter(|(値, 追えた値)| **値 == 面の角のUV::未設定 && **追えた値 != Some(面の角のUV::未設定))
            .count();
        写し直したuv { uvlist, 失った数 }
    }
}
