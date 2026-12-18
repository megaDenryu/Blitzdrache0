//! @explain 布素材のテストが共有する材料: 一辺2(粒子4)の粒子バイト列、距離拘束と目標拘束と目標位置と曲げ拘束の1件のバイト列、材料の組み立て。

use blitz_math::秒;

use crate::布素材def::*;

pub(super) fn 拘束(始点: u32, 終点: u32, 静止長: f32, コンプライアンス: f32) -> Vec<u8> {
    let mut バイト列 = Vec::with_capacity(16);
    バイト列.extend_from_slice(&始点.to_le_bytes());
    バイト列.extend_from_slice(&終点.to_le_bytes());
    バイト列.extend_from_slice(&静止長.to_le_bytes());
    バイト列.extend_from_slice(&コンプライアンス.to_le_bytes());
    バイト列
}

pub(super) fn 目標拘束(粒子添字: u32, コンプライアンス: f32) -> Vec<u8> {
    let mut バイト列 = Vec::with_capacity(8);
    バイト列.extend_from_slice(&粒子添字.to_le_bytes());
    バイト列.extend_from_slice(&コンプライアンス.to_le_bytes());
    バイト列
}

pub(super) fn 目標位置(位置: [f32; 3], 有効: f32) -> Vec<u8> {
    let mut バイト列 = Vec::with_capacity(16);
    for 成分 in 位置 {
        バイト列.extend_from_slice(&成分.to_le_bytes());
    }
    バイト列.extend_from_slice(&有効.to_le_bytes());
    バイト列
}

pub(super) fn 曲げ拘束(点list: [u32; 4], 静止角: f32, コンプライアンス: f32) -> Vec<u8> {
    let mut バイト列 = Vec::with_capacity(24);
    for 点 in 点list {
        バイト列.extend_from_slice(&点.to_le_bytes());
    }
    バイト列.extend_from_slice(&静止角.to_le_bytes());
    バイト列.extend_from_slice(&コンプライアンス.to_le_bytes());
    バイト列
}

pub(super) fn 区間(開始: u32, 本数: u32) -> 布の彩色の区間 {
    布の彩色の区間::new(開始, 本数)
}

pub(super) fn 更新対応(目標拘束: u32, スキン頂点: u32) -> 目標の更新対応 {
    目標の更新対応::new(布の目標拘束添字::new(目標拘束), スキン頂点添字::new(スキン頂点))
}

// @explain 4粒子の粒子バイト列。位置は原点、逆質量は与えた値、速度は0である。
pub(super) fn 粒子バイト列(逆質量: f32) -> Vec<u8> {
    let mut バイト列 = Vec::with_capacity(4 * 32);
    for _ in 0..4 {
        for 値 in [0.0f32, 0.0, 0.0, 逆質量, 0.0, 0.0, 0.0, 0.0] {
            バイト列.extend_from_slice(&値.to_le_bytes());
        }
    }
    バイト列
}

// @explain @purpose 部品ごとの組を受けて一辺2(粒子4)の材料を作る。組と乗数だけが食い違う不正な材料も、この関数へ違う値を渡して作る。
pub(super) fn 材料を組む(
    粒子バイト列: Vec<u8>, 距離拘束: 布素材の距離拘束の材料, 目標拘束: 布素材の目標拘束の材料, 曲げ拘束: 布素材の曲げ拘束の材料, ラグランジュ乗数の初期バイト列: Vec<u8>
) -> 布素材の材料 {
    let 刻み幅 = match 布の刻み幅::try_new(秒::new(1.0 / 60.0)) {
        Ok(刻み幅) => 刻み幅,
        Err(エラー) => panic!("検査の刻み幅が作れない: {エラー}"),
    };
    布素材の材料::from部品の材料と乗数とインデックスlistと定数(
        布素材の粒子の材料::from粒子バイト列と一辺粒子数(粒子バイト列, 2),
        距離拘束,
        目標拘束,
        曲げ拘束,
        ラグランジュ乗数の初期バイト列,
        Vec::new(),
        布定数 {
            重力: [0.0, -9.8, 0.0],
            粒子間隔: 0.05,
            グリッド原点: [0.0; 3],
            速度減衰: 0.99,
            自己衝突: 布の自己衝突::無効,
            刻み幅,
        },
    )
}

// @explain 曲げ拘束を持たない組。
pub(super) fn 曲げ拘束なし() -> 布素材の曲げ拘束の材料 {
    布素材の曲げ拘束の材料::from曲げ拘束の引数バイト列と曲げの色の区間list(Vec::new(), Vec::new())
}

// @explain 目標拘束の引数と目標位置の組。更新対応は持たない。
pub(super) fn 目標拘束の組(目標拘束list: &[Vec<u8>], 目標位置list: &[Vec<u8>]) -> 布素材の目標拘束の材料 {
    布素材の目標拘束の材料::default().with目標拘束の引数バイト列(目標拘束list.concat()).with目標位置の初期バイト列(目標位置list.concat())
}

// @explain @contract 一辺2(粒子4)の材料。拘束は与えたバイト列をそのまま並べ、乗数は距離と目標の本数ぶんの零である。
pub(super) fn 目標拘束つきの材料(拘束list: &[Vec<u8>], 色の区間list: Vec<布の彩色の区間>, 目標拘束list: &[Vec<u8>], 目標位置list: &[Vec<u8>]) -> 布素材の材料 {
    材料を組む(
        粒子バイト列(1.0),
        布素材の距離拘束の材料::from拘束の引数バイト列と色の区間list(拘束list.concat(), 色の区間list),
        目標拘束の組(目標拘束list, 目標位置list),
        曲げ拘束なし(),
        vec![0u8; (拘束list.len() + 目標拘束list.len()) * 4],
    )
}

// @explain 目標拘束を持たない材料。
pub(super) fn 材料(拘束list: &[Vec<u8>], 色の区間list: Vec<布の彩色の区間>) -> 布素材の材料 {
    目標拘束つきの材料(拘束list, 色の区間list, &[], &[])
}

pub(super) fn 曲げ拘束つきの材料(曲げlist: &[Vec<u8>], 曲げの色の区間list: Vec<布の彩色の区間>) -> 布素材の材料 {
    材料を組む(
        粒子バイト列(1.0),
        布素材の距離拘束の材料::from拘束の引数バイト列と色の区間list(拘束(0, 1, 0.05, 0.0), vec![区間(0, 1)]),
        布素材の目標拘束の材料::default(),
        布素材の曲げ拘束の材料::from曲げ拘束の引数バイト列と曲げの色の区間list(曲げlist.concat(), 曲げの色の区間list),
        vec![0; (1 + 曲げlist.len()) * 4],
    )
}

pub(super) fn 更新対応付きの材料(対応list: &[(u32, u32)]) -> 布素材の材料 {
    let 更新対応list = 対応list.iter().map(|&(目標, スキン)| 更新対応(目標, スキン)).collect();
    材料を組む(
        粒子バイト列(1.0),
        布素材の距離拘束の材料::from拘束の引数バイト列と色の区間list(拘束(0, 1, 0.05, 0.0), vec![区間(0, 1)]),
        目標拘束の組(&[目標拘束(2, 0.0), 目標拘束(3, 0.0)], &[目標位置([0.0; 3], 1.0), 目標位置([0.0; 3], 1.0)]).with目標の更新対応list(更新対応list),
        曲げ拘束なし(),
        vec![0u8; 3 * 4],
    )
}
