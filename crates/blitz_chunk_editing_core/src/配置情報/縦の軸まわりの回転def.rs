//! 縦の軸まわりの回転: 縦の軸(ワールドの y。上の向き)のまわりの角度だけを持ち、傾きを表せない配置情報の回転。建物が選ぶ。
//! 正の角度は、上から見て東(x)を北(z の負の向き)へ回す向きであり、今の建物の向き(`建物の配置` の向き。three.js の `rotation.y`)と同じである。y の軸のまわりの右手の回転にあたる。
//! インスペクターには y の軸のまわりの角度(度)の欄を1つ出す。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::{インスペクターの欄, 欄の値, 欄の変更, 欄の数};
use blitz_math::{クォータニオン, ラジアン, ローカル, ワールド};

use crate::配置情報::欄の値の読み取り::欄の値の読み取り;
use crate::{座標軸, 配置情報の値の生成Error, 配置情報の回転, 配置情報の既定の欄, 配置情報の欄の適用Error};

/// 縦の軸まわりの回転とは、縦の軸のまわりの有限の角度のことである。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct 縦の軸まわりの回転 {
    角度: ラジアン,
}

impl M不変Data for 縦の軸まわりの回転 {}
impl MValueObject for 縦の軸まわりの回転 {}

impl 縦の軸まわりの回転 {
    /// 角度が有限であることを確かめて作る。
    pub fn try_new(角度: ラジアン) -> Result<Self, 配置情報の値の生成Error> {
        if !角度.値().is_finite() {
            return Err(配置情報の値の生成Error::角度が有限でない);
        }
        Ok(Self { 角度 })
    }

    /// 縦の軸のまわりの角度。
    pub fn 角度(&self) -> ラジアン {
        self.角度
    }
}

impl 配置情報の回転 for 縦の軸まわりの回転 {
    fn toクォータニオン(&self) -> クォータニオン<ローカル, ワールド> {
        let 半分 = self.角度.値() / 2.0;
        match クォータニオン::try_new(0.0, 半分.sin(), 0.0, 半分.cos()) {
            Ok(回転) => 回転,
            Err(誤り) => panic!("有限の角度の縦の軸まわりの回転は長さ1のクォータニオンになるという不変条件が破られた: {誤り}"),
        }
    }

    fn 欄の並び(&self) -> Vec<インスペクターの欄<配置情報の既定の欄>> {
        let 度 = f64::from(self.角度.値().to_degrees());
        vec![配置情報の既定の欄::回転(座標軸::Y).to書き換えられる欄(欄の値::度(欄の数::new(度)))]
    }

    fn try_apply欄の変更(&self, 変更: &欄の変更<配置情報の既定の欄>) -> Result<Self, 配置情報の欄の適用Error> {
        if *変更.識別子() != 配置情報の既定の欄::回転(座標軸::Y) {
            return Err(配置情報の欄の適用Error::欄を持たない);
        }
        Ok(Self::try_new(変更.新しい値().try_toラジアン()?)?)
    }
}
