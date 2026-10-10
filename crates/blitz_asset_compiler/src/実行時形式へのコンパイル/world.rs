//! どのチャンク世界を1つの出力ルートへ焼くかの選択。1つの出力ルートは1つのカタログと1つのチャンク目録を持つため、
//! 同じ座標を持つ2つの世界は同じ出力ルートへ同居できない。世界の選択がそのまま出力ルートの選択になる。
//! どのアセットを焼くかの宣言は`asset_declaration`が、定義1件の組み立ては`definition_kind`が持ち、
//! プロセス境界の文字列とその解析は`argument_name`が、世界のチャンク目録ソースの引き当ては`directory_source_path`が、
//! チャンクのソース形式は`chunk_source_kind`が、地面へ散らす原型の一覧は`scatter_declaration`が持つ。宣言をコンパイラが受け取る指定へ写す手順は、
//! 小物群を`prop_group_declaration`が、目視見本を`visual_sample_declaration`が、地面へ据える固定物を`fixed_placement_declaration`が持ち、
//! 世界ごとの宣言は`fox_tour_declaration`と`stone_hut_declaration`と`night_lights_declaration`と`part_house_row_declaration`と
//! `part_tree_row_declaration`と`part_frame_row_declaration`にあり、部品で組んだ並びの宣言の型と規則は`part_row_declaration`が持つ。

#[path = "world/provenance.rs"]
mod provenance;
#[path = "world/アセットの宣言.rs"]
mod アセットの宣言;
#[path = "world/アセット定義の一覧.rs"]
mod アセット定義の一覧;
#[path = "world/アセット定義の種類.rs"]
mod アセット定義の種類;
#[path = "world/キツネの宣言.rs"]
mod キツネの宣言;
#[path = "world/チャンクのソースの形式.rs"]
mod チャンクのソースの形式;
#[path = "world/チャンク目録ソースのパス.rs"]
mod チャンク目録ソースのパス;
#[path = "world/一間四方の骨格の並びの宣言.rs"]
pub(super) mod 一間四方の骨格の並びの宣言;
#[path = "world/世界を指す引数の名前.rs"]
mod 世界を指す引数の名前;
#[path = "world/固定物の据え付けの宣言.rs"]
pub(super) mod 固定物の据え付けの宣言;
#[path = "world/地表層の焼き方の選択.rs"]
mod 地表層の焼き方の選択;
#[path = "world/場所巡りの世界の宣言.rs"]
pub(super) mod 場所巡りの世界の宣言;
#[path = "world/場所巡りの世界の散布の宣言.rs"]
mod 場所巡りの世界の散布の宣言;
#[path = "world/場所巡りの世界の部品で組む散布の宣言.rs"]
mod 場所巡りの世界の部品で組む散布の宣言;
#[path = "world/夜の多光源の検収世界の宣言.rs"]
mod 夜の多光源の検収世界の宣言;
#[path = "world/家の並びの宣言.rs"]
pub(super) mod 家の並びの宣言;
#[path = "world/小道具の群の宣言.rs"]
pub(super) mod 小道具の群の宣言;
#[path = "world/屋内の多光源の検収世界の宣言.rs"]
pub(super) mod 屋内の多光源の検収世界の宣言;
#[path = "world/散布の宣言.rs"]
mod 散布の宣言;
#[path = "world/木の並びの宣言.rs"]
mod 木の並びの宣言;
#[path = "world/植生の世界の宣言.rs"]
mod 植生の世界の宣言;
#[path = "world/目視見本の世界の宣言.rs"]
pub(super) mod 目視見本の世界の宣言;
#[path = "world/組み立て規則の選択肢.rs"]
pub(super) mod 組み立て規則の選択肢;
#[path = "world/見本の集落の世界の宣言.rs"]
mod 見本の集落の世界の宣言;
#[path = "world/部品で組む散布の宣言def.rs"]
pub(super) mod 部品で組む散布の宣言def;
#[path = "world/部品で組んだ並びの宣言def.rs"]
pub(super) mod 部品で組んだ並びの宣言def;
#[path = "world/頂点量の診断世界の宣言.rs"]
mod 頂点量の診断世界の宣言;

#[path = "world/対象世界def.rs"]
mod 対象世界def;

pub use 一間四方の骨格の並びの宣言::一間四方の骨格の並びKind;
pub use 家の並びの宣言::家の並びの規模Kind;
pub use 対象世界def::対象世界;
pub use 頂点量の診断世界の宣言::診断の原型;
