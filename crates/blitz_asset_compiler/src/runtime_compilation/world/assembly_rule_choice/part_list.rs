//! 組み立て規則の種類ごとの部品の一覧の台帳と、種類からその一覧を選ぶ引き当て。
//!
//! 台帳を親から分けるのは、規則の種類が増えるたびにこの一覧だけが伸び、規則の引き当てと押し合うためである。
//! 世界のチャンク目録ソースの引き当てを`directory_source_path`が持つのと同じ分け方である。
//!
//! 原型はすべてソースルートの部品のディレクトリから引く。部品IDはglTFのファイル名から決まるため、
//! この台帳が持つのは部品の名前(ファイル名から拡張子を除いたもの)と安定IDの対応だけである。

use super::super::super::archetype_identity::原型の識別;
use super::部品の組み立て規則Kind;
use crate::{宣言したソース, 部品の名前};

/// 台帳の1行が書いた2つの文字列を`原型の識別`へ組み上げる。表の1行を1行に収めたまま、
/// 部品の名前がソースの選び方へ入る口をこの1箇所に保つ。
const fn 部品(安定id: &'static str, 部品の名前の文字列: &'static str) -> 原型の識別 {
    原型の識別::new(安定id, 宣言したソース::部品(部品の名前::生成する(部品の名前の文字列)))
}

/// 酒場宿屋を組み立てる部品の一覧。原型はすべてソースルートの部品のディレクトリから引く。
const 酒場宿屋の部品一覧: &[原型の識別] = &[
    部品("part_tavern_f1_base", "Mod_Tavern_F1_Base"),
    部品("part_tavern_f2_jetty", "Mod_Tavern_F2_Jetty"),
    部品("part_tavern_f3_jetty", "Mod_Tavern_F3_Jetty"),
    部品("part_tavern_roof_gable", "Mod_Tavern_Roof_Gable"),
    部品("part_tavern_oriel_f2", "Mod_Tavern_Oriel_F2"),
    部品("part_tavern_dormer_roof", "Mod_Tavern_Dormer_Roof"),
    部品("part_tavern_chimney", "Mod_Tavern_Chimney"),
];

/// 樫の木を組み立てる部品の一覧。幹の一節を何節積むかは規則の仕事であり、この表は部品の種類を1件ずつ持つだけである。
const 樫の木の部品一覧: &[原型の識別] = &[
    部品("part_tree_oak_trunk_segment", "Mod_Tree_Oak_Trunk_Segment"),
    部品("part_tree_oak_branch_large", "Mod_Tree_Oak_Branch_Large"),
    部品("part_tree_oak_foliage_cluster", "Mod_Tree_Oak_Foliage_Cluster"),
];

/// 一間四方の骨格を組み立てる部品の一覧。骨格1件と壁3種と床板1件と出窓1件である。
/// 壁3種のどれにも必ず入れる面を割り当ててあるため、その4件はどの種でも据わる。
///
/// **床板と出窓を載せるのは、骨格が床のはめ口を、壁3種が外面の飾り取付を宣言しているためである。**
/// カタログの組み上げは接合種別の対の相手がカタログに在ることを課すため、どちらかを外すと組み上げが落ちる。
/// これらの世界の規則は床も飾りも置かないため、2件は据わらず群も作られない。
/// **据えた部品の種類数は4のままであり、材質スロットの総和も8のままである。**
const 一間四方の骨格の部品一覧: &[原型の識別] = &[
    部品("part_frame_bay_single", "Mod_Frame_Bay_Single"),
    部品("part_wall_halftimber_solid", "Mod_Wall_HalfTimber_Solid"),
    部品("part_wall_halftimber_window", "Mod_Wall_HalfTimber_Window"),
    部品("part_wall_halftimber_doorframe", "Mod_Wall_HalfTimber_DoorFrame"),
    部品("part_frame_floor", "Mod_Frame_Floor"),
    部品("part_tavern_oriel_f2", "Mod_Tavern_Oriel_F2"),
];

/// 屋根つきの家を組み立てる部品の一覧。骨格方式の6件へ切妻屋根を足した7件である。
/// **床を張るのは家2件とも、出窓を差し込むのは1ベイの家だけである。** 1ベイの家は7種類が据わって材質スロットの
/// 総和が15(1・2・3・2・1・2・4)、2段の家は出窓が据わらないため6種類で総和11になる。
const 屋根つきの家の部品一覧: &[原型の識別] = &[
    部品("part_frame_bay_single", "Mod_Frame_Bay_Single"),
    部品("part_wall_halftimber_solid", "Mod_Wall_HalfTimber_Solid"),
    部品("part_wall_halftimber_window", "Mod_Wall_HalfTimber_Window"),
    部品("part_wall_halftimber_doorframe", "Mod_Wall_HalfTimber_DoorFrame"),
    部品("part_frame_floor", "Mod_Frame_Floor"),
    部品("part_tavern_oriel_f2", "Mod_Tavern_Oriel_F2"),
    部品("part_frame_roof_gable", "Mod_Frame_Roof_Gable"),
];

/// 煙突を付けた家を組み立てる部品の一覧。屋根つきの家の7件へ煙突セグメントを足した8件である。
/// **煙突は1つの部品を2段積むため、部品の種類は1件しか増えない。** 材質を1つしか持たないため、
/// 材質スロットの総和は15から16へ1つだけ増える。
const 煙突を付けた家の部品一覧: &[原型の識別] = &[
    部品("part_frame_bay_single", "Mod_Frame_Bay_Single"),
    部品("part_wall_halftimber_solid", "Mod_Wall_HalfTimber_Solid"),
    部品("part_wall_halftimber_window", "Mod_Wall_HalfTimber_Window"),
    部品("part_wall_halftimber_doorframe", "Mod_Wall_HalfTimber_DoorFrame"),
    部品("part_frame_floor", "Mod_Frame_Floor"),
    部品("part_tavern_oriel_f2", "Mod_Tavern_Oriel_F2"),
    部品("part_frame_roof_gable", "Mod_Frame_Roof_Gable"),
    部品("part_frame_chimney_segment", "Mod_Frame_Chimney_Segment"),
];

/// ベイ格子が組み立てに使う8つの役割の部品の一覧。煙突を付けた家の一覧と同じ8件であり、
/// 役割の数え上げ(骨格・壁3種・切妻屋根・床板・出窓・煙突セグメント)と1対1に対応する。
/// 別の並びを新しく書かないのは、同じ8件の台帳が2つになると片方だけを直した食い違いが焼くまで出ないためである。
pub(crate) fn 骨格方式の全部品の一覧() -> &'static [原型の識別] {
    煙突を付けた家の部品一覧
}

pub(super) fn 部品一覧を選ぶ(種類: 部品の組み立て規則Kind) -> &'static [原型の識別] {
    match 種類 {
        部品の組み立て規則Kind::酒場宿屋 => 酒場宿屋の部品一覧,
        部品の組み立て規則Kind::樫の木 => 樫の木の部品一覧,
        部品の組み立て規則Kind::一間四方の骨格 | 部品の組み立て規則Kind::二段に積んだ骨格 | 部品の組み立て規則Kind::横に二ベイ継いだ骨格 => 一間四方の骨格の部品一覧,
        部品の組み立て規則Kind::屋根を載せた一間四方の家 | 部品の組み立て規則Kind::屋根を載せた二段の家 => 屋根つきの家の部品一覧,
        部品の組み立て規則Kind::煙突を付けた一間四方の家 => 煙突を付けた家の部品一覧,
    }
}
