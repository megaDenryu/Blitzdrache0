//! @explain @contract @see 材質の層の保存の形。材質の割り当て(面の識別子を由来の表の番号で、材質の識別子を番号で持つ)の列を持つ。
//! 列は、層の結果のメッシュの面の並び順で、メッシュにある面の割り当てを並べ、その後ろへ、メッシュに無い面の割り当てを面の識別子の順に並べる(`材質の層::保存する順の割り当てlist`)。同じ値の層は、いつも同じ内容に書く。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md` の判断4・判断7。

use serde::{Deserialize, Serialize};

use super::材質の割り当て素データdef::材質の割り当て素データ;
use super::{モデルの値の確認Error, 由来の表の書き手, 読んだ由来の表};
use crate::{位相つきのメッシュ, 材質の層};

#[derive(Serialize, Deserialize)]
pub(super) struct 材質の層素データ {
    割り当てlist: Vec<材質の割り当て素データ>,
}

impl 材質の層素データ {
    // @purpose 層の結果のメッシュは、割り当てを並べる順を決めるためだけに読む。
    pub(super) fn from材質の層(層: &材質の層, 層の結果のメッシュ: &位相つきのメッシュ, 書き手: &mut 由来の表の書き手) -> Self {
        Self {
            割り当てlist: 層.保存する順の割り当てlist(層の結果のメッシュ).iter().map(|割り当て| 材質の割り当て素データ::from材質の割り当て(割り当て, 書き手)).collect(),
        }
    }

    // @explain @contract 面の番号が由来の表の面の行を指すことと、同じ面を2回含まないことを確認して、材質の層を作る。材質が材質Mapにあるかは、ここでは確認しない。
    pub(super) fn try_to材質の層(&self, 表: &読んだ由来の表) -> Result<材質の層, モデルの値の確認Error> {
        let 割り当てlist = self.割り当てlist.iter().map(|割り当て| 割り当て.try_to材質の割り当て(表)).collect::<Result<Vec<_>, _>>()?;
        Ok(材質の層::try_from割り当てlist(割り当てlist)?)
    }
}
