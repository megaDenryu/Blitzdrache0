//! 布シミュレーションのGPU境界型(判断52・54)。blitz_simが生成したバイト列・一覧を検証付きで
//! 保持する。バイト列のレイアウトはshaders/cloth_step.slang冒頭のバインディング表と一致する
//! (粒子32バイト・拘束の引数16バイト/拘束・ラグランジュ乗数4バイト/拘束・目標拘束の引数8バイト/拘束・目標位置16バイト/拘束・曲げ拘束の引数24バイト/拘束)。
//! 色の区間の検証は`coloring`、距離拘束の内容の検証は`拘束の確認`、目標拘束の内容の検証は`目標拘束の確認`、曲げ拘束の内容の検証は`曲げ拘束の確認`、粒子の逆質量の検証は`逆質量の確認`、
//! 長さと添字の検証は`長さと添字の確認`、拒む入力は`error`、GPUから写した粒子と乗数の器は`readback`、刻み幅の型は`布の刻み幅def`、
//! 布の空間定数と自己衝突の別は`constants`、目標の更新対応とその2つの添字の型は`目標の更新対応def`・`布の目標拘束添字def`・`スキン頂点添字def`、
//! 生成の口が受け取る検証前の材料は`布素材の材料def`が持ち、その材料を検証して布素材を作る生成の口は`材料を検証して作る`が持つ。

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
#[path = "布素材def/材料を検証して作る.rs"]
mod 材料を検証して作る;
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
