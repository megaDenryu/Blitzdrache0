//! 布シミュレーションのGPU境界型(判断52・54)。blitz_simが生成したバイト列・一覧を検証付きで
//! 保持する。バイト列のレイアウトはshaders/cloth_step.slang冒頭のバインディング表と一致する
//! (粒子32バイト・拘束の引数16バイト/拘束・ラグランジュ乗数4バイト/拘束・目標拘束の引数8バイト/拘束・目標位置16バイト/拘束・曲げ拘束の引数24バイト/拘束)。
//! 色の区間の検証は`coloring`、距離拘束の内容の検証は`constraint_check`、目標拘束の内容の検証は`target_check`、曲げ拘束の内容の検証は`bending_check`、粒子の逆質量の検証は`particle_check`、
//! 長さと添字の検証は`length_check`、拒む入力は`error`、GPUから写した粒子と乗数の器は`readback`、刻み幅の型は`time_step_width`、
//! 布の空間定数と自己衝突の別は`constants`、目標の更新対応とその2つの添字の型は`target_update_pair`・`target_index`・`skin_vertex_index`、
//! 生成の口が受け取る検証前の材料は`material_input`が持つ。

#[path = "布素材def/coloring.rs"]
mod coloring;
#[path = "布素材def/constants.rs"]
mod constants;
#[path = "布素材def/error.rs"]
mod error;
#[path = "布素材def/readback.rs"]
mod readback;
#[path = "布素材def/スキン頂点添字def.rs"]
mod スキン頂点添字def;
#[path = "布素材def/布の刻み幅def.rs"]
mod 布の刻み幅def;
#[path = "布素材def/布の目標拘束添字def.rs"]
mod 布の目標拘束添字def;
#[cfg(test)]
#[path = "布素材def/布素材tests.rs"]
mod 布素材tests;
#[cfg(test)]
#[path = "布素材def/布素材test準備.rs"]
mod 布素材test準備;
#[path = "布素材def/布素材の材料def.rs"]
mod 布素材の材料def;
#[path = "布素材def/拘束の確認.rs"]
mod 拘束の確認;
#[cfg(test)]
#[path = "布素材def/曲げ拘束tests.rs"]
mod 曲げ拘束tests;
#[path = "布素材def/曲げ拘束の確認.rs"]
mod 曲げ拘束の確認;
#[path = "布素材def/目標の更新対応def.rs"]
mod 目標の更新対応def;
#[cfg(test)]
#[path = "布素材def/目標の更新対応tests.rs"]
mod 目標の更新対応tests;
#[cfg(test)]
#[path = "布素材def/目標拘束tests.rs"]
mod 目標拘束tests;
#[path = "布素材def/目標拘束の確認.rs"]
mod 目標拘束の確認;
#[path = "布素材def/逆質量の確認.rs"]
mod 逆質量の確認;
#[path = "布素材def/長さと添字の確認.rs"]
mod 長さと添字の確認;

pub use coloring::{布の彩色の区間, 布の彩色の色数上限};
pub use constants::{布の自己衝突, 布定数};
pub use error::布素材の生成Error;
pub use readback::布の読み戻し;
pub use スキン頂点添字def::スキン頂点添字;
pub use 布の刻み幅def::布の刻み幅;
pub use 布の目標拘束添字def::布の目標拘束添字;
pub use 布素材の材料def::布素材の材料;
pub use 曲げ拘束の確認::布の曲げの彩色の色数上限;
pub use 目標の更新対応def::目標の更新対応;

use 長さと添字の確認::{check添字, check長さ};

/// 布の拘束の1刻みの反復回数。GPUは色ごとの計算の発行と目標拘束の計算の発行をこの回数繰り返し、CPUの参照計算は同じ拘束の並びをこの回数回す。
pub const 布の拘束の反復回数: u32 = 4;

/// 布1枚ぶんのGPU入力。生成が距離拘束と目標拘束と曲げ拘束の内容(端点の範囲・端点が互いに別の粒子・同じ色で端点を共有しない・定義域)と
/// 粒子の逆質量が正であることと、目標の更新対応の目標拘束添字が範囲内で一意であることまで検証する。
/// 目標の更新対応のスキン頂点添字の検証は、スキン済み頂点数を知るレンダラー生成時に行う。
#[derive(Debug, Clone)]
pub struct 布素材 {
    pub(crate) 粒子バイト列: Vec<u8>,
    pub(crate) 拘束の引数バイト列: Vec<u8>,
    pub(crate) ラグランジュ乗数の初期バイト列: Vec<u8>,
    pub(crate) 色の区間一覧: Vec<布の彩色の区間>,
    pub(crate) 目標拘束の引数バイト列: Vec<u8>,
    pub(crate) 目標位置の初期バイト列: Vec<u8>,
    pub(crate) 目標の更新対応一覧: Vec<目標の更新対応>,
    pub(crate) 曲げ拘束の引数バイト列: Vec<u8>,
    pub(crate) 曲げの色の区間一覧: Vec<布の彩色の区間>,
    pub(crate) インデックス一覧: Vec<u32>,
    pub(crate) 粒子数: u32,
    pub(crate) 拘束の数: u32,
    pub(crate) 目標拘束の数: u32,
    pub(crate) 曲げ拘束の数: u32,
    pub(crate) 一辺粒子数: u32,
    pub(crate) 定数: 布定数,
}

impl 布素材 {
    pub fn try_new(材料: 布素材の材料) -> Result<Self, 布素材の生成Error> {
        if 材料.一辺粒子数 < 2 {
            return Err(布素材の生成Error::一辺粒子数不足(材料.一辺粒子数));
        }
        let 粒子数 = 材料.一辺粒子数 * 材料.一辺粒子数;
        let 粒子数usize = usize::try_from(粒子数).unwrap_or_else(|_| panic!("粒子数がusizeに収まらない"));
        check長さ("粒子バイト列", 材料.粒子バイト列.len(), 粒子数usize * 逆質量の確認::粒子1件のバイト数)?;
        逆質量の確認::check逆質量(&材料.粒子バイト列)?;
        let 拘束の数 = coloring::try_拘束の数を読む(&材料.拘束の引数バイト列)?;
        let 目標拘束の数 = 目標拘束の確認::check目標拘束の内容(&材料.目標拘束の引数バイト列, &材料.目標位置の初期バイト列, 粒子数)?;
        let 曲げ拘束の数 = 曲げ拘束の確認::check曲げ拘束の内容(&材料.曲げ拘束の引数バイト列, 粒子数, &材料.曲げの色の区間一覧)?;
        check長さ(
            "ラグランジュ乗数の初期バイト列",
            材料.ラグランジュ乗数の初期バイト列.len(),
            (拘束の数.配列の長さ() + 目標拘束の数.配列の長さ() + 曲げ拘束の数.配列の長さ()) * 4,
        )?;
        coloring::check色の区間(&材料.色の区間一覧, 拘束の数)?;
        拘束の確認::check拘束の内容(&材料.拘束の引数バイト列, 粒子数, &材料.色の区間一覧)?;
        for &添字 in &材料.インデックス一覧 {
            check添字("インデックス一覧", 添字, 粒子数)?;
        }
        目標拘束の確認::check更新対応(&材料.目標の更新対応一覧, 目標拘束の数)?;
        Ok(Self {
            粒子バイト列: 材料.粒子バイト列,
            拘束の引数バイト列: 材料.拘束の引数バイト列,
            ラグランジュ乗数の初期バイト列: 材料.ラグランジュ乗数の初期バイト列,
            色の区間一覧: 材料.色の区間一覧,
            目標拘束の引数バイト列: 材料.目標拘束の引数バイト列,
            目標位置の初期バイト列: 材料.目標位置の初期バイト列,
            目標の更新対応一覧: 材料.目標の更新対応一覧,
            曲げ拘束の引数バイト列: 材料.曲げ拘束の引数バイト列,
            曲げの色の区間一覧: 材料.曲げの色の区間一覧,
            インデックス一覧: 材料.インデックス一覧,
            粒子数,
            拘束の数: 拘束の数.値(),
            目標拘束の数: 目標拘束の数.値(),
            曲げ拘束の数: 曲げ拘束の数.値(),
            一辺粒子数: 材料.一辺粒子数,
            定数: 材料.定数,
        })
    }
}
