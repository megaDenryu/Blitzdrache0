//! 形の持ち込みの組み立て: 形の材料の列を、取り込んだメッシュの上に UV の層と材質の層を積んだ、新しい形の列にする。

use std::sync::Arc;

use blitz_model_editing_core::{取り込んだメッシュ, 取り込んだ頂点の番号, 形, 面の材質};
use blitz_prefab_editing_core::{共有される形, 新しい形};

use crate::{三角形, 取り込みのコマンドの生成Error, 形の材料, 識別子の起点};

/// 形の持ち込みの組み立てとは、取り込む形の材料の列と識別子の起点を持ち、新しい形の列を作る値のことである。
pub(crate) struct 形の持ち込みの組み立て<'a> {
    形list: &'a [形の材料],
    起点: 識別子の起点,
}

impl<'a> 形の持ち込みの組み立て<'a> {
    /// 取り込む形の材料の列と、識別子の起点から作る。
    pub(crate) fn from形listと起点(形list: &'a [形の材料], 起点: 識別子の起点) -> Self {
        Self { 形list, 起点 }
    }

    /// 新しい形の列を作る。識別子は、起点から材料の列の順に連番で当てる。
    pub(crate) fn try_組み立てる(&self) -> Result<Vec<新しい形>, 取り込みのコマンドの生成Error> {
        self.形list.iter().enumerate().map(|(添字, 材料)| self.try_新しい形にする(添字, 材料)).collect()
    }

    fn try_新しい形にする(&self, 添字: usize, 材料: &形の材料) -> Result<新しい形, 取り込みのコマンドの生成Error> {
        let 形名 = 材料.名前().文字列();
        let 面list = 材料.面list().iter().map(|面| try_to頂点の番号list(面, 形名)).collect::<Result<Vec<_>, _>>()?;
        let メッシュ = 取り込んだメッシュ::try_from頂点と面(材料.頂点の位置list().to_vec(), 面list).map_err(|理由| 取り込みのコマンドの生成Error::取り込んだメッシュを作れない { 形名: 形名.to_owned(), 理由 })?;
        let 材質list = self.try_面の材質の列にする(材料)?;
        let 積み重ね = Arc::new(メッシュ)
            .try_to層の積み重ね(材料.角のuvlist().map(<[_]>::to_vec), 材質list)
            .map_err(|理由| 取り込みのコマンドの生成Error::形の層を積めない { 形名: 形名.to_owned(), 理由 })?;
        let 共有 = Arc::new(共有される形::from形(形::from積み重ね(積み重ね)));
        Ok(新しい形::from識別子と名前と形(self.起点.try_calc形の識別子(添字)?, 材料.名前().clone(), 共有))
    }

    // 面ごとの材質の材料の番号を、面の材質(材質Mapの識別子か未割り当て)にする。材質を割り当てた面が無ければ None を返す。
    fn try_面の材質の列にする(&self, 材料: &形の材料) -> Result<Option<Vec<面の材質>>, 取り込みのコマンドの生成Error> {
        let Some(列) = 材料.面の材質list() else {
            return Ok(None);
        };
        let 面の材質list = 列
            .iter()
            .map(|材質| match 材質 {
                Some(番号) => self.起点.try_calc材質の識別子(番号.添字()).map(面の材質::割り当てあり),
                None => Ok(面の材質::未割り当て),
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Some(面の材質list))
    }
}

// 三角形の頂点の添字3つを、取り込んだ頂点の番号の列にする。
fn try_to頂点の番号list(面: &三角形, 形名: &str) -> Result<Vec<取り込んだ頂点の番号>, 取り込みのコマンドの生成Error> {
    面.頂点の添字()
        .into_iter()
        .map(|添字| {
            u32::try_from(添字)
                .map(取り込んだ頂点の番号::from番号)
                .map_err(|_| 取り込みのコマンドの生成Error::頂点の番号が数えられる数を超える { 形名: 形名.to_owned() })
        })
        .collect()
}
