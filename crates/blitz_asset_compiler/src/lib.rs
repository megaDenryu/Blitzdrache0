//! glTFと画像を検証済みのエンジン内シーンへ変換する開発時アセットコンパイラ。
//! 高さ格子から地形メッシュを焼く経路も持ち、どちらも実行時形式の同じ通常メッシュへ落とす。

#![forbid(unsafe_code)]

mod assembled_scatter;
mod assembled_scene;
mod assembly_parts;
mod assembly_reference;
mod asset_layout;
mod building_grid_source;
mod chunk_directory_source;
mod compile;
mod distant_terrain;
mod distant_terrain_bake;
mod edge_agreement;
mod editor_chunk;
mod error;
mod fixed_placement;
mod generation_ledger;
mod height_field;
mod height_grid;
mod lattice_noise;
mod loader;
mod part_row;
mod placed_instance_count;
mod placement;
mod runtime_compilation;
mod scatter_bake;
mod scene_compiler;
mod source_asset_paths;
mod static_physics;
mod surface_material;
mod terrain;
mod texture_storage;
mod uniform_scale;
mod vegetation;
mod village;
mod visual_sample;
#[path = "コンパイル時カタログの定義.rs"]
mod コンパイル時カタログの定義;
#[cfg(test)]
#[path = "地面の描画対象の往復の試験.rs"]
mod 地面の描画対象の往復の試験;
#[cfg(test)]
#[path = "試験の置き場.rs"]
mod 試験の置き場;

pub use assembly_reference::{正解の姿勢, 正解表, 正解表の読み込みError, 組み立ての正解表のファイル};
pub use asset_layout::{
    アセットの配置Error, ソースルート, チャンクの高さ格子, チャンクの高さ格子ソース, チャンク目録ソースの置き場, 世界の広がり, 世界の広がりの生成Error, 場所巡りの世界のソースディレクトリ, 実行時形式の出力ルート, 高さ格子のファイル,
};
/// 生成物1つのファイル名の雛形。正本は blitz_engine の実行時アセットのパスの宣言であり、焼き上がりを確かめる開発ツールの検収が読む。
pub use blitz_engine::生成物のファイル名の雛形 as 実行時形式の生成物のファイル名の雛形;
pub use blitz_terrain_bake::{
    try_高さ格子を切り出す, 地形の焼きError, 地表層の数, 地表材質の重み格子, 地表材質の重み格子エラー, 地表材質の重み格子諸元, 高さ格子, 高さ格子エラー, 高さ格子諸元
};
pub use building_grid_source::*;
pub use chunk_directory_source::{try_チャンク目録ソースを読み込む, チャンク目録ソース, チャンク目録ソース項目};
pub use compile::コンパイル済みシーン;
pub use distant_terrain::{try_遠景アセットをコンパイルする, コンパイル済み遠景, 遠景のコンパイルError, 遠景の沈み統計};
pub use distant_terrain_bake::遠景地形の焼き方;
pub use edge_agreement::{checkソースの高さ格子の重なり帯が一致すること, 縁の一致の確認Error};
pub use error::アセットのコンパイルError;
pub use fixed_placement::固定物の据え付け;
pub use generation_ledger::{
    try_calc今回の宣言と依存の内容ハッシュ, チャンクの焼き直し判定, マップ生成の乱数の種, 内容ハッシュ, 焼き直しの勘定, 生成台帳, 生成台帳のファイル, 生成台帳の見出し, 生成台帳の読み書きError, 生成台帳の読み込み結果, 種の由来,
};
pub use height_field::{try_チャンクごとの高さ格子から高さ場を組み立てる, try_高さ場アセットをコンパイルする, コンパイル済み高さ場, 高さ場のコンパイルError};
pub use height_grid::{try_高さ格子を読み込む, 高さ格子のファイル名の雛形, 高さ格子を格納する, 高さ格子ファイルの読み込みError};
pub use lattice_noise::格子雑音の値;
pub use loader::{
    入力契約を検査するglTFのファイル, 原型ソース, 契約指摘, 契約検査概要, 契約検査結果, 接合点の読み取りError, 接合点の読み取りの成否, 検査する契約, 部品のglTFのファイル, 部品の接合点の読み取り, 部品の読み取りError, 部品カタログの読み込みError,
    部品カタログの読み込み係, 重大度,
};
pub use part_row::{部品で組んだ並びのコンパイルError, 部品で組んだ並びの件数, 部品で組んだ並びの指定};
pub use placed_instance_count::{散らした種類の名前, 種類ごとの置いた個体の数, 置いた個体の数};
pub use placement::{
    個数を決める並べ方, 傾きの好み, 出現割合の範囲, 原型と置き方の指定, 地表への据え方, 大きさの範囲, 密度場の指定, 密度場の散布, 部品で組む散布の指定, 配置の種, 配置様式
};
pub use runtime_compilation::{
    エディターの生成物のパス, ベイ構造, 一間四方の骨格の並びKind, 実行時アセットのコンパイル, 実行時アセットのコンパイルError, 家の並びの規模Kind, 対象世界, 差し替えの候補, 建物の入口方向, 建物の外接箱, 建物外形カタログ, 建物外形カタログのファイル,
    建物外形カタログの構築Error, 建物外形カタログの組み立て係, 建物外形カタログを置くリポジトリのパス, 建物外形カタログを置く出力の木のパス, 建物定義, 建物定義ID, 建物定義の用途, 建物定義の識別子一覧, 植生定義ID, 焼く世界の指定,
    焼く世界の指定組み立て器, 診断の原型,
};
pub use scatter_bake::散布の焼き方;
pub use scene_compiler::ソースアセットのコンパイル係;
pub use source_asset_paths::{
    キツネの見本のパス, ソースアセットのパス, ブロック圧縮の対照世界のソースのパス, ヘルメットの見本のパス, 世界に置くソース, 世界のソースのパス, 動作確認のソース, 動作確認のソースのパス, 地表層のタイルのパス, 場所巡りの世界のソースのパス,
    夜の多光源の世界のソースのパス, 宣言したソース, 小物のソース, 小物のパス, 板の世界のソースのパス, 植生の世界のソースのパス, 生成物の共有バッファ, 目視見本の世界のソースのパス, 見本のパス, 部品のパス, 部品の名前, 高さ格子の世界のソースのパス,
};
pub use static_physics::静的物理形状のコンパイルError;
pub use surface_material::layer_texture_set::{
    try_地表層テクスチャ集アセットをコンパイルする, コンパイル済み地表層テクスチャ集, 地表層タイルの置き場, 地表層テクスチャ集のコンパイルError, 地表層テクスチャ集の焼き方, 地表材質の層割当
};
pub use surface_material::weights::{try_地表材質の重み格子を読み込む, 地表材質の重み格子を格納する, 地表材質の重み格子ファイルの読み込みError};
pub use texture_storage::{
    try_calc_srgbの色としての縮小段の連なり, try_rgba8の縮小段をbc1のバイト列へ符号化する, try_srgbの色として縦横を半分に縮める, try_srgbの色の全段をbc1のバイト列へ符号化する, try_テクスチャ格納の方式と役割に従って原寸を格納済みテクスチャへ焼く,
    テクスチャ格納の方式, 材質テクスチャ役割,
};
pub use uniform_scale::寸法を合わせる一様倍率;
pub use vegetation::同居植生の指定;
pub use visual_sample::目視見本の指定;
pub use コンパイル時カタログの定義::コンパイル時カタログ;
