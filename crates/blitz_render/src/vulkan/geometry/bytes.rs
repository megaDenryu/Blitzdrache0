//! 頂点・インデックス列をGPU境界のバイト列へ変換する。
//! ポインタ再解釈ではなく成分ごとの`to_le_bytes`で組み立て、構造体パディングの
//! 前提に依存しない。

use crate::vertex::頂点;

/// 頂点1つぶんのバイト長(位置12 + 法線12 + 接線16 + uv8)。
pub(crate) const 頂点バイト長: usize = 48;

pub(crate) fn to頂点のバイト列(頂点一覧: &[頂点]) -> Vec<u8> {
    let mut バイト列 = vec![0; 頂点一覧.len() * 頂点バイト長];
    頂点をバイト列へ並べる(&mut バイト列, 頂点一覧);
    バイト列
}

/// 書込先の先頭から頂点を順に並べる。毎フレーム頂点を書き換える経路が、写像したメモリへ中間のバイト列を作らずに書くために使う。
/// 前提: 書込先の長さは頂点の数と頂点バイト長の積である。
pub(crate) fn 頂点をバイト列へ並べる(書込先: &mut [u8], 頂点一覧: &[頂点]) {
    for (区画, 頂点) in 書込先.chunks_exact_mut(頂点バイト長).zip(頂点一覧) {
        let 成分一覧 = 頂点.位置.iter().chain(&頂点.法線).chain(&頂点.接線).chain(&頂点.uv);
        for (成分の区画, 成分) in 区画.chunks_exact_mut(size_of::<f32>()).zip(成分一覧) {
            成分の区画.copy_from_slice(&成分.to_le_bytes());
        }
    }
}

pub(crate) fn toインデックスのバイト列(インデックス一覧: &[u32]) -> Vec<u8> {
    let mut バイト列 = Vec::with_capacity(インデックス一覧.len() * 4);
    for &インデックス in インデックス一覧 {
        バイト列.extend_from_slice(&インデックス.to_le_bytes());
    }
    バイト列
}

#[cfg(test)]
#[path = "bytes/頂点の並びtests.rs"]
mod 頂点の並びtests;
