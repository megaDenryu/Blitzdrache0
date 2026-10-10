//! 剛体の接触の一刻みの工程の単体試験が使う場面の組み立て(判断19)。
//! 試験そのもの(`pipeline_tests`)と分けているのは、こちらが場面を組む工程であり、あちらが測って判定する工程だからである。

use blitz_collision::dynamic_index::{動く形の空間索引, 箱に持たせるゆとりの幅};
use blitz_collision::shape::直方体の軸ごとの半分の長さ;
use blitz_math::{キログラム, メートル, ワールド, 位置, 秒};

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
use crate::rigid_body::{剛体の台帳, 剛体の識別子, 姿勢, 質量特性, 運動状態, 運動Kind, 配置};
use crate::rigid_xpbd::{ジャイロ項の扱い, 細分の予測器, 細分数};
use crate::xpbd::刻み幅;

pub(super) const 基本刻みの秒: f32 = 1.0 / 60.0;

fn テスト配置() -> 配置 {
    let 零 = メートル::new(0.0);
    配置::new(位置::<ワールド>::new(零, 零, 零), 姿勢::恒等())
}

pub(super) fn テスト工程を作る(細分の数: u32) -> (剛体の接触の一刻みの工程, 剛体の台帳, 剛体の識別子) {
    let mut 台帳 = 剛体の台帳::空();
    let id = 一辺1メートルの箱を台帳へ登録する(&mut 台帳);

    let 基本秒 = 秒::new(基本刻みの秒);
    let Ok(基本幅) = 刻み幅::try_new(基本秒) else {
        panic!();
    };
    let Ok(n) = 細分数::try_new(細分の数) else {
        panic!();
    };
    let Ok(n_u16) = u16::try_from(細分の数) else {
        panic!();
    };
    let n_f32 = f32::from(n_u16);
    let 細分秒 = 秒::new(基本刻みの秒 / n_f32);
    let Ok(細分幅) = 刻み幅::try_new(細分秒) else {
        panic!();
    };
    let Ok(品質) = 接触を解く品質の設定::try_new(2, 4) else {
        panic!();
    };
    let mat = 材質の識別子::new(0);
    let 混合則 = 試験の材質の混合則を組む(mat);
    let 予測器 = 細分の予測器::new(細分幅, 一様な加速度::零(), ジャイロ項の扱い::陰的に一段解く);
    let 速度段階 = 接触の速度段階::new(細分幅, blitz_math::メートル毎秒::new(0.01));
    let 空間索引 = 動く形の空間索引::fromゆとりの幅(箱に持たせるゆとりの幅::人型と家具の大きさに見合う既定の幅());

    let Ok(品質と時間の構成値) = 接触の品質と時間の構成値::try_new(基本幅, n, 細分幅, 品質, 混合則) else {
        panic!("休止の閾値を細分の本数へ写せない刻み幅である");
    };
    let mut 工程 = 剛体の接触の一刻みの工程::new(
        品質と時間の構成値,
        接触の空間と世界::new(空間索引),
        接触履歴の保持::from見込みの接触点の数(8),
        接触の解法ソルバー::new(予測器, 速度段階),
    );
    let Ok(半分) = 直方体の軸ごとの半分の長さ::try_new([メートル::new(0.5); 3]) else {
        panic!();
    };
    let Ok(()) = 工程.try_剛体を登録する(id, &テスト配置(), 半分, mat) else {
        panic!();
    };
    (工程, 台帳, id)
}

// 材質1つに摩擦0.5と反発0の表面物性を与えた混合則。工程の組み立てから分けているのは、こちらが材質と物性を決める工程だからである。
fn 試験の材質の混合則を組む(材質: 材質の識別子) -> 混合則 {
    let mut 組み立て = 混合則の組み立て::new();
    let Ok(摩擦) = 摩擦係数::try_new(0.5) else {
        panic!("試験の摩擦係数を作れない");
    };
    let Ok(物性) = 表面物性::try_new(摩擦, 摩擦, 反発係数::零()) else {
        panic!("試験の表面物性を作れない");
    };
    let Ok(()) = 組み立て.try_表面物性を登録する(材質, 物性) else {
        panic!("試験の表面物性を登録できない");
    };
    let Ok(混合則) = 組み立て.try_組み立てる() else {
        panic!("試験の混合則を組み立てられない");
    };
    混合則
}

// 質量2キログラム・一辺1メートルの動的な箱を原点へ1体置く。工程の組み立てから分けているのは、こちらが世界に物を置く工程だからである。
fn 一辺1メートルの箱を台帳へ登録する(台帳: &mut 剛体の台帳) -> 剛体の識別子 {
    let Ok(質量) = キログラム::try_new(2.0) else {
        panic!("試験の質量を作れない");
    };
    let 一辺 = メートル::new(1.0);
    let Ok(特性) = 質量特性::try_一様な箱(質量, 一辺, 一辺, 一辺) else {
        panic!("試験の質量特性を作れない");
    };
    let Ok(id) = 台帳.try_登録する(テスト配置(), 特性, 運動Kind::動的で始める(運動状態::静止())) else {
        panic!("試験の箱を台帳へ登録できない");
    };
    id
}
