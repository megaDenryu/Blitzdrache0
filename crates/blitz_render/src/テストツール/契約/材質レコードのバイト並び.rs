//! @purpose @coupled @see 材質レコード96バイトのCPU側の並びと、シェーダー宣言との一致の回帰テスト。CPUのバイト詰めとslangの原文は
//! コメントでしか結ばれておらず、片方だけを直した食い違いは走らせても色がずれた絵にしかならないため、ここが機械的に見る。
//! 参照: `crate::vulkan::material_record::bytes`

use super::シェーダー定数のバイト並びtest準備::開始位置を確かめる;
use crate::vulkan::material_record::bytes;
use crate::vulkan::シェーダー構造体の並び::読み取る;

const 材質レコードの原文: &str = include_str!("../../../../../shaders/material_record.slang");

#[test]
fn 材質レコードの宣言がcpu側と同じ並びである() {
    let 並び = match 読み取る(材質レコードの原文, "MaterialRecord") {
        Ok(並び) => 並び,
        Err(エラー) => panic!("MaterialRecordの宣言を読めない: {エラー}"),
    };
    assert_eq!(並び.バイト長, bytes::バイト長);
    開始位置を確かめる(&並び, "baseColorFactor", 0);
    開始位置を確かめる(&並び, "metallicRoughnessFactor", 16);
    開始位置を確かめる(&並び, "surfaceLayerTileScale", 32);
    開始位置を確かめる(&並び, "featureBits", 48);
    開始位置を確かめる(&並び, "baseColorTextureSlot", 52);
    開始位置を確かめる(&並び, "metallicRoughnessTextureSlot", 56);
    開始位置を確かめる(&並び, "normalTextureSlot", 60);
    開始位置を確かめる(&並び, "surfaceLayerWeightTextureSlot", 64);
    開始位置を確かめる(&並び, "surfaceLayerTileTextureSlots", 68);
    開始位置を確かめる(&並び, "padding", 84);
}
