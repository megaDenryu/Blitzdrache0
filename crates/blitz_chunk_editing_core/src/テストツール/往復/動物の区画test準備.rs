//! @purpose @explain 動物の区画の回帰テストが共有する準備。テストが壊した値を1つずつ差し替えられる、動物1匹の区画の内容と、それを並べた区画を動物のいないファイルの後ろへ足して読む関数。
//! バイト列は、保存の形の正本(「区画の内容」の動物の区画)のバイト列を、エディターの書き出しの実装を使わずにテストの中で組む。書き出しと読み取りが同じ誤りを持ってもテストが通らないためである。
#![allow(clippy::unwrap_used)]

use blitz_editor_core::{保存できるファイル, 保存の内容};
use blitz_math::メートル;

use crate::{チャンクあたりの格子解像度, 一軸あたりのチャンク数, 世界のファイル, 世界のファイルのreadError, 世界の区画割り};

// @explain 1辺100メートル・2×2のチャンク・格子解像度64の、平らな世界のファイル。世界の水平の範囲は東も南も0から200メートルである。
pub(super) fn 平らなファイル() -> 世界のファイル {
    let 区画割り = 世界の区画割り::try_new(メートル::new(100.0), 一軸あたりのチャンク数::try_new(2).unwrap(), チャンクあたりの格子解像度::try_new(64).unwrap()).unwrap();
    世界のファイル::平らな世界のファイルを作る(区画割り)
}

// @explain 動物1匹の区画の内容とは、テストが組む動物1匹の識別子・定義・位置・回転・倍率・名前の組のことである。既定はキツネ1匹(fox_1・東10・南20・回転なし・大きさ1・「キツネ 1」)である。
#[derive(Debug, Clone)]
pub(super) struct 動物1匹の区画の内容 {
    識別子: &'static str,
    定義: &'static str,
    位置: [f64; 3],
    回転: [f32; 4],
    倍率: [f32; 3],
    名前: &'static str,
}

impl Default for 動物1匹の区画の内容 {
    fn default() -> Self {
        Self {
            識別子: "fox_1",
            定義: "fox",
            位置: [10.0, 0.0, 20.0],
            回転: [0.0, 0.0, 0.0, 1.0],
            倍率: [1.0, 1.0, 1.0],
            名前: "キツネ 1",
        }
    }
}

impl 動物1匹の区画の内容 {
    pub(super) fn with識別子(self, 識別子: &'static str) -> Self {
        Self { 識別子, ..self }
    }

    pub(super) fn with定義(self, 定義: &'static str) -> Self {
        Self { 定義, ..self }
    }

    pub(super) fn with位置(self, 位置: [f64; 3]) -> Self {
        Self { 位置, ..self }
    }

    pub(super) fn with回転(self, 回転: [f32; 4]) -> Self {
        Self { 回転, ..self }
    }

    pub(super) fn with倍率(self, 倍率: [f32; 3]) -> Self {
        Self { 倍率, ..self }
    }

    pub(super) fn with名前(self, 名前: &'static str) -> Self {
        Self { 名前, ..self }
    }

    // @explain 保存の形の順序(識別子・定義・位置の x・y・z・回転の x・y・z・w・倍率の x・y・z・名前)のバイト列にする。
    fn toバイト列(&self) -> Vec<u8> {
        let mut バイト列 = Vec::new();
        let 文字列を足す = |文字列: &str, バイト列: &mut Vec<u8>| {
            バイト列.extend(u16::try_from(文字列.len()).unwrap().to_le_bytes());
            バイト列.extend(文字列.as_bytes());
        };
        文字列を足す(self.識別子, &mut バイト列);
        文字列を足す(self.定義, &mut バイト列);
        self.位置.iter().for_each(|成分| バイト列.extend(成分.to_le_bytes()));
        self.回転.iter().chain(&self.倍率).for_each(|値| バイト列.extend(値.to_le_bytes()));
        文字列を足す(self.名前, &mut バイト列);
        バイト列
    }
}

// @explain 動物listを、件数(u32)の後に並べた動物の区画の内容にする。
pub(super) fn 動物の区画の内容を作る(動物list: &[動物1匹の区画の内容]) -> Vec<u8> {
    let mut 内容 = u32::try_from(動物list.len()).unwrap().to_le_bytes().to_vec();
    動物list.iter().for_each(|動物| 内容.extend(動物.toバイト列()));
    内容
}

// @explain 動物の区画(種類8・内容のバージョン(0, 1))を、内容listの数だけ、動物のいないファイルの保存の内容の後ろへ足したバイト列を読む。
pub(super) fn 動物の区画を足して読む(内容list: &[&[u8]]) -> Result<世界のファイル, 世界のファイルのreadError> {
    let mut バイト列 = 平らなファイル().to保存の内容().バイト列().to_vec();
    for 内容 in 内容list {
        バイト列.extend(8_u16.to_le_bytes());
        バイト列.extend(1_u16.to_le_bytes());
        バイト列.extend(u32::try_from(内容.len()).unwrap().to_le_bytes());
        バイト列.extend(*内容);
    }
    世界のファイル::try_from保存の内容(&保存の内容::new(バイト列))
}
