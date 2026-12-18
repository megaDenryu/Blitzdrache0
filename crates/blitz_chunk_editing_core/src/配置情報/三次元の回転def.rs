//! @proof @explain @contract 三次元の回転: 長さ1のクォータニオンを持ち、どの向きへも回せる配置情報の回転。動物が選ぶ。
//! インスペクターには x・y・z の軸のまわりの角度(度)の欄を3つ出し、角度の組との行き来の計算は `blitz_math` の `回転の角度の組` に任せる。
//! 保存の形との境では x・y・z・w の成分の配列で行き来し、読むときに長さが1から離れた成分を壊れた値として拒む。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::{インスペクターの欄, 欄の値, 欄の変更, 欄の数値};
use blitz_math::{クォータニオン, ローカル, ワールド, 回転の角度の組};

use crate::配置情報::欄の値から単位の値への変換def::欄の値から単位の値への変換;
use crate::{座標軸, 配置情報の値の生成Error, 配置情報の回転, 配置情報の既定の欄, 配置情報の欄の適用Error};

/// @contract 成分の長さが1から離れてよい幅。単精度で保存した長さ1のクォータニオンの丸めはこの幅に収まる。
const 長さの許容差: f32 = 1.0e-3;

/// @proof 三次元の回転とは、物のローカルの座標からワールドの座標への、長さ1のクォータニオンのことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 三次元の回転(クォータニオン<ローカル, ワールド>);

impl M不変Data for 三次元の回転 {}
impl MValueObject for 三次元の回転 {}

impl Default for 三次元の回転 {
    fn default() -> Self {
        Self(クォータニオン::軸が一致する回転())
    }
}

impl 三次元の回転 {
    /// @contract クォータニオンから作る。クォータニオンは作るときに長さ1へ揃えてあるため、検査しない。
    pub fn fromクォータニオン(回転: クォータニオン<ローカル, ワールド>) -> Self {
        Self(回転)
    }

    /// @contract x・y・z・w の順の成分から作る。成分が有限でないか、長さが1から許容差より離れていれば拒む。保存の形から読むときに使う。
    pub fn try_from_xyzw配列(成分: [f32; 4]) -> Result<Self, 配置情報の値の生成Error> {
        if !成分.iter().all(|成分| 成分.is_finite()) {
            return Err(配置情報の値の生成Error::回転の成分が有限でない);
        }
        let 長さ = 成分.iter().map(|成分| 成分 * 成分).sum::<f32>().sqrt();
        if (長さ - 1.0).abs() > 長さの許容差 {
            return Err(配置情報の値の生成Error::回転の長さが1でない);
        }
        クォータニオン::try_from_xyzw配列(成分).map(Self).map_err(|_| 配置情報の値の生成Error::回転の長さが1でない)
    }

    /// @contract z・x・y の軸の順に回す角度の組から作る。角度が有限でなければ拒む。
    pub fn try_from回転の角度の組(角度の組: 回転の角度の組) -> Result<Self, 配置情報の値の生成Error> {
        角度の組.try_toクォータニオン().map(Self).map_err(|_| 配置情報の値の生成Error::角度が有限でない)
    }

    /// @contract z・x・y の軸の順に回すとした角度の組。x の角度は -90度から90度、y と z の角度は -180度から180度に入る。
    pub fn to回転の角度の組(&self) -> 回転の角度の組 {
        回転の角度の組::fromクォータニオン(self.0)
    }

    pub fn クォータニオン(&self) -> クォータニオン<ローカル, ワールド> {
        self.0
    }

    /// @explain x・y・z・w の順の成分。保存の形へ書くときに使う。
    pub fn to_xyzw配列(self) -> [f32; 4] {
        self.0.境界用xyzw配列()
    }
}

impl 配置情報の回転 for 三次元の回転 {
    fn toクォータニオン(&self) -> クォータニオン<ローカル, ワールド> {
        self.0
    }

    fn 欄list(&self) -> Vec<インスペクターの欄<配置情報の既定の欄>> {
        let 角度の組 = self.to回転の角度の組();
        座標軸::全部
            .into_iter()
            .map(|軸| {
                let 度 = f64::from(角度の組.軸まわりの角度(軸.to符号付きの座標軸()).to度());
                配置情報の既定の欄::回転(軸).to書き換えられる欄(欄の値::度(欄の数値::new(度)))
            })
            .collect()
    }

    fn try_apply欄の変更(&self, 変更: &欄の変更<配置情報の既定の欄>) -> Result<Self, 配置情報の欄の適用Error> {
        let 配置情報の既定の欄::回転(軸) = *変更.識別子() else {
            return Err(配置情報の欄の適用Error::欄を持たない);
        };
        let 角度 = 変更.新しい値().try_toラジアン()?;
        Self::try_from回転の角度の組(self.to回転の角度の組().with軸まわりの角度(軸.to符号付きの座標軸(), 角度)).map_err(Into::into)
    }
}
