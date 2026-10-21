//! 接触拘束の生成と非貫通のテストが共有する材料。担当するのは、位置と直方体と質量特性の組み立てと、
//! 単一の材質だけを登録した混合則と、既知の配置を持つ参加者を組むことである。
//! 接触点集合そのものを組む材料は `接触点集合test準備` が持つ。
//! 参照: `_doc/設計/剛体の状態と接触.md`「判断11: 接触拘束は接触点集合から細分ごとに生成する一時のバッチであり、参加者の組ごとに別のバッチを持ち、座標系の写しは剛体の側が行う」

#![cfg(test)]
#![allow(clippy::unwrap_used)]

use blitz_collision::shape::{任意姿勢の直方体, 直方体の軸ごとの半分の長さ};
use blitz_math::{キログラム, キログラム平方メートル, クォータニオン, メートル, ローカル, ワールド, 位置, 変位, 秒};

use super::反発係数def::反発係数;
use super::形の最小の厚みdef::形の最小の厚み;
use super::接触に参加する剛体def::接触に参加する剛体;
use super::摩擦係数def::摩擦係数;
use super::材質の識別子def::材質の識別子;
use super::混合則def::混合則;
use super::混合則の組み立てdef::混合則の組み立て;
use super::衝突の問い合わせの基準原点def::衝突の問い合わせの基準原点;
use super::表面物性def::表面物性;
use super::静的世界の接触相手def::静的世界の接触相手;
use super::静的世界の接触相手の識別子def::静的世界の接触相手の識別子;
use crate::xpbd::刻み幅;
use crate::剛体のxpbd::姿勢自由度の参加者;
use crate::剛体の状態と作用::{主慣性, 主慣性と主軸, 剛体の台帳, 剛体の識別子, 姿勢, 質量特性, 運動Kind, 運動状態, 配置};

pub(super) const テストの材質: u32 = 0;

pub(crate) fn 世界の位置を作る(x: f32, y: f32, z: f32) -> 位置<ワールド> {
    位置::new(メートル::new(x), メートル::new(y), メートル::new(z))
}

pub(super) fn 形の位置を作る(x: f32, y: f32, z: f32) -> 位置<ローカル> {
    位置::new(メートル::new(x), メートル::new(y), メートル::new(z))
}

pub(super) fn 局所の変位を作る(x: f32, y: f32, z: f32) -> 変位<ローカル> {
    変位::from成分(メートル::new(x), メートル::new(y), メートル::new(z))
}

pub(super) fn 直方体を作る(中心: 位置<ローカル>, 姿勢: 姿勢, 半分の長さ: f32) -> 任意姿勢の直方体 {
    let 半分 = 直方体の軸ごとの半分の長さ::try_new([メートル::new(半分の長さ); 3]).unwrap();
    let [x, y, z, w] = 姿勢.境界用xyzw配列();
    任意姿勢の直方体::try_new(中心, クォータニオン::try_new(x, y, z, w).unwrap(), 半分).unwrap()
}

pub(crate) fn 単一の材質の混合則() -> 混合則 {
    let mut 組み立て = 混合則の組み立て::new();
    let 物性 = 表面物性::try_new(摩擦係数::try_new(0.5).unwrap(), 摩擦係数::try_new(0.4).unwrap(), 反発係数::try_new(0.2).unwrap()).unwrap();
    組み立て.try_表面物性を登録する(材質の識別子::new(テストの材質), 物性).unwrap();
    組み立て.try_組み立てる().unwrap()
}

impl 質量特性 {
    pub(super) fn from質量と等方の主慣性(質量: f32, 主慣性の値: f32) -> Self {
        let 成分 = キログラム平方メートル::new(主慣性の値);
        let 主慣性と主軸 = 主慣性と主軸::try_new(主慣性::try_new(成分, 成分, 成分).unwrap_or_else(|エラー| panic!("テストの主慣性の成分は有限である: {エラー}")), クォータニオン::軸が一致する回転()).unwrap();
        Self::try_new(キログラム::try_new(質量).unwrap(), 変位::零(), 主慣性と主軸).unwrap()
    }
}

pub(crate) fn 台帳へ登録する(台帳: &mut 剛体の台帳, 配置: 配置) -> 剛体の識別子 {
    台帳.try_登録する(配置, 質量特性::from質量と等方の主慣性(1.0, 1.0), 運動Kind::動的で始める(運動状態::静止())).unwrap()
}

impl 接触に参加する剛体 {
    // テストの材料は形を世界座標そのもので組むため、基準原点は世界の原点である。
    pub(crate) fn fromテスト用の識別子と配置(識別子: 剛体の識別子, 配置: 配置) -> Self {
        Self::new(識別子, 配置, 材質の識別子::new(テストの材質), 形の最小の厚み::try_new(メートル::new(1.0)).unwrap(), 衝突の問い合わせの基準原点::世界の原点())
    }
}

impl 静的世界の接触相手 {
    pub(super) fn fromテスト用の番号(番号: u32) -> Self {
        Self::new(静的世界の接触相手の識別子::new(番号), 材質の識別子::new(テストの材質), 形の最小の厚み::try_new(メートル::new(1.0)).unwrap())
    }
}

impl 姿勢自由度の参加者 {
    pub(crate) fn fromテスト用の動的な配置(配置: 配置, 質量: f32, 主慣性の値: f32) -> Self {
        Self::動的(配置, &質量特性::from質量と等方の主慣性(質量, 主慣性の値))
    }
}

pub(crate) fn テストの刻み幅() -> 刻み幅 {
    刻み幅::try_new(秒::new(1.0 / 480.0)).unwrap()
}
