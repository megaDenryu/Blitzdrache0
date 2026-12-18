//! @explain 順に合成するシェイプキーの列。
use super::super::控えた形;
use super::シェイプキーの控えの識別子を揃える計算::calc識別子を揃えたシェイプキーlist;
use super::シェイプキーの鏡像の下へ移す計算::calc鏡像の下へ畳んだシェイプキーlist;
use super::{シェイプキー, シェイプキーの層の生成Error, シェイプキーの識別子};
use crate::鏡像::{またいだ鏡像の層, 鏡像の下へ畳んだ値};
use blitz_design::{MEntity, MValueObject, M不変Data};
use std::collections::HashSet;
use std::sync::Arc;

/// @explain シェイプキーの層とは、複数のシェイプキーの変位を共通の入力へ足す属性の層のことである。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct シェイプキーの層 {
    次の識別子: シェイプキーの識別子,
    シェイプキーlist: Vec<シェイプキー>,
}
impl M不変Data for シェイプキーの層 {}
impl MValueObject for シェイプキーの層 {}
impl シェイプキーの層 {
    pub(crate) fn try_from次の識別子とシェイプキーlist(次の識別子: シェイプキーの識別子, シェイプキーlist: Vec<シェイプキー>) -> Result<Self, シェイプキーの層の生成Error> {
        let mut 識別子set = HashSet::new();
        let mut 名前set = HashSet::new();
        for 対象のシェイプキー in &シェイプキーlist {
            if *対象のシェイプキー.識別子() >= 次の識別子 {
                return Err(シェイプキーの層の生成Error::次の番号を発行できない);
            }
            if !識別子set.insert(対象のシェイプキー.識別子()) {
                return Err(シェイプキーの層の生成Error::識別子が重なる);
            }
            if !名前set.insert(対象のシェイプキー.名前()) {
                return Err(シェイプキーの層の生成Error::名前が重なる);
            }
        }
        Ok(Self { 次の識別子, シェイプキーlist })
    }

    // @explain @contract 次の識別子を発行し、末尾に足す。名前の一意性は `try_from次の識別子とシェイプキーlist` で確認する。
    pub(crate) fn try_withシェイプキーを足した(&self, 足すシェイプキー: シェイプキー) -> Result<Self, シェイプキーの層の生成Error> {
        if *足すシェイプキー.識別子() != self.次の識別子 {
            return Err(シェイプキーの層の生成Error::次に足す識別子と違う);
        }
        let 次の番号 = self.次の識別子.番号().checked_add(1).ok_or(シェイプキーの層の生成Error::識別子を発行しきった)?;
        let mut シェイプキーlist = self.シェイプキーlist.clone();
        シェイプキーlist.push(足すシェイプキー);
        Self::try_from次の識別子とシェイプキーlist(シェイプキーの識別子::from番号(次の番号), シェイプキーlist)
    }

    // @explain 同じ識別子の位置で置き換え、`try_from次の識別子とシェイプキーlist` で名前の一意性を確認する。
    pub(crate) fn try_withシェイプキーを置き換えた(&self, 置き換えるシェイプキー: シェイプキー) -> Result<Self, シェイプキーの層の生成Error> {
        let 添字 = self.find添字(*置き換えるシェイプキー.識別子()).ok_or(シェイプキーの層の生成Error::置き換えるシェイプキーがない)?;
        let mut シェイプキーlist = self.シェイプキーlist.clone();
        シェイプキーlist[添字] = 置き換えるシェイプキー;
        Self::try_from次の識別子とシェイプキーlist(self.次の識別子, シェイプキーlist)
    }

    // @contract @explain 指定した識別子のシェイプキーを取り除く。次の識別子は戻さないので、消した識別子を使い回さない。残りの識別子と名前は重ならないままである。
    // 前提: 呼び出し側は層にある識別子を渡す(コマンドの確認が先に検査する)。層に無い識別子なら、同じ中身の層を返す。
    pub(crate) fn withシェイプキーを除いた(&self, 識別子: シェイプキーの識別子) -> Self {
        let シェイプキーlist = self.シェイプキーlist.iter().filter(|対象のシェイプキー| *対象のシェイプキー.識別子() != 識別子).cloned().collect();
        Self {
            次の識別子: self.次の識別子, シェイプキーlist
        }
    }

    // @explain 確定するシェイプキーが使う控えを作る。
    pub(crate) fn try_calc編集時の控え(&self, 入力: &crate::位相つきのメッシュ, 変位list: Vec<blitz_math::変位<blitz_math::ローカル>>) -> Result<super::編集時の控え, super::編集時の控えの生成Error> {
        let mut 調べた形set = HashSet::new();
        let 形 = self
            .iterシェイプキー()
            .filter_map(|対象のシェイプキー| 対象のシェイプキー.控え().map(super::編集時の控え::形))
            .find(|形| 調べた形set.insert(Arc::as_ptr(形)) && 形.メッシュと識別子の実体まで同じ形か(入力))
            .cloned()
            .unwrap_or_else(|| Arc::new(控えた形::fromメッシュ(入力)));
        super::編集時の控え::try_from形と変位list(形, 変位list)
    }

    // @explain 全シェイプキーの控えた形の識別子を、メッシュが持つ同じ値の識別子の実体に揃えた層を返す。同じ `Arc<控えた形>` を共有するシェイプキー同士では、揃えた後も同じ `Arc` を共有する。値は変わらない。ファイルを開いた直後に使う(`控えた形::with識別子の実体をメッシュへ揃えた`)。
    #[must_use]
    pub(crate) fn with控えの識別子の実体をメッシュの識別子に揃えた(&self, メッシュ: &crate::位相つきのメッシュ) -> Self {
        match Self::try_from次の識別子とシェイプキーlist(self.次の識別子, calc識別子を揃えたシェイプキーlist(self, メッシュ)) {
            Ok(層) => 層,
            Err(理由) => panic!("控えた形を同じ値の実体へ置き換えても、シェイプキーの層の不変条件は保たれるはずである(破れたのはバグである): {理由}"),
        }
    }

    // @explain @contract 並べ替えで鏡像の層の下へ動くシェイプキーの層。全シェイプキーの編集時の控えを、またいだ鏡像の層の元の側へ畳み、継ぎ目の頂点の変位を鏡の面に留める。像の側の失われる値の数(キーごとの頂点の数の和)も返す。
    // 前提: 層の入力は、並べ替えの前の入力のメッシュである。渡す鏡像の層は、並べ替えの前はこの層より下にあり、並べ替えの後はこの層より上にある層である。
    #[must_use]
    pub(crate) fn with鏡像の下へ移した(&self, 層の入力: &crate::位相つきのメッシュ, またいだ鏡像の層list: &[またいだ鏡像の層<'_>]) -> 鏡像の下へ畳んだ値<Self> {
        let 畳んだ = calc鏡像の下へ畳んだシェイプキーlist(self, 層の入力, またいだ鏡像の層list);
        let 捨てる数 = 畳んだ.捨てる数();
        match Self::try_from次の識別子とシェイプキーlist(self.次の識別子, 畳んだ.into値()) {
            Ok(層) => 鏡像の下へ畳んだ値::from値と捨てる数(層, 捨てる数),
            Err(理由) => panic!("控えを畳んでも、シェイプキーの層の不変条件(識別子と名前が重ならない)は保たれるはずである(破れたのはバグである): {理由}"),
        }
    }

    pub fn 次に足すシェイプキーの識別子(&self) -> シェイプキーの識別子 {
        self.次の識別子
    }
    // @explain 指定した識別子のシェイプキー。層に無ければ None を返す。
    pub(crate) fn findシェイプキー(&self, 識別子: シェイプキーの識別子) -> Option<&シェイプキー> {
        self.find添字(識別子).map(|添字| &self.シェイプキーlist[添字])
    }

    fn find添字(&self, 識別子: シェイプキーの識別子) -> Option<usize> {
        self.シェイプキーlist.iter().position(|対象のシェイプキー| *対象のシェイプキー.識別子() == 識別子)
    }

    /// @explain 合成する順のシェイプキー。
    pub fn iterシェイプキー(&self) -> std::slice::Iter<'_, シェイプキー> {
        self.シェイプキーlist.iter()
    }
}
