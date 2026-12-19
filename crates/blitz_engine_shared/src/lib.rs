//! @explain @purpose @contract @see エンジンの共有DLL(Rust の dylib)を組むクレート。ソースは依存の再公開だけを持つ。
//!
//! 開発中のビルドでエディターとゲームのDLLが同じエンジンを共有するためのクレートである。エンジンの見本のゲームのクレート(`blitz_game_rules`)と外のゲームのクレートの依存の閉包(blitz_person はエンジンの見本と外のゲームのクレートの依存を、blitz_progress と blitz_rpg_conversation は外のゲームのクレートの依存を包むために持つ)と、エディターとゲームが共に使うもの(`blitz_running_world`・`blitz_display`・`log`・winit・egui)を全部含む。含まないクレートがあると、ゲームのDLLがそのクレートのコピーを自分の中に持ち、同じ型がプロセスに2つできる。
//! ソースが再公開だけなのは、使わない依存を rustc がリンクせず DLL に入らないためである。依存ごとに `pub use` を1行置いて、リンクを強いる。
//! 手続きマクロのクレート(`blitz_game_derive`)だけは `pub use` を置かない。コンパイラが組むときに読み込むだけで、DLL にリンクされないためである。Cargo.toml に置くのは、`cargo xtask playtest-build` が組む前に行う共有DLLの依存の包含の確認が、ゲームのクレートの依存を全部数えるためである。
//! 決まり: ゲームのクレートはこのクレートに依存しない(配布するゲームのビルドに DLL を入れないため)。読み込み器はこのクレートに依存しない。このクレートは開発中のビルドだけに入り、エディターは feature `試遊` のときだけこれに依存する。
//! 参照: `_doc/設計/試遊のDLLの実装の設計.md` の2節と判断1。
#![forbid(unsafe_code)]

pub use blitz_appearance;
pub use blitz_audio;
pub use blitz_collision;
pub use blitz_component_behavior;
// @contract @purpose @coupled blitz_design(設計解釈マーカー)はここで名指さない。conform の設計オントロジーの検査は、マーカーのクレートの再公開も別名での取り込みも認めない。
// blitz_design は blitz_world_execution などが使うため、名指さなくても DLL へ入る。
pub use arrayvec;
pub use ash;
pub use ash_window;
pub use blitz_display;
pub use blitz_engine;
pub use blitz_file;
pub use blitz_game;
pub use blitz_game_catalog;
pub use blitz_math;
pub use blitz_person;
pub use blitz_progress;
pub use blitz_render;
pub use blitz_rpg_conversation;
pub use blitz_running_world;
pub use blitz_scene_conversion;
pub use blitz_shader_spirv;
pub use blitz_sim;
pub use blitz_world_execution;
pub use egui;
pub use egui_winit;
pub use glam;
pub use log;
pub use raw_window_handle;
pub use thiserror;
pub use winit;
