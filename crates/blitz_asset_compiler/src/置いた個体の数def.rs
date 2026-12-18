//! @purpose 置いた個体の数: 焼く工程が実際に群へ置いた個体の数。実行時カタログの容量メタデータが数える個体数とは
//! 別の地点で数えた値である。
//!
//! 別の地点で数えるのは、カタログの個体数がシーンへ載った描画対象だけを数えるためである。配置は作られたのに
//! 群の描画対象がシーンへ載らなかった欠陥は、載った側だけを数えているかぎり2つの数が同じ1つの計算から出るため、
//! 突き合わせても捕まらない。配置列がインスタンス群になる直前で数えることで、載せ漏れが2つの数の食い違いとして現れる。

#[path = "置いた個体の数def/種類ごとの置いた個体の数def.rs"]
mod 種類ごとの置いた個体の数def;

pub use 種類ごとの置いた個体の数def::{散らした種類の名前, 種類ごとの置いた個体の数};

use crate::error::アセットのコンパイルError;

/// @explain 置いた個体の数。既定の値は1体も置かなかったことであり、群を1つも作らない工程がこの値を返す。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(transparent)]
pub struct 置いた個体の数(u64);

impl 置いた個体の数 {
    pub(crate) fn try_from配置列の長さ(長さ: usize) -> Result<Self, アセットのコンパイルError> {
        let 数 = u64::try_from(長さ).map_err(|_| blitz_engine::アセットの実行時形式の読み書きError::バイト列(blitz_engine::バイト列の読み書きError::長さ表現不能))?;
        Ok(Self(数))
    }

    pub fn try_足す(self, 他: Self) -> Result<Self, アセットのコンパイルError> {
        let 合計 = self.0.checked_add(他.0).ok_or(blitz_engine::アセットの実行時形式の読み書きError::バイト列(blitz_engine::バイト列の読み書きError::長さ表現不能))?;
        Ok(Self(合計))
    }

    pub fn 値(self) -> u64 {
        self.0
    }
}
