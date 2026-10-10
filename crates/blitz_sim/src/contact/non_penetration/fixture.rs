//! 非貫通の射影の試験が共有する材料。担当するのは、接触点の位置と柔らかさだけを差し替えられる基本の引数を作ることと、
//! 参加者を高さから組むことである。基本の引数は、下向きの接触法線・符号付き貫通量0・局所点は重心そのもの・硬い接触である。
//! 特徴の識別を積んだ箱の接触点集合から採るのは、衝突数学層がこの識別を外から組み立てさせないためである。
//! 参照: `_doc/設計/剛体の状態と接触.md`「判断12: 非貫通は法線方向の片側のXPBD位置拘束であり、貫通しているときだけ効く」

#![cfg(test)]
#![allow(clippy::unwrap_used)]

use blitz_math::{メートル, ワールド, 二段の位置, 変位, 方向};

use super::super::body_body_contact_parameters::剛体と剛体の接触拘束の引数;
use super::super::body_static_contact_parameters::剛体と静的世界の接触拘束の引数;
use super::super::contact_test_fixtures::{世界の位置を作る, 動的な参加者を作る, 単一の材質の混合則, 台帳へ登録する};
use super::super::feature_identity::接触の特徴の識別;
use super::super::minimum_thickness::形の最小の厚み;
use super::super::penetration_depth::符号付き貫通量;
use super::super::stacked_box_fixture::上下の箱の接触点集合;
use super::super::static_world_partner_id::静的世界の接触相手の識別子;
use super::coefficients::非貫通の解き方;
use crate::rigid_body::{剛体の台帳, 姿勢, 配置};
use crate::rigid_xpbd::姿勢自由度の参加者;
use crate::xpbd::コンプライアンス;

pub(in crate::contact) const 試験の形の最小の厚み: f32 = 1.0;

pub(in crate::contact) fn 下向きの接触法線() -> 方向<ワールド> {
    方向::try_new(0.0, -1.0, 0.0).unwrap()
}

pub(in crate::contact) fn 試験の特徴の識別() -> 接触の特徴の識別 {
    let 接触点集合 = 上下の箱の接触点集合(姿勢::恒等());
    let 接触点 = 接触点集合.接触解法の候補点を順に並べる().next().unwrap();
    (*接触点.特徴の識別()).into()
}

pub(in crate::contact) fn 解き方を作る(コンプライアンスの値: f32) -> 非貫通の解き方 {
    非貫通の解き方::new(コンプライアンス::try_new(コンプライアンスの値).unwrap(), 形の最小の厚み::try_new(メートル::new(試験の形の最小の厚み)).unwrap())
}

// 剛体第1と剛体第2の識別子を台帳から発行し、下向きの法線と硬い接触を持つ引数を作る。局所点と符号付き貫通量は呼び出し側が差し替える。
pub(in crate::contact) fn 剛体どうしの基本の引数() -> 剛体と剛体の接触拘束の引数 {
    let mut 台帳 = 剛体の台帳::空();
    let 上 = 台帳へ登録する(&mut 台帳, 高さの配置(0.0));
    let 下 = 台帳へ登録する(&mut 台帳, 高さの配置(-1.0));
    剛体と剛体の接触拘束の引数 {
        剛体第1: 上,
        剛体第2: 下,
        局所接触点第1: 変位::零(),
        局所接触点第2: 変位::零(),
        接触法線: 下向きの接触法線(),
        生成時の符号付き貫通量: 符号付き貫通量::検査済みの長さから組む(メートル::new(0.0)),
        特徴の識別: 試験の特徴の識別(),
        接触物性: 単一の材質の混合則()
            .try_calc接触物性(
                super::super::material_id::材質の識別子::new(super::super::contact_test_fixtures::試験の材質),
                super::super::material_id::材質の識別子::new(super::super::contact_test_fixtures::試験の材質),
            )
            .unwrap(),
        解き方: 解き方を作る(0.0),
    }
}

// 静的世界の側は原点に固定した接触点を持つ。剛体の側の局所点と符号付き貫通量は呼び出し側が差し替える。
pub(in crate::contact) fn 剛体と静的世界の基本の引数() -> 剛体と静的世界の接触拘束の引数 {
    let 基本 = 剛体どうしの基本の引数();
    剛体と静的世界の接触拘束の引数 {
        剛体: 基本.剛体第1,
        静的世界の接触相手: 静的世界の接触相手の識別子::new(0),
        剛体側の局所接触点: 変位::零(),
        静的世界側の接触点: 二段の位置::from位置(世界の位置を作る(0.0, 0.0, 0.0)),
        接触法線: 基本.接触法線,
        生成時の符号付き貫通量: 基本.生成時の符号付き貫通量,
        特徴の識別: 基本.特徴の識別,
        接触物性: 基本.接触物性,
        解き方: 基本.解き方,
    }
}

pub(in crate::contact) fn 高さの配置(高さ: f32) -> 配置 {
    配置::new(世界の位置を作る(0.0, 高さ, 0.0), 姿勢::恒等())
}

pub(in crate::contact) fn 高さの参加者(高さ: f32) -> 姿勢自由度の参加者 {
    姿勢と高さを持つ参加者(姿勢::恒等(), 高さ)
}

pub(in crate::contact) fn 姿勢と高さを持つ参加者(姿勢: 姿勢, 高さ: f32) -> 姿勢自由度の参加者 {
    動的な参加者を作る(配置::new(世界の位置を作る(0.0, 高さ, 0.0), 姿勢), 1.0, 1.0)
}

// z軸まわりに四分の一回転した姿勢。重心局所のx軸に置いた接触点の腕を、下向きの接触法線と平行な向きへ移す。
pub(in crate::contact) fn z軸まわりの四分の一回転の姿勢() -> 姿勢 {
    姿勢::try_new(0.0, 0.0, std::f32::consts::FRAC_1_SQRT_2, std::f32::consts::FRAC_1_SQRT_2).unwrap()
}

pub(in crate::contact) fn 動かせない参加者(高さ: f32) -> 姿勢自由度の参加者 {
    姿勢自由度の参加者::動かせない(高さの配置(高さ))
}
