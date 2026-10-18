//! 置き場の外のテストの台帳: 回帰テストの置き場(`src/テストツール/`)へまだ移していない、足場テストでないテストの関数の件数を、クレートごとに持つ表。
//!
//! 注意: この表への追加と件数を増やす変更は禁止する。件数は減らす方向にだけ動かし、0になったクレートは表から消す。検査は件数が増えたときも減ったときも違反にし、減ったら表を直させる。表が空になったら、この表と照合する検査を消す。
//! 表記は、`crates/` の下のクレートのディレクトリ名と、`xtask` である。

/// クレートの表記と、そのクレートの置き場の外にある足場テストでないテストの関数の件数。
const 台帳: [(&str, usize); 17] = [
    ("blitz_app", 83),
    ("blitz_appearance", 68),
    ("blitz_assembly", 127),
    ("blitz_asset_compiler", 112),
    ("blitz_collision", 73),
    ("blitz_design", 4),
    ("blitz_design_verification", 149),
    ("blitz_display", 40),
    ("blitz_ecs", 38),
    ("blitz_engine", 337),
    ("blitz_file", 30),
    ("blitz_math", 58),
    ("blitz_render", 115),
    ("blitz_scene_conversion", 10),
    ("blitz_sim", 209),
    ("blitz_terrain_bake", 8),
    ("xtask", 41),
];

/// そのクレートの表記に載っている件数。載っていなければ無い。
pub(super) fn 載っている件数(表記: &str) -> Option<usize> {
    台帳.iter().find(|(載っている表記, _)| *載っている表記 == 表記).map(|(_, 件数)| *件数)
}

/// 台帳に載っているクレートの表記の並び。
pub(super) fn 載っているクレート() -> impl Iterator<Item = &'static str> {
    台帳.iter().map(|(表記, _)| *表記)
}
