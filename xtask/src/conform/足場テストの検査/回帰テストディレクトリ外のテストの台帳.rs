//! @explain @contract 回帰テストディレクトリ外のテストの台帳: 回帰テストディレクトリ(`src/テストツール/`)へまだ移していない、足場テストでないテストの関数の件数を、クレートごとに持つ表。
//!
//! 注意: この表への追加と件数を増やす変更は禁止する。件数は減らす方向にだけ動かし、0になったクレートは表から消す。検査は件数が増えたときも減ったときも違反にし、減ったら表を直させる。クレートを分けてテストが別のクレートへ移るときは、件数の和を増やさない限り、行を足して移した件数を書いてよい。表が空になったら、この表と照合する検査を消す。
//! 表記は、`crates/` の下のクレートのディレクトリ名と、`xtask` である。

/// @explain クレートの表記と、そのクレートの回帰テストディレクトリの外にある足場テストでないテストの関数の件数。
const 台帳: [(&str, usize); 16] = [
    ("blitz_app", 10), // input/ の3件を blitz_game_host へ移したぶん減った
    ("blitz_appearance", 6),
    ("blitz_asset_compiler", 5),
    ("blitz_collision", 5),
    ("blitz_design_verification", 1),
    ("blitz_display", 2),
    ("blitz_ecs", 5),
    ("blitz_engine", 2),
    ("blitz_game_host", 3), // blitz_app の input/ から移した3件
    ("blitz_game_rules", 5),
    ("blitz_math", 1),
    ("blitz_running_world", 3), // blitz_app の streaming/経路tests.rs から移した3件
    ("blitz_scene_conversion", 1),
    ("blitz_sim", 46),
    ("blitz_world_execution", 9),
    ("xtask", 13),
];

/// @explain そのクレートの表記に載っている件数。載っていなければ無い。
pub(super) fn 載っている件数(表記: &str) -> Option<usize> {
    台帳.iter().find(|(載っている表記, _)| *載っている表記 == 表記).map(|(_, 件数)| *件数)
}

pub(super) fn 載っているクレート() -> impl Iterator<Item = &'static str> {
    台帳.iter().map(|(表記, _)| *表記)
}
