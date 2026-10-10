//! 接触の場面の試験が共通して読む、接触の一刻みの工程そのものを組む部分(判断18・19)。
//! 細分数16と細分の刻み幅1/960秒は判断19が確定した値である(2026-09-04の箱の塔の実測)。
//! 剛体の登録(`tower_fixture` など)と分けているのは、こちらが刻み幅と品質と混合則という起動時の設定を決める工程であり、あちらが世界に物を置く工程だからである。

use blitz_collision::dynamic_index::{動く形の空間索引, 箱に持たせるゆとりの幅};
use blitz_math::{メートル毎秒, メートル毎秒毎秒, 秒};

use super::pipeline_def::剛体の接触の一刻みの工程;
use super::pipeline_history::接触履歴の保持;
use super::pipeline_solver::接触の解法ソルバー;
use super::pipeline_space::接触の空間と世界;
use super::接触の品質と時間の構成値の定義::接触の品質と時間の構成値;
use crate::constraint_graph::一様な加速度;
use crate::contact::friction_coefficient::摩擦係数;
use crate::contact::material_id::材質の識別子;
use crate::contact::mixing_rule::混合則;
use crate::contact::mixing_rule_builder::混合則の組み立て;
use crate::contact::restitution_coefficient::反発係数;
use crate::contact::solver_quality::接触を解く品質の設定;
use crate::contact::surface_property::表面物性;
use crate::contact::velocity_stage::接触の速度段階;
use crate::rigid_xpbd::{ジャイロ項の扱い, 細分の予測器, 細分数};
use crate::xpbd::刻み幅;

/// 判断19が2026-09-04の箱の塔の実測で確定した細分数。
pub(super) const 確定した細分数: u32 = 16;

pub(super) fn 試験の材質() -> 材質の識別子 {
    材質の識別子::new(0)
}

/// 判断19が確定した細分数16で組む。細分数を変えた比較の検査だけが `細分数を指定して試験の接触の一刻みの工程を組む` を読む。
pub(super) fn 試験の接触の一刻みの工程を組む() -> 剛体の接触の一刻みの工程 {
    細分数を指定して試験の接触の一刻みの工程を組む(確定した細分数)
}

pub(super) fn 細分数を指定して試験の接触の一刻みの工程を組む(細分の数: u32) -> 剛体の接触の一刻みの工程 {
    let Ok(摩擦) = 摩擦係数::try_new(0.5) else {
        panic!("試験の摩擦係数を作れない");
    };
    細分数と摩擦係数を指定して試験の接触の一刻みの工程を組む(細分の数, 摩擦)
}

/// 静止摩擦係数と動摩擦係数を同じ値に指定して組む。接線の荷重を持つ場面(坂の上の箱)の検査だけが読む。
pub(super) fn 細分数と摩擦係数を指定して試験の接触の一刻みの工程を組む(細分の数: u32, 摩擦: 摩擦係数) -> 剛体の接触の一刻みの工程 {
    let 基本秒 = 秒::new(1.0 / 60.0);
    let Ok(基本幅) = 刻み幅::try_new(基本秒) else {
        panic!();
    };
    let Ok(n) = 細分数::try_new(細分の数) else {
        panic!();
    };
    let Ok(細分の数の非零) = u16::try_from(細分の数) else {
        panic!();
    };
    let 細分秒 = 秒::new(1.0 / (60.0 * f32::from(細分の数の非零)));
    let Ok(細分幅) = 刻み幅::try_new(細分秒) else {
        panic!();
    };
    let Ok(品質) = 接触を解く品質の設定::try_new(2, 4) else {
        panic!();
    };
    let 混合則 = 試験の材質の混合則を組む(摩擦);
    let 重力 = 一様な加速度::from成分(メートル毎秒毎秒::new(0.0), メートル毎秒毎秒::new(-9.8), メートル毎秒毎秒::new(0.0));
    let 予測器 = 細分の予測器::new(細分幅, 重力, ジャイロ項の扱い::陰的に一段解く);
    let 速度段階 = 接触の速度段階::new(細分幅, メートル毎秒::new(0.01));
    let 空間索引 = 動く形の空間索引::fromゆとりの幅(箱に持たせるゆとりの幅::人型と家具の大きさに見合う既定の幅());
    let Ok(品質と時間の構成値) = 接触の品質と時間の構成値::try_new(基本幅, n, 細分幅, 品質, 混合則) else {
        panic!("休止の閾値を細分の本数へ写せない刻み幅である");
    };
    剛体の接触の一刻みの工程::new(
        品質と時間の構成値,
        接触の空間と世界::new(空間索引),
        接触履歴の保持::from見込みの接触点の数(64),
        接触の解法ソルバー::new(予測器, 速度段階),
    )
}

// 試験の材質1つに指定の摩擦(既定0.5)と反発0の表面物性を与えた混合則。工程の組み立てから分けているのは、こちらが材質と物性を決める工程だからである。
fn 試験の材質の混合則を組む(摩擦: 摩擦係数) -> 混合則 {
    let mut 組み立て = 混合則の組み立て::new();
    let Ok(物性) = 表面物性::try_new(摩擦, 摩擦, 反発係数::零()) else {
        panic!("試験の表面物性を作れない");
    };
    let Ok(()) = 組み立て.try_表面物性を登録する(試験の材質(), 物性) else {
        panic!("試験の表面物性を登録できない");
    };
    let Ok(混合則) = 組み立て.try_組み立てる() else {
        panic!("試験の混合則を組み立てられない");
    };
    混合則
}
