//! @explain @see 空間に属する慣性テンソル(重心まわりの慣性の対称正定値3×3行列)。主軸と主慣性から I = P J Pᵀ で組み、角速度を角運動量へ写す。
//! ジャイロ項を陰的に1段解く計算もここが持つ。行列の演算はこの型の内側に閉じ、公開する署名は角速度・角運動量・秒だけである。
//! 参照: `_doc/設計/剛体の状態と接触.md`「判断4」「判断8」。

use std::fmt;
use std::marker::PhantomData;

use glam::Mat3;

use super::rotation::クォータニオン;
use super::space::空間;
use super::回転衝撃def::回転衝撃;
use super::角速度def::角速度;
use crate::units::{キログラム平方メートル, 秒};

#[repr(transparent)]
pub struct 慣性テンソル<空間種> {
    内部: Mat3,
    _空間: PhantomData<空間種>,
}

impl<空間種: 空間> 慣性テンソル<空間種> {
    /// @explain 主軸(主軸座標からこの空間への回転)と主慣性の3値から I = P diag(J) Pᵀ を組む。
    pub fn from主軸と主慣性<軸空間: 空間>(主軸: &クォータニオン<軸空間, 空間種>, 主慣性: [キログラム平方メートル; 3]) -> Self {
        let 回転 = Mat3::from_quat(主軸.内部クォータニオン());
        let 対角 = Mat3::from_diagonal(glam::Vec3::new(主慣性[0].値(), 主慣性[1].値(), 主慣性[2].値()));
        Self::from内部(回転 * 対角 * 回転.transpose())
    }

    /// @explain 角運動量 L = I ω。
    pub fn 角速度を角運動量へ写す(&self, 角速度: 角速度<空間種>) -> 回転衝撃<空間種> {
        回転衝撃::from内部(self.内部 * 角速度.内部ベクトル())
    }

    /// @explain @contract ジャイロ項を後退オイラー法で離散化した式 f(ω₁) = I (ω₁ − ω₀) + h ω₁ × (I ω₁) = 0 を、ω₀ でのニュートン法1回で解いた ω₁。
    /// ヤコビ行列は Jf = I + h ([ω₀]× I − [I ω₀]×) であり、ω₁ = ω₀ − Jf⁻¹ (h ω₀ × (I ω₀)) である。
    /// 慣性が定数である局所座標の角速度で呼ぶ。陽的に足すと高速回転で発散し、省くと中間軸の反転が再現されない(判断8)。
    pub fn calcジャイロ項を陰的に解いた角速度(&self, 角速度: 角速度<空間種>, 刻み幅: 秒) -> 角速度<空間種> {
        let 角速度の成分 = 角速度.内部ベクトル();
        let h = 刻み幅.値();
        let 角運動量 = self.内部 * 角速度の成分;
        let 残差 = h * 角速度の成分.cross(角運動量);
        let ヤコビ = self.内部 + h * (外積の行列(角速度の成分) * self.内部 - 外積の行列(角運動量));
        角速度::from内部(角速度の成分 - ヤコビ.inverse() * 残差)
    }

    /// @rejected @explain ジャイロ項を前進オイラー法で陽的に足した ω₁ = ω₀ − h I⁻¹ (ω₀ × (I ω₀))。剛体の予測の正典は陰的1段であり、この形は主軸の外の高速回転で
    /// 発散することの反証(判断8)だけが読む。
    pub fn calcジャイロ項を陽的に足した角速度(&self, 角速度: 角速度<空間種>, 刻み幅: 秒) -> 角速度<空間種> {
        let 角速度の成分 = 角速度.内部ベクトル();
        角速度::from内部(角速度の成分 - 刻み幅.値() * (self.内部.inverse() * 角速度の成分.cross(self.内部 * 角速度の成分)))
    }

    pub(crate) fn from内部(内部: Mat3) -> Self {
        Self { 内部, _空間: PhantomData }
    }
}

// @explain a との外積を表す3×3行列 [a]×。[a]× v = a × v である。
fn 外積の行列(a: glam::Vec3) -> Mat3 {
    Mat3::from_cols(glam::Vec3::new(0.0, a.z, -a.y), glam::Vec3::new(-a.z, 0.0, a.x), glam::Vec3::new(a.y, -a.x, 0.0))
}

// @purpose 手動実装: deriveは幻影型パラメータ自身にも境界を要求するが、空間種は実行時表現を持たない。
impl<空間種> Clone for 慣性テンソル<空間種> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<空間種> Copy for 慣性テンソル<空間種> {}

impl<空間種> PartialEq for 慣性テンソル<空間種> {
    fn eq(&self, 相手: &Self) -> bool {
        self.内部 == 相手.内部
    }
}

impl<空間種> fmt::Debug for 慣性テンソル<空間種> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("慣性テンソル").field("内部", &self.内部).finish()
    }
}
