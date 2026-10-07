//! 開発ツールの唯一の入口。`cargo xtask <コマンド>` で呼ぶ。参照: CLAUDE.md「ツールとドキュメントの配置」
//!
//! このファイルはコードの行が100行を超える。Rustがクレートの根の `mod` の宣言を1つのファイルへ集めることを要求するため、
//! コマンドを1つ足すたびに下の並びが1行ずつ伸びるからである。並びは1つのデータを成す宣言であり、行数で切ると
//! どのコマンドが在るかを1画面で読めるという一覧性そのものが壊れるため分割しない。
//! 参照: `xtask/src/conform/行数の超過を許す台帳.rs`(超過を許す台帳)、CLAUDE.md「100行超過の再設計と台帳の現状」。
mod acceptance;
mod asset_generator;
mod atmosphere_lut;
mod auto_exposure;
mod bake_building;
mod bench;
mod check_glb;
mod cloth_empty;
mod cloth_night;
mod cloth_shadow_order;
mod cloth_xpbd_reference;
mod cluster_lights;
mod command_ui;
mod compile_assets;
mod conform;
mod contract_export;
mod count_consistency;
mod csm_seam;
mod damage_band;
mod day_moment;
mod depth_prepass_cost;
mod derived_environment;
mod dispatch;
mod distant_environment;
mod distant_view;
mod editor;
mod fetch_assets;
mod file_scan;
mod fox_tour_launch;
mod fox_tour_map_seed;
mod game_fox_tour;
mod gen_atmosphere_reference;
mod gen_game_map;
mod gen_source_assets;
#[path = "graphiteの生成物の照合.rs"]
mod graphiteの生成物の照合;
mod hdr_luminance;
mod ibl_step;
mod indirect_cost;
mod indirect_probe;
mod instance_cull;
mod instance_draw;
mod instance_lod;
mod instance_stream;
mod large_world_assets;
mod large_world_bench;
mod local_visibility;
mod lod_crack;
mod m10_bench;
mod m11_soak;
mod material_check;
mod memory_sampling;
mod motion_vector;
mod multi_light_world;
mod object_bench;
mod origin_invariance;
mod ow3_dod;
mod ow4_bench;
mod part_row_draw;
mod part_tools;
mod pixel_region;
mod plate_region;
mod play_fox_tour;
mod point_light_shadow;
mod prop_draw;
mod raw_png;
mod relative_luminance;
mod release_build;
mod report_heading;
mod report_line_key;
mod report_parse;
mod reverse_depth;
mod sample_world_region;
mod shader_copy;
mod shader_reload_draw;
mod shadow_diagnostic_image;
mod shadow_loss;
mod shadow_probe;
mod sky_draw;
mod sky_lut;
mod sky_state;
mod sky_time;
mod smoke;
mod streaming_bench;
mod streaming_report;
mod temporal_reconstruction;
mod temporal_visual;
mod terrain_visual;
mod texture_compression;
mod type_metrics;
mod validation_count;
mod vegetation_run;
mod verify;
mod vertex_diag;
mod village_draw;
mod visual_sample_world;
mod watch_assets;
mod world_setup;
mod xpbd_solver_bench;
#[path = "インストーラーの組み立て.rs"]
mod インストーラーの組み立て;
#[path = "エディターの地形の焼き直しの計測.rs"]
mod エディターの地形の焼き直しの計測;
#[path = "エディターの画面の確かめ.rs"]
mod エディターの画面の確かめ;
#[path = "ファイルごとの内容ハッシュの表.rs"]
mod ファイルごとの内容ハッシュの表;
#[path = "リポジトリのパス.rs"]
mod リポジトリのパス;
#[path = "描画の出力の照合.rs"]
mod 描画の出力の照合;
#[path = "焼いた実行時形式の照合.rs"]
mod 焼いた実行時形式の照合;
#[path = "裁定待ちの語の短い版.rs"]
mod 裁定待ちの語の短い版;
#[path = "設計の検証.rs"]
mod 設計の検証;
#[path = "設計関係のモデル.rs"]
mod 設計関係のモデル;
#[cfg(test)]
#[path = "試験の一時ディレクトリの定義.rs"]
mod 試験の一時ディレクトリの定義;
fn main() -> std::process::ExitCode {
    dispatch::コマンド行の引数を割り当てる()
}
