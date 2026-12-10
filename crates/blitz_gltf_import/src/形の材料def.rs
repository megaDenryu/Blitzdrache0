//! 形の材料: 契約a1 の2。glTF のメッシュ1つを、継ぎ目をまとめた形にした材料。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{ローカル, 位置};
use blitz_model_editing_core::面の角のUV;
use blitz_prefab_editing_core::形の名前;

use crate::{三角形, 材質の材料の番号};

/// 形の材料とは、(メッシュの番号, 鏡写しの偶奇)ごとに1つ作る、形の名前・頂点の位置の列・面の列・面の角ごとの UV の列(無いこともある)・面ごとの材質の材料の番号の列(無いこともある)の組のことである。
/// 面の角の UV は、面の列と同じ順番で、各面の中の角の順番に並べて持ち、v は 1 − v に直してある。面は、面を外から見て反時計回りの順であり、鏡写しの形では反映済みである。
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct 形の材料 {
    名前: 形の名前,
    頂点の位置list: Vec<位置<ローカル>>,
    面list: Vec<三角形>,
    角のuvlist: Option<Vec<面の角のUV>>,
    面の材質list: Option<Vec<Option<材質の材料の番号>>>,
}

impl M不変Data for 形の材料 {}
impl MValueObject for 形の材料 {}

impl 形の材料 {
    /// 名前・頂点の位置・面・面の角の UV・面ごとの材質から作る。
    pub(crate) fn from材料(名前: 形の名前, 頂点の位置list: Vec<位置<ローカル>>, 面list: Vec<三角形>, 角のuvlist: Option<Vec<面の角のUV>>, 面の材質list: Option<Vec<Option<材質の材料の番号>>>) -> Self {
        Self {
            名前,
            頂点の位置list,
            面list,
            角のuvlist,
            面の材質list,
        }
    }

    /// 形の名前。
    pub(crate) fn 名前(&self) -> &形の名前 {
        &self.名前
    }

    /// 頂点の位置の列。
    pub(crate) fn 頂点の位置list(&self) -> &[位置<ローカル>] {
        &self.頂点の位置list
    }

    /// 面の列。
    pub(crate) fn 面list(&self) -> &[三角形] {
        &self.面list
    }

    /// 面の角ごとの UV の列。UV が1つも無ければ None を返す。
    pub(crate) fn 角のuvlist(&self) -> Option<&[面の角のUV]> {
        self.角のuvlist.as_deref()
    }

    /// 面ごとの材質の材料の番号の列。材質を割り当てた面が1つも無ければ None を返す。
    pub(crate) fn 面の材質list(&self) -> Option<&[Option<材質の材料の番号>]> {
        self.面の材質list.as_deref()
    }
}
