//! エンジンの共有DLL(Rust の dylib)を組むクレート。ソースは依存の再公開だけを持つ。
//!
//! 開発中のビルドでエディターとゲームのDLLが同じエンジンを共有するためのクレートである。ゲームのクレート(`blitz_game_rules`)の依存の閉包と、エディターとゲームが共に使うもの(`blitz_running_world`・`blitz_display`・`log`・winit・egui)を全部含む。含まないクレートがあると、ゲームのDLLがそのクレートの写しを自分の中に持ち、同じ型がプロセスに2つできる。
//! ソースが再公開だけなのは、使わない依存を rustc がリンクせず DLL に入らないためである。依存ごとに `pub use` を1行置いて、リンクを強いる。
//! 決まり: ゲームのクレートはこのクレートに依存しない(配布するゲームのビルドに DLL を入れないため)。読み込み器はこのクレートに依存しない。このクレートは開発中のビルドだけに入り、エディターは feature `試遊` のときだけこれに依存する。
//! 参照: `_doc/設計/試遊のDLLの実装の設計.md` の2節と判断1。
#![forbid(unsafe_code)]

pub use blitz_appearance;
pub use blitz_collision;
// blitz_design(設計解釈マーカー)はここで名指さない。conform の設計オントロジーの検査は、マーカーのクレートの再公開も別名での取り込みも認めない。
// blitz_design は blitz_world_execution などが使うため、名指さなくても DLL へ入る。
pub use blitz_display;
pub use blitz_engine;
pub use blitz_file;
pub use blitz_game;
pub use blitz_math;
pub use blitz_render;
pub use blitz_running_world;
pub use blitz_scene_conversion;
pub use blitz_shader_spirv;
pub use blitz_sim;
pub use blitz_world_execution;
pub use arrayvec;
pub use ash;
pub use ash_window;
pub use egui;
pub use egui_winit;
pub use glam;
pub use log;
pub use raw_window_handle;
pub use thiserror;
pub use winit;
