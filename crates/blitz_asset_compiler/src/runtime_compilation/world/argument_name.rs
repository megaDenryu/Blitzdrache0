//! プロセス境界で世界を指す文字列の台帳と、文字列から対象世界を選ぶ解析。
//! 文字列はxtask側(`xtask/src/asset_generator/world_name.rs`)にも同じものがあり、2つの実行ファイルの
//! 引数の受け渡しがこの文字列で一致していることを、知らない文字列を失敗にすることで確かめる。

use super::part_frame_row_declaration::一間四方の骨格の並びKind;
use super::part_house_row_declaration::家の並びの規模Kind;
use super::vertex_diagnostic_declaration::{粗い原型, 細かい原型};
use super::対象世界;

const 板の世界: &str = "chunk_world";
const 地形の世界: &str = "terrain_world";
pub(super) const エディターの世界: &str = "editor_world";
pub(super) const 建物一棟の検証世界: &str = "one_building_world";
const 植生の世界: &str = "vegetation_world";
const 見本の集落の世界: &str = "village_world";
const 部品で建てた十軒の世界: &str = "part_house_row_ten_world";
const 部品で建てた百軒の世界: &str = "part_house_row_hundred_world";
const 部品で組んだ木の並びの世界: &str = "part_tree_row_world";
const 一間四方の骨格を十棟建てた世界: &str = "part_frame_row_ten_world";
const 一間四方の骨格を百棟建てた世界: &str = "part_frame_row_hundred_world";
const 二段に積んだ骨格の見本の世界: &str = "part_frame_two_story_world";
const 横に二ベイ継いだ骨格の見本の世界: &str = "part_frame_row_two_world";
const 屋根を載せた一間四方の家の見本の世界: &str = "part_frame_bay_house_world";
const 屋根を載せた二段の家の見本の世界: &str = "part_frame_two_story_house_world";
const 煙突を付けた一間四方の家の見本の世界: &str = "part_frame_bay_house_chimney_world";
const 目視見本の世界: &str = "terrain_visual_world";
const 頂点診断の粗い世界: &str = "vertex_diag_coarse_world";
const 頂点診断の細かい世界: &str = "vertex_diag_fine_world";
const ブロック圧縮の対照世界: &str = "texture_compression_world";
const 夜の多光源の世界: &str = "night_lights_world";
const 屋内の多光源の世界: &str = "stone_hut_world";
pub(super) const 場所巡りの世界: &str = "fox_tour_world";

const 有効な文字列: [&str; 23] = [
    板の世界,
    地形の世界,
    エディターの世界,
    建物一棟の検証世界,
    植生の世界,
    見本の集落の世界,
    部品で建てた十軒の世界,
    部品で建てた百軒の世界,
    部品で組んだ木の並びの世界,
    一間四方の骨格を十棟建てた世界,
    一間四方の骨格を百棟建てた世界,
    二段に積んだ骨格の見本の世界,
    横に二ベイ継いだ骨格の見本の世界,
    屋根を載せた一間四方の家の見本の世界,
    屋根を載せた二段の家の見本の世界,
    煙突を付けた一間四方の家の見本の世界,
    目視見本の世界,
    頂点診断の粗い世界,
    頂点診断の細かい世界,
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
        見本の集落の世界 => Ok(対象世界::見本の集落の世界),
        部品で建てた十軒の世界 => Ok(対象世界::部品で組んだ家の並びの世界(家の並びの規模Kind::十軒)),
        部品で建てた百軒の世界 => Ok(対象世界::部品で組んだ家の並びの世界(家の並びの規模Kind::百軒)),
        部品で組んだ木の並びの世界 => Ok(対象世界::部品で組んだ木の並びの世界),
        一間四方の骨格を十棟建てた世界 => Ok(骨格の並びの世界を種類から作る(一間四方の骨格の並びKind::十棟)),
        一間四方の骨格を百棟建てた世界 => Ok(骨格の並びの世界を種類から作る(一間四方の骨格の並びKind::百棟)),
        二段に積んだ骨格の見本の世界 => Ok(骨格の並びの世界を種類から作る(一間四方の骨格の並びKind::二段に積んだ骨格の見本)),
        横に二ベイ継いだ骨格の見本の世界 => Ok(骨格の並びの世界を種類から作る(一間四方の骨格の並びKind::横に二ベイ継いだ骨格の見本)),
        屋根を載せた一間四方の家の見本の世界 => Ok(骨格の並びの世界を種類から作る(一間四方の骨格の並びKind::屋根を載せた一間四方の家の見本)),
        屋根を載せた二段の家の見本の世界 => Ok(骨格の並びの世界を種類から作る(一間四方の骨格の並びKind::屋根を載せた二段の家の見本)),
        煙突を付けた一間四方の家の見本の世界 => Ok(骨格の並びの世界を種類から作る(一間四方の骨格の並びKind::煙突を付けた一間四方の家の見本)),
        目視見本の世界 => Ok(対象世界::目視見本の世界),
        頂点診断の粗い世界 => Ok(対象世界::頂点診断の世界(粗い原型)),
        頂点診断の細かい世界 => Ok(対象世界::頂点診断の世界(細かい原型)),
        ブロック圧縮の対照世界 => Ok(対象世界::ブロック圧縮の対照世界),
        夜の多光源の世界 => Ok(対象世界::夜の多光源の世界),
        屋内の多光源の世界 => Ok(対象世界::屋内の多光源の世界),
        場所巡りの世界 => Ok(対象世界::場所巡りの世界),
        他 => Err(format!("未知の世界名である: {他}(有効な値は{})", 有効な文字列.join("と"))),
    }
}

/// 一間四方の骨格の並びの世界を、その種類から作る。7つの文字列がどれも同じ選択肢の種類違いであるため、
/// 選択肢の文字列をここへ1度だけ書き、文字列ごとの腕を1行に収める。
fn 骨格の並びの世界を種類から作る(種類: 一間四方の骨格の並びKind) -> 対象世界 {
    対象世界::部品で組んだ一間四方の骨格の並びの世界(種類)
}
