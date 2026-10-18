//! 建物の区画のバイト列の回帰テストが共有する準備。建物の区画を、書き出しの実装を使わずにテストの中で組む。書き出しと読み取りが同じ誤りを持ってもテストが通らないためである。
#![allow(clippy::unwrap_used)]

use crate::保存の形def::保存の形の書き出し;
use crate::{チャンク座標, 世界のファイル};

fn 文字列のバイト列を作る(文字列: &str) -> Vec<u8> {
    let mut バイト列 = u16::try_from(文字列.len()).unwrap().to_le_bytes().to_vec();
    バイト列.extend(文字列.as_bytes());
    バイト列
}

// チャンクの座標に、識別子の建物を1件持つ建物の区画の外枠と内容。名前が無ければ内容の版1、あれば内容の版2である。
pub(super) fn 建物1件の建物の区画を作る(座標: チャンク座標, 識別子: &str, 名前: Option<&str>) -> Vec<u8> {
    let mut 内容 = 座標.東西の番号().to_le_bytes().to_vec();
    内容.extend(座標.南北の番号().to_le_bytes());
    内容.extend(1_u32.to_le_bytes());
    内容.extend(文字列のバイト列を作る(識別子));
    内容.extend(文字列のバイト列を作る("frame_house_one_bay"));
    if let Some(名前) = 名前 {
        内容.extend(文字列のバイト列を作る(名前));
    }
    内容.extend(10.0_f64.to_le_bytes());
    内容.extend(20.0_f64.to_le_bytes());
    for 値 in [0.0_f32, 0.0, 3.0, 6.0] {
        内容.extend(値.to_le_bytes());
    }
    let mut 区画 = 4_u16.to_le_bytes().to_vec();
    区画.extend(if 名前.is_some() { 2_u16 } else { 1_u16 }.to_le_bytes());
    区画.extend(u32::try_from(内容.len()).unwrap().to_le_bytes());
    区画.extend(内容);
    区画
}

pub(super) fn 建物の無いファイルへ区画を足したバイト列(区画の並び: &[Vec<u8>]) -> Vec<u8> {
    let mut バイト列 = 保存の形の書き出し::世界のファイルを書く(&世界のファイル::default());
    バイト列.extend(区画の並び.concat());
    バイト列
}
