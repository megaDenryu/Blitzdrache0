//! 置き場の外のテストの台帳: 回帰テストの置き場(`src/テストツール/`)へまだ移していない、足場テストでないテストの関数の件数を、クレートごとに持つ表。
//!
//! 注意: この表への追加と件数を増やす変更は禁止する。件数は減らす方向にだけ動かし、0になったクレートは表から消す。検査は件数が増えたときも減ったときも違反にし、減ったら表を直させる。表が空になったら、この表と照合する検査を消す。
//! 表記は、`crates/` の下のクレートのディレクトリ名と、`xtask` である。

/// クレートの表記と、そのクレートの置き場の外にある足場テストでないテストの関数の件数。
const 台帳: [(&str, usize); 24] = [
    ("blitz_app", 260),
    ("blitz_appearance", 64),
    ("blitz_assembly", 137),
    ("blitz_asset_compiler", 235),
    ("blitz_chunk_editing_core", 164),
    ("blitz_chunk_editing_view", 185),
    ("blitz_collision", 259),
    ("blitz_design", 4),
    ("blitz_design_verification", 148),
    ("blitz_display", 41),
    ("blitz_ecs", 2),
    ("blitz_editor", 379),
    ("blitz_editor_core", 31),
    ("blitz_editor_view", 82),
    ("blitz_engine", 525),
    ("blitz_esca", 18),
    ("blitz_file", 37),
    ("blitz_math", 105),
    ("blitz_render", 798),
    ("blitz_scene_conversion", 9),
    ("blitz_sim", 346),
    ("blitz_terrain_bake", 17),
    ("editor_server", 199),
    ("xtask", 1047),
];

/// そのクレートの表記に載っている件数。載っていなければ無い。
pub(super) fn 載っている件数(表記: &str) -> Option<usize> {
    台帳.iter().find(|(載っている表記, _)| *載っている表記 == 表記).map(|(_, 件数)| *件数)
}

/// 台帳に載っているクレートの表記の並び。
pub(super) fn 載っているクレート() -> impl Iterator<Item = &'static str> {
    台帳.iter().map(|(表記, _)| *表記)
}
