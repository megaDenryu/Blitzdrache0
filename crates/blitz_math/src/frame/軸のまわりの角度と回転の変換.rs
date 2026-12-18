//! @purpose @explain 軸のまわりの角度と回転の変換。受け取るのは1つの座標軸か方向とそのまわりの角度、返すのはその角度で回す回転である。
//! 3つの軸のまわりの角度の組と回転の行き来は `回転の角度の組` が持つ。
//! 回転の定義から分けているのは、角度から回転を作ることが、呼び出し側が中身(軸の向きと三角関数)を知らずに呼べる1つの工程だからである。

use glam::Quat;

use super::direction::方向;
use super::rotation::{クォータニオン, クォータニオンの生成Error};
use super::space::空間;
use super::符号付きの座標軸def::符号付きの座標軸;
use crate::units::ラジアン;

impl<入力空間: 空間, 出力空間: 空間> クォータニオン<入力空間, 出力空間> {
    /// @explain 座標軸のまわりに角度だけ回す回転。角度が有限でなければ拒む。
    pub fn try_from座標軸のまわりの角度(軸: 符号付きの座標軸, 角度: ラジアン) -> Result<Self, クォータニオンの生成Error> {
        Self::try_from_xyzw配列(Quat::from_axis_angle(方向::<入力空間>::from符号付きの座標軸(軸).内部ベクトル(), 角度.値()).to_array())
    }

    /// @explain @contract 入力空間の方向のまわりに角度だけ回す回転。角度の正の向きは、方向のまわりの右手の回転である。角度が有限でなければ拒む。
    pub fn try_from方向のまわりの角度(軸: 方向<入力空間>, 角度: ラジアン) -> Result<Self, クォータニオンの生成Error> {
        Self::try_from_xyzw配列(Quat::from_axis_angle(軸.内部ベクトル(), 角度.値()).to_array())
    }
}
