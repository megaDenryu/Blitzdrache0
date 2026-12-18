//! @explain @coupled @see 拘束グラフのGPU表現(判断9): 数学の型と分離した明示の符号化でバイト列を作る。
//! 静的な引数(点の初期状態・拘束の引数・隣接表)と、毎刻み書き換える状態のうちラグランジュ乗数の初期値をここが符号化する。
//! 前の位置と方式ごとの作業域はGPU側が零から確保するためバイト列を持たない。
//! 点は16バイト(位置xyz + 逆質量)、拘束は16バイト(a添字 + b添字 + 静止長 + コンプライアンス)、ラグランジュ乗数は拘束ごとに4バイト
//! (静的な引数と同じバッファへ詰めない)、隣接表は区間の開始が4バイト×(点の数 + 1)、項目が4バイト×(拘束の数の2倍)である。
//! blitz_renderのslang(バインディング表は`shaders/xpbd_step.slang`と`shaders/cloth_step.slang`の冒頭)がこの並び順で読む。
//! 目標拘束のバッチの表現は`target`、曲げ拘束の表現は`bending`が持ち、ここから同じ名前で公開する。

#[path = "xpbd/bending.rs"]
mod bending;
#[path = "xpbd/target.rs"]
mod target;

pub use bending::曲げ拘束1件のバイト数;
pub use target::{目標位置1件のバイト数, 目標拘束1件のバイト数};

use crate::拘束グラフ::{拘束グラフ, 点ごとの拘束の隣接表};

pub const 点1件のバイト数: usize = 16;
pub const 拘束1件のバイト数: usize = 16;
pub const ラグランジュ乗数1件のバイト数: usize = 4;

impl 拘束グラフ {
    pub fn to点の状態バイト列(&self) -> Vec<u8> {
        let mut バイト列 = Vec::with_capacity(self.点の数() * 点1件のバイト数);
        for 点 in self.点一覧() {
            for 成分 in [点.位置.x(), 点.位置.y(), 点.位置.z()] {
                バイト列.extend_from_slice(&成分.値().to_le_bytes());
            }
            バイト列.extend_from_slice(&点.逆質量.値().to_le_bytes());
        }
        バイト列
    }

    pub fn to拘束の引数バイト列(&self) -> Vec<u8> {
        let mut バイト列 = Vec::with_capacity(self.拘束の数() * 拘束1件のバイト数);
        for 拘束 in self.拘束一覧() {
            バイト列.extend_from_slice(&拘束.第1の点.値().to_le_bytes());
            バイト列.extend_from_slice(&拘束.第2の点.値().to_le_bytes());
            バイト列.extend_from_slice(&拘束.引数.静止長.値().値().to_le_bytes());
            バイト列.extend_from_slice(&拘束.引数.コンプライアンス.値().to_le_bytes());
        }
        バイト列
    }
}

/// @contract 拘束ごとのラグランジュ乗数の初期値。物理刻みの開始時にGPUが零へ戻すため、初期値も零である(判断5)。
/// 布は距離拘束の数と目標拘束の数と曲げ拘束の数の合計を渡し、目標拘束の乗数を距離拘束の後ろへ、曲げ拘束の乗数をさらにその後ろへ続けて置く。
pub fn toラグランジュ乗数の初期バイト列(拘束の数: usize) -> Vec<u8> {
    vec![0u8; 拘束の数 * ラグランジュ乗数1件のバイト数]
}

impl 点ごとの拘束の隣接表 {
    /// @contract 隣接表の区間の開始の並び順。長さは点の数 + 1である。
    pub fn to隣接の区間バイト列(&self) -> Vec<u8> {
        to語一覧のバイト列(self.区間の開始一覧().iter().copied())
    }

    /// @contract 隣接表の項目の並び順。1語が拘束添字の2倍に側を足した値である(`隣接の項目::一語へ符号化する`)。
    pub fn to隣接の項目バイト列(&self) -> Vec<u8> {
        to語一覧のバイト列(self.項目一覧().iter().map(|項目| 項目.一語へ符号化する()))
    }
}

fn to語一覧のバイト列(語一覧: impl Iterator<Item = u32>) -> Vec<u8> {
    let mut バイト列 = Vec::new();
    for 語 in 語一覧 {
        バイト列.extend_from_slice(&語.to_le_bytes());
    }
    バイト列
}
