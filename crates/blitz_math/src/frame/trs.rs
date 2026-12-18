//! @explain TRS(平行移動・回転・スケール)からの変換合成。ジョイント階層のローカル変換組み立てに使う。

use glam::Mat4;

use super::position::位置;
use super::rotation::クォータニオン;
use super::space::空間;
use super::transform::変換;
use super::軸ごとの倍率def::軸ごとの倍率;

impl<入力空間: 空間, 出力空間: 空間> 変換<入力空間, 出力空間> {
    /// @explain 平行移動・回転・軸ごとの倍率から変換を合成する(判断43)。均一の倍率は全成分に同じ値を持たせる。
    pub fn from平行移動と回転と倍率(平行移動: 位置<出力空間>, 回転: クォータニオン<入力空間, 出力空間>, スケール: 軸ごとの倍率) -> Self {
        let 平行移動行列 = Mat4::from_translation(平行移動.内部ベクトル());
        let 回転行列 = Mat4::from_quat(回転.内部クォータニオン());
        let スケール行列 = Mat4::from_scale(スケール.内部ベクトル());
        変換::from内部(平行移動行列 * 回転行列 * スケール行列)
    }
}
