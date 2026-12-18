//! @purpose @explain 位置の不変装飾の検査が共有する、合成した語の列の組み立てと読み取り。

use crate::シェーダーの組::位置の不変装飾::{命令コード_装飾指定, 組み込み変数種別_位置, 装飾種別_組み込み変数};

pub(crate) const マジックナンバー: u32 = 0x0723_0203;

/// @explain 位置の組み込み出力を1つ宣言しただけの語の並び。ヘッダ5語の後ろにOpDecorateが1本並ぶ。
pub(crate) fn 位置の宣言だけを持つ語の並び() -> Vec<u32> {
    vec![マジックナンバー, 0x0001_0500, 0, 10, 0, (4 << 16) | u32::from(命令コード_装飾指定), 7, 装飾種別_組み込み変数, 組み込み変数種別_位置]
}

pub(crate) fn バイト列へ(語一覧: &[u32]) -> Vec<u8> {
    語一覧.iter().flat_map(|語| 語.to_le_bytes()).collect()
}

pub(crate) fn 語へ(バイト列: &[u8]) -> Vec<u32> {
    バイト列.chunks_exact(4).map(|塊| u32::from_le_bytes([塊[0], 塊[1], 塊[2], 塊[3]])).collect()
}
