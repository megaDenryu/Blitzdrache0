//! @explain @purpose @coupled @contract UI頂点・インデックス列をGPU境界のバイト列へ変換する。成分ごとの`to_le_bytes`で
//! 組み立て、構造体パディングの前提に依存しない(`vulkan::geometry::bytes`と同じ書き方)。
//! 使い回すUIメッシュを配置するバッファの中のデータの配置順(頂点を先頭から、インデックスをその直後から)もここで決める。並べる側と、インデックスの開始位置を読む側が、同じ数え方を使うためである。
//!
//! 注意: 頂点1つのバイト長は、パイプラインの頂点の幅(`pipeline/頂点入力.rs`)と同じく`UI頂点`の大きさから導く。成分を順に並べた長さ(位置2成分と画像上の座標2成分の各4バイトの実数と、色の4バイト)は、`repr(C)`の`UI頂点`に詰め物が無いため、この大きさと一致する。

use ash::vk;

use crate::ui頂点::UI頂点;
use crate::使い回すuiメッシュdef::使い回すUIメッシュ;

const 頂点1つのバイト長: usize = size_of::<UI頂点>();
const インデックス1つのバイト長: usize = size_of::<u32>();

pub(super) fn to頂点のバイト列(頂点一覧: &[UI頂点]) -> Vec<u8> {
    let mut バイト列 = Vec::with_capacity(calc頂点のバイト数(頂点一覧.len()));
    for 頂点 in 頂点一覧 {
        バイト列.extend_from_slice(&to頂点1つのバイト列(頂点));
    }
    バイト列
}

pub(super) fn toインデックスのバイト列(インデックス一覧: &[u32]) -> Vec<u8> {
    let mut バイト列 = Vec::with_capacity(インデックス一覧.len() * インデックス1つのバイト長);
    for &インデックス in インデックス一覧 {
        バイト列.extend_from_slice(&インデックス.to_le_bytes());
    }
    バイト列
}

/// @explain 頂点の数ぶんの頂点を並べたバイトの長さ。使い回すUIメッシュを配置したバッファでは、インデックスがこの位置から始まる。
pub(in crate::vulkan::ui) fn calc頂点のバイト数(頂点の数: usize) -> usize {
    頂点の数 * 頂点1つのバイト長
}

pub(in crate::vulkan::ui) fn calc頂点とインデックスのバイト数(メッシュ: &使い回すUIメッシュ) -> usize {
    calc頂点のバイト数(メッシュ.頂点一覧().len()) + メッシュ.インデックス一覧().len() * インデックス1つのバイト長
}

/// @explain バイト列の中の位置か長さを、Vulkanへ渡すバイト単位の値にする。ホストのメモリの上の長さであり、usizeが64ビット以下の環境では必ずu64に収まる。
pub(in crate::vulkan::ui) fn to_vulkanのバイト単位値(値: usize) -> vk::DeviceSize {
    vk::DeviceSize::try_from(値).unwrap_or_else(|_| panic!("UIメッシュのバイト単位の値{値}がu64に収まらない"))
}

/// @explain @contract 使い回すUIメッシュを配置するバッファの中身(頂点のバイト列の直後にインデックスのバイト列)を、書込先の先頭から並べる。
/// 前提: 書込先の長さは`calc頂点とインデックスのバイト数`である。違えば到達したらバグであり、スライスの範囲の外として止まる。
pub(in crate::vulkan::ui) fn 頂点とインデックスを書込先へ並べる(書込先: &mut [u8], メッシュ: &使い回すUIメッシュ) {
    let (頂点の書込先, インデックスの書込先) = 書込先.split_at_mut(calc頂点のバイト数(メッシュ.頂点一覧().len()));
    for (区画, 頂点) in 頂点の書込先.chunks_exact_mut(頂点1つのバイト長).zip(メッシュ.頂点一覧()) {
        区画.copy_from_slice(&to頂点1つのバイト列(頂点));
    }
    for (区画, インデックス) in インデックスの書込先.chunks_exact_mut(インデックス1つのバイト長).zip(メッシュ.インデックス一覧()) {
        区画.copy_from_slice(&インデックス.to_le_bytes());
    }
}

// @explain 頂点1つを、位置・画像上の座標・色の順にリトルエンディアンで並べる。
fn to頂点1つのバイト列(頂点: &UI頂点) -> [u8; 頂点1つのバイト長] {
    let mut バイト列 = [0u8; 頂点1つのバイト長];
    let [位置の横, 位置の縦] = 頂点.位置px;
    let [座標の横, 座標の縦] = 頂点.テクスチャ座標;
    for (区画, 成分) in バイト列.chunks_exact_mut(4).zip([位置の横, 位置の縦, 座標の横, 座標の縦]) {
        区画.copy_from_slice(&成分.to_le_bytes());
    }
    バイト列[16..].copy_from_slice(&頂点.色rgba8);
    バイト列
}
