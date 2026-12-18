//! @explain @purpose @see テクスチャ格納形式: 実行時形式がテクスチャの画素をどの符号化で運ぶかの宣言のCPU正本と、
//! 縮小段1段の格納バイト数を求める算術。焼く側と読む側の両方がこの1つの算術で段のバイト長を検査するため、
//! 形式の選択肢と算術を同じ場所に置く。Vulkanの画像形式への写像はblitz_render側が持ち、ここには現れない。
//! 参照: `_doc/設計/テクスチャのブロック圧縮と縮小段生成.md`

use super::テクスチャ格納バイト数の計算error::テクスチャ格納バイト数の計算Error;
use super::ブロック格子def::ブロック格子;
use super::縮小段の寸法def::縮小段の寸法;

pub const RGBA8の1画素のバイト数: u64 = 4;

/// @external BC1の1ブロックはRGB565の端点2つ(4バイト)と16画素の2ビットの索引(4バイト)である。
pub const BC1の1ブロックのバイト数: u64 = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum テクスチャ格納形式 {
    RGBA8,
    BC1,
}

impl テクスチャ格納形式 {
    pub fn try_calc縮小段の格納バイト数(self, 段の寸法: 縮小段の寸法) -> Result<u64, テクスチャ格納バイト数の計算Error> {
        let 個数 = match self {
            Self::RGBA8 => u64::from(段の寸法.幅を返す()) * u64::from(段の寸法.高さを返す()),
            Self::BC1 => ブロック格子::new(段の寸法).総ブロック数を返す(),
        };
        個数.checked_mul(self.数える単位1つのバイト数を返す()).ok_or(テクスチャ格納バイト数の計算Error::格納バイト数が64ビットで表せない {
            幅: 段の寸法.幅を返す(),
            高さ: 段の寸法.高さを返す(),
        })
    }

    /// @explain バイト数を数える単位はRGBA8が1画素、BC1が1ブロックである。
    fn 数える単位1つのバイト数を返す(self) -> u64 {
        match self {
            Self::RGBA8 => RGBA8の1画素のバイト数,
            Self::BC1 => BC1の1ブロックのバイト数,
        }
    }
}
