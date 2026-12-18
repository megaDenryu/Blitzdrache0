//! @explain @purpose @see 取り込んだ形の積み重ねの計算: 取り込んだメッシュと、面の角ごとの UV の列と、面ごとの材質の列から、元の形の層の上に UV の層と材質の層を積んだ層の積み重ねを作る。
//! 根拠(`.claude/規約/コード/分割.md` の切り出しの根拠義務の条5): 入力(取り込んだメッシュ・UV の列・材質の列)から答え(層の積み重ね)を返す1つの計算であり、取り込んだメッシュの状態を進めない。UV の層と材質の層と控えた形を作る関数はこのクレートの中にだけ見えているので、層の不変条件を持つこのクレートが組み立てを持ち、取り込みのクレートは層の中身を知らずに済む。
//! 参照: `_doc/設計/glTFの取り込みの実装の設計.md` の決め5。

use std::sync::Arc;

use blitz_design::MEntity;

use super::{取り込んだメッシュ, 取り込んだ形の積み重ねの生成Error};
use crate::属性の層の形::控えた形;
use crate::{UVの層, 位相つきのメッシュ, 元の形の層, 属性の層, 層の積み重ね, 層の識別子, 操作の層, 操作の層の中身, 材質の割り当て, 材質の層, 面の材質, 面の角のUV};

impl 取り込んだメッシュ {
    /// @explain @contract @coupled この取り込んだメッシュを元の形の層に持ち、その上に UV の層と材質の層を積んだ層の積み重ねを作る。
    /// UV の列は、元の形の層が作るメッシュの面の角の順番(面の順 × 面の中の角の順)に並べ、UV が1つでも置かれていれば UV の層を積む。材質の列は面の順番に並べ、材質を割り当てた面が1つでもあれば材質の層を積む。どちらの列も無いことがある。
    /// 材質の識別子が材質Mapにあるかは確認しない(材質Mapを持つプレハブの確認が確認する)。列の長さが面の角の数か面の数と違えば断る。層には名前を付けない。
    pub fn try_to層の積み重ね(self: &Arc<Self>, uvlist: Option<Vec<面の角のUV>>, 材質list: Option<Vec<面の材質>>) -> Result<層の積み重ね, 取り込んだ形の積み重ねの生成Error> {
        let 元の形の層 = 元の形の層::取り込んだメッシュ(Arc::clone(self));
        let mut 操作の層list = Vec::new();
        let メッシュ = 元の形の層.toメッシュ();
        let mut 次の層 = 元の形の層::識別子.calc次の識別子();
        if let Some(uvの層) = self.try_to_uvの層(&メッシュ, uvlist)? {
            操作の層list.push(操作の層::from識別子と中身(次の層, 操作の層の中身::UVの層(uvの層)));
            次の層 = 次の層.calc次の識別子();
        }
        if let Some(材質の層) = self.try_to材質の層(&メッシュ, 材質list)? {
            操作の層list.push(操作の層::from識別子と中身(次の層, 操作の層の中身::属性の層(属性の層::材質(材質の層))));
            次の層 = 次の層.calc次の識別子();
        }
        Ok(to確認済みの積み重ね(元の形の層, 操作の層list, 次の層))
    }

    // @explain UV の列の長さを確認し、UV が1つでも置かれていれば、メッシュを控えた形にした UV の層を作る。列が無いか、全部が未設定なら None を返す。
    fn try_to_uvの層(&self, メッシュ: &位相つきのメッシュ, uvlist: Option<Vec<面の角のUV>>) -> Result<Option<UVの層>, 取り込んだ形の積み重ねの生成Error> {
        let Some(uvlist) = uvlist else {
            return Ok(None);
        };
        if uvlist.len() != self.面の角の数() {
            return Err(取り込んだ形の積み重ねの生成Error::UVの数が面の角の数と違う {
                uvの数: uvlist.len(),
                面の角の数: self.面の角の数(),
            });
        }
        if uvlist.iter().all(|uv| matches!(uv, 面の角のUV::未設定)) {
            return Ok(None);
        }
        match UVの層::try_from形とuvlist(Arc::new(控えた形::fromメッシュ(メッシュ)), uvlist) {
            Ok(層) => Ok(Some(層)),
            Err(理由) => panic!("元の形の層が作るメッシュの面の角の数は、取り込んだメッシュの面の角の数に等しいはずである: {理由}"),
        }
    }

    // @explain 材質の列の長さを確認し、材質を割り当てた面が1つでもあれば、その面の識別子から材質への割り当てを持つ材質の層を作る。列が無いか、全部が未割り当てなら None を返す。
    fn try_to材質の層(&self, メッシュ: &位相つきのメッシュ, 材質list: Option<Vec<面の材質>>) -> Result<Option<材質の層>, 取り込んだ形の積み重ねの生成Error> {
        let Some(材質list) = 材質list else {
            return Ok(None);
        };
        if 材質list.len() != self.面の数() {
            return Err(取り込んだ形の積み重ねの生成Error::材質の数が面の数と違う {
                材質の数: 材質list.len(),
                面の数: self.面の数(),
            });
        }
        let 割り当てlist: Vec<材質の割り当て> = メッシュ
            .面list()
            .iter()
            .zip(材質list)
            .filter_map(|(面, 材質)| match 材質 {
                面の材質::割り当てあり(材質) => Some(材質の割り当て::from面と材質(面.識別子().clone(), 材質)),
                面の材質::未割り当て => None,
            })
            .collect();
        if 割り当てlist.is_empty() {
            return Ok(None);
        }
        match 材質の層::try_from割り当てlist(割り当てlist) {
            Ok(層) => Ok(Some(層)),
            Err(理由) => panic!("元の形の層が作るメッシュの面の識別子は重ならないはずである: {理由}"),
        }
    }
}

// @explain @contract 元の形の層と、識別子を1から順に発行した操作の層の列から、層の積み重ねを作る。識別子は元の形の層の次から重ならずに発行しているので、不変条件を破っていればプログラムの誤りとして panic する。
fn to確認済みの積み重ね(元の形の層: 元の形の層, 操作の層list: Vec<操作の層>, 次の層: 層の識別子) -> 層の積み重ね {
    match 層の積み重ね::try_from元の形の層と操作の層listと次に発行する層の識別子(元の形の層, 操作の層list, 次の層) {
        Ok(積み重ね) => 積み重ね,
        Err(理由) => panic!("元の形の層の次から順に発行した操作の層の識別子は、積み重ねの不変条件を満たすはずである: {理由}"),
    }
}
