//! @explain @coupled プロセス境界で世界を指す文字列の台帳と、文字列から対象世界を選ぶ解析。
//! 文字列はxtask側(`xtask/src/アセット生成器/世界名def.rs`)にも同じものがあり、2つの実行ファイルの
//! 引数の受け渡しがこの文字列で一致していることを、知らない文字列を失敗にすることで確認する。

use super::対象世界;

const 板の世界: &str = "chunk_world";
const 地形の世界: &str = "terrain_world";
pub(super) const エディターの世界: &str = "editor_world";
pub(super) const 建物一棟の検証世界: &str = "one_building_world";
const 植生の世界: &str = "vegetation_world";
const 目視見本の世界: &str = "terrain_visual_world";
const ブロック圧縮の対照世界: &str = "texture_compression_world";
const 夜の多光源の世界: &str = "night_lights_world";
const 屋内の多光源の世界: &str = "stone_hut_world";
pub(super) const 場所巡りの世界: &str = "fox_tour_world";

const 有効な文字列: [&str; 10] = [
    板の世界,
    地形の世界,
    エディターの世界,
    建物一棟の検証世界,
    植生の世界,
    目視見本の世界,
    ブロック圧縮の対照世界,
    夜の多光源の世界,
    屋内の多光源の世界,
    場所巡りの世界,
];

pub(super) fn try_解析する(引数名: &str) -> Result<対象世界, String> {
    match 引数名 {
        板の世界 => Ok(対象世界::板の世界),
        地形の世界 => Ok(対象世界::地形の世界),
        エディターの世界 => Ok(対象世界::エディターの世界),
        建物一棟の検証世界 => Ok(対象世界::建物一棟の検証世界),
        植生の世界 => Ok(対象世界::植生の世界),
        目視見本の世界 => Ok(対象世界::目視見本の世界),
        ブロック圧縮の対照世界 => Ok(対象世界::ブロック圧縮の対照世界),
        夜の多光源の世界 => Ok(対象世界::夜の多光源の世界),
        屋内の多光源の世界 => Ok(対象世界::屋内の多光源の世界),
        場所巡りの世界 => Ok(対象世界::場所巡りの世界),
        他 => Err(format!("未知の世界名である: {他}(有効な値は{})", 有効な文字列.join("と"))),
    }
}
