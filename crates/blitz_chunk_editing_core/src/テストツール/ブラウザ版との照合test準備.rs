//! @purpose @explain ブラウザ版(`editor_web/src/ツール/チャンク編集/編集モデル/`)の計算の結果を、同じ入力で Rust が返した結果と照合する回帰テストの準備。
//! 格子全体をテストへ書き写さず、結果のバイト列の FNV-1a(64ビット)の値で比べる。期待の値は、ブラウザ版の関数を node 22 で同じ入力に呼んで求めた値である。

use blitz_math::メートル;

use crate::地表材質::地表材質の重み;

// @explain バイト列の FNV-1a(64ビット)の値。
pub(super) fn calcバイト列の照合の値(バイト列: impl IntoIterator<Item = u8>) -> u64 {
    バイト列.into_iter().fold(0xcbf2_9ce4_8422_2325, |値, バイト| (値 ^ u64::from(バイト)).wrapping_mul(0x0000_0100_0000_01b3))
}

// @explain 高さlistを、ブラウザ版の Float32Array と同じく単精度のリトルエンディアンのバイト列にした照合の値。
pub(super) fn calc高さlistの照合の値(高さlist: &[メートル]) -> u64 {
    calcバイト列の照合の値(高さlist.iter().flat_map(|高さ| 高さ.値().to_le_bytes()))
}

// @explain 重みlistを、ブラウザ版の材質データと同じく格子点ごとに草・泥・岩・砂の4バイトにした照合の値。
pub(super) fn calc重みlistの照合の値(重み: &地表材質の重み) -> u64 {
    calcバイト列の照合の値(重み.重みlist().iter().flat_map(|重み| 重み.草と泥と岩と砂の順の4バイト()))
}
