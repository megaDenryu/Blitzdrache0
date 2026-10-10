//! 梱包工程へ渡す材質と、検査が使うレイアウト容量の組み立て。担当するのは、番号からテクスチャIDと画像IDを作る規則を
//! 検査どうしで揃えることである。GPUの実物を持たない供給元は`fixture`にある。

#![allow(clippy::unwrap_used)]

use crate::descriptor_indexing_limits::ディスクリプタ索引上限;
use crate::texture_material::{テクスチャ用途, テクスチャ素材};
use crate::vulkan::material_table::capacity::テクスチャ表レイアウト容量;
use crate::vulkan::material_table::fallback_usage::正準の既定テクスチャの用途;
use crate::vulkan::material_table::stage_reserve::画素段の予約枠;
use crate::vulkan::material_table::{image_id::画像ID, material_id::大域材質ID, pack_input::梱包対象材質, texture_id::テクスチャID, texture_spec::テクスチャ指定};
use crate::vulkan::material_variant::シェーディングモデル種別;

pub(super) fn 検査用素材(用途: テクスチャ用途) -> テクスチャ素材 {
    テクスチャ素材::try_from_rgba8の原寸(1, 1, vec![1, 2, 3, 4], 用途).unwrap()
}

/// 材質テクスチャ表の枚数が実機の上限でも要望でも頭打ちにならない、余裕のあるレイアウト容量。
pub(super) fn 余裕のあるレイアウト容量() -> テクスチャ表レイアウト容量 {
    let 上限 = ディスクリプタ索引上限::new(1_000, 1_000, 1_000);
    テクスチャ表レイアウト容量::try_決める(上限, 画素段の予約枠::現行のシーン画素段(), 64).unwrap()
}

/// 正準の既定テクスチャの全用途に加えてテクスチャ1枚だけが入る容量。2枚目の固有テクスチャで超過する。
pub(super) fn 正準の既定テクスチャと1枚だけの容量() -> テクスチャ表レイアウト容量 {
    let 上限 = ディスクリプタ索引上限::new(100, 100, 100);
    let 枚数 = u32::try_from(正準の既定テクスチャの用途::全用途.len()).unwrap() + 1;
    テクスチャ表レイアウト容量::try_決める(上限, 画素段の予約枠::現行のシーン画素段(), 枚数).unwrap()
}

/// ベースカラーだけを持ちうる材質。テクスチャIDと画像IDを材質番号から作るため、材質ごとに別の画像になる。
pub(super) fn 材質を作る<'素材>(番号: u64, ベースカラー: Option<&'素材 テクスチャ素材>) -> 梱包対象材質<'素材> {
    let 指定 = ベースカラー.map(|素材| テクスチャ指定::new(テクスチャID::new(番号), 画像ID::new(番号), 素材));
    梱包対象材質::new(
        大域材質ID::new(番号),
        シェーディングモデル種別::標準金属粗さPBR,
        [1.0, 1.0, 1.0, 1.0],
        0.25,
        0.75,
        [指定, None, None, None, None, None, None, None],
        [1.0; 4],
    )
}

/// テクスチャIDと画像IDを別々に選べるベースカラー付きの材質。重複除去と衝突の検査が使う。
pub(super) fn 画像を選んだ材質<'素材>(材質番号: u64, テクスチャ番号: u64, 画像番号: u64, 素材: &'素材 テクスチャ素材) -> 梱包対象材質<'素材> {
    let 指定 = テクスチャ指定::new(テクスチャID::new(テクスチャ番号), 画像ID::new(画像番号), 素材);
    梱包対象材質::new(
        大域材質ID::new(材質番号),
        シェーディングモデル種別::標準金属粗さPBR,
        [1.0, 1.0, 1.0, 1.0],
        0.0,
        1.0,
        [Some(指定), None, None, None, None, None, None, None],
        [1.0; 4],
    )
}
