//! @explain @see UVの層の計算: UV の層を下の層の結果へ当てる計算と、控えから今のメッシュの面の角の UV を写し直す計算。
//! 根拠(`.claude/規約/コード/分割.md` の切り出しの根拠義務の条5): UV の層の値は `uvの層def.rs` が持ち、このファイルは、入力(下の層の結果のメッシュ)から答え(層の計算の結果か、今の面の角の UV の列)を返す計算だけを持つ。
//! 参照: `_doc/設計/モデル編集の道具のUVの展開/境目の契約の設計.md` の判断5・判断6。

use std::sync::Arc;

use blitz_design::{MValueObject, M不変Data};

use super::UVの層;
use super::識別子で追えたuv_list::識別子で追えたUVList;
use crate::{位相つきのメッシュ, 属性の値List, 属性の名前, 属性の鍵, 属性の領域, 層の状態, 層の計算の結果, 面の角のUV, 面の角のUVList};

// @explain 控えから今のメッシュへ写し直した、面の角の並び順の UV の列と、控えでは `置いた` だった値を持ち越せずに未設定になった面の角の数。UV の層を当てるときも、UVの写し直しの事前計算を使うときも、同じこの値から結果を作る。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct 写し直したUV {
    uvlist: Vec<面の角のUV>,
    失った数: usize,
}

impl M不変Data for 写し直したUV {}
impl MValueObject for 写し直したUV {}

impl 写し直したUV {
    // @explain 識別子で追えた列と、それを位置で写し直して埋めた列から作る。失った数は、識別子で追えた列から数える。
    pub(super) fn from識別子で追えたuvlistと写し直したuvlist(識別子で追えたuvlist: &識別子で追えたUVList, uvlist: Vec<面の角のUV>) -> Self {
        let 失った数 = 識別子で追えたuvlist.calc失ったuvの数(&uvlist);
        Self { uvlist, 失った数 }
    }

    // @explain @contract 判断5に基づく層の状態を返す。失った数が0であるか面の角が無ければ「当てた」、全部の面の角を失えば「当て先の全部を失った」、それ以外は「当て先の一部を失った」とする。
    fn calc層の状態(&self) -> 層の状態 {
        if self.失った数 == 0 || self.uvlist.is_empty() {
            層の状態::当てた
        } else if self.失った数 < self.uvlist.len() {
            層の状態::当て先の一部を失った
        } else {
            層の状態::当て先の全部を失った
        }
    }

    // @explain @contract 入力へ、この UV の列を置いた結果。当て先の全部を失ったなら、入力をそのまま渡す。
    pub(super) fn into入力へ置いた結果(self, 入力: &Arc<位相つきのメッシュ>) -> 層の計算の結果 {
        let 状態 = self.calc層の状態();
        if 状態 == 層の状態::当て先の全部を失った {
            return 層の計算の結果::from入力のまま(入力, 状態);
        }
        UVの層::calc入力へuvの列を置いた結果(入力, Arc::new(面の角のUVList::from_uvlist(self.uvlist)), 状態)
    }
}

impl UVの層 {
    // @explain 下の層の結果のメッシュへ、面の角の UV の属性を置いた結果(入力に既に UV の属性があれば置き換えた結果)を作る。空の層のときと、当て先の全部を失ったときは、入力をそのまま渡す。ほかの層の中身と違い、層の識別子を読まない(UV の層は要素を作らず、由来を付けないため)。
    pub(crate) fn apply(&self, 入力: &Arc<位相つきのメッシュ>) -> 層の計算の結果 {
        if self.空か() {
            return 層の計算の結果::from入力のまま(入力, 層の状態::当てた);
        }
        if self.形().メッシュと同じ形か(入力) {
            return Self::calc入力へuvの列を置いた結果(入力, Arc::clone(self.共有しているuvlist()), 層の状態::当てた);
        }
        self.calc写し直したuv(入力).into入力へ置いた結果(入力)
    }

    // @explain @contract 入力へ、面の角の UV の属性として UV の列を置き、状態を付けた結果。列は、写し直した列か、前に同じ層を計算したときに置いた列(同じ `Arc` を共有する)である。UV の層が UV を置く属性の鍵を、この1か所に持つ。
    // 前提: 列の長さが入力の面の角の数に等しい。状態は、列を置く理由(当てたか、当て先の一部を失ったか)である。
    pub(crate) fn calc入力へuvの列を置いた結果(入力: &Arc<位相つきのメッシュ>, uvlist: Arc<面の角のUVList>, 状態: 層の状態) -> 層の計算の結果 {
        let メッシュ = 入力.複製する().with属性を置いた(属性の鍵::from名前と領域(属性の名前::UV, 属性の領域::面の角), 属性の値List::UV(uvlist));
        層の計算の結果::from共有メッシュと状態(Arc::new(メッシュ), 状態)
    }

    // @explain @contract 控えから今のメッシュへ写し直した、面の角の並び順の UV の列を返す。層の状態が「当てた」でない場合、コマンド実行時に「今の UV」として読む値である。入力の UV の属性は読まない(下の別の UV の層の値を読んで控えを取り直さないため)。
    pub(crate) fn calc写し直したuvlist(&self, 入力: &位相つきのメッシュ) -> Vec<面の角のUV> {
        if self.形().メッシュと同じ形か(入力) {
            return self.uvlist().to_vec();
        }
        self.calc写し直したuv(入力).uvlist
    }

    // @explain 第1段階は面の角の識別子で控えの値を探し、第2段階は追えない面の角を位置で写し直す。
    fn calc写し直したuv(&self, 入力: &位相つきのメッシュ) -> 写し直したUV {
        let 識別子で追えたuvlist = self.calc識別子で追えたuvlist(入力);
        let uvlist = self.calc位置で写し直した面の角のuvlist(入力, &識別子で追えたuvlist);
        写し直したUV::from識別子で追えたuvlistと写し直したuvlist(&識別子で追えたuvlist, uvlist)
    }
}
