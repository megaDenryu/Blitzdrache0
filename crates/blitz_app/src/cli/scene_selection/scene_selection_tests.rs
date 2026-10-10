//! 文字列から世界の種別への見分けの検査。名前つきの世界が群の既定より先に選ばれること、群の接頭辞が効くこと、
//! どちらにも当たらない文字列が世界固有の設定を1つも持たない選択肢へ落ちることを確かめる。

#![allow(clippy::unwrap_used)]

use super::world_kind::{世界Kind, 地形世界Kind, 小物世界Kind, 植生の検収世界Kind};
use super::起動時シーン;

fn 種別を解く(文字列: &str) -> 世界Kind {
    起動時シーン::try_from文字列(文字列).unwrap().種別()
}

#[test]
fn 名前つきの世界が文字列で選ばれる() {
    assert_eq!(種別を解く("quad"), 世界Kind::平面板);
    assert_eq!(種別を解く("helmet"), 世界Kind::ヘルメット);
    assert_eq!(種別を解く("shadow_scene"), 世界Kind::影の検収世界);
    assert_eq!(種別を解く("fox"), 世界Kind::キツネ);
    assert_eq!(種別を解く("material_reload"), 世界Kind::材質差し替えの検収世界);
    assert_eq!(種別を解く("indirect_probe"), 世界Kind::間接照明の検収世界);
    assert_eq!(種別を解く("instance_all_culled"), 世界Kind::両視錐台外の群の検収世界);
}

#[test]
fn 群の中の名前つきの世界が群の既定より先に選ばれる() {
    assert_eq!(種別を解く("terrain_origin"), 世界Kind::地形世界(地形世界Kind::起点));
    assert_eq!(種別を解く("terrain_visual"), 世界Kind::地形世界(地形世界Kind::目視見本));
    assert_eq!(種別を解く("terrain_fox_tour"), 世界Kind::地形世界(地形世界Kind::場所巡り));
    assert_eq!(種別を解く("terrain_editor_world"), 世界Kind::地形世界(地形世界Kind::エディター));
    assert_eq!(種別を解く("terrain_night_lights"), 世界Kind::地形世界(地形世界Kind::夜灯り));
    assert_eq!(種別を解く("prop_village"), 世界Kind::小物世界(小物世界Kind::集落));
    assert_eq!(種別を解く("prop_stone_hut_interior"), 世界Kind::小物世界(小物世界Kind::石の小屋の屋内));
    assert_eq!(種別を解く("prop_part_house_row"), 世界Kind::小物世界(小物世界Kind::部品で組んだ家の並び));
    assert_eq!(種別を解く("prop_part_tree_row"), 世界Kind::小物世界(小物世界Kind::部品で組んだ木の並び));
    assert_eq!(種別を解く("prop_part_frame_row"), 世界Kind::小物世界(小物世界Kind::部品で組んだ一間四方の骨格の並び));
}

#[test]
fn 床を同居させた植生の検収世界が3つとも名前で選ばれる() {
    for 文字列 in ["vegetation_cull", "vegetation_shadow_range", "vegetation_single"] {
        assert_eq!(種別を解く(文字列), 世界Kind::植生の検収世界(植生の検収世界Kind::床を同居させた), "{文字列}");
    }
}

#[test]
fn 接頭辞の群が名前つきでない文字列を受ける() {
    assert_eq!(種別を解く("vegetation_4"), 世界Kind::植生の検収世界(植生の検収世界Kind::床を持たない));
    assert_eq!(種別を解く("prop_lantern"), 世界Kind::小物世界(小物世界Kind::名前で選ばれない小物));
    assert_eq!(種別を解く("terrain_forest"), 世界Kind::地形世界(地形世界Kind::名前で選ばれない地形));
    assert_eq!(種別を解く("multi_material_one"), 世界Kind::二材質の検収世界);
    assert_eq!(種別を解く("texture_compression"), 世界Kind::テクスチャ圧縮の検収世界);
}

#[test]
fn どの群にも当たらない文字列が世界固有の設定を持たない選択肢へ落ちる() {
    assert_eq!(種別を解く("material_reload_alt"), 世界Kind::名前で選ばれない世界);
    assert_eq!(種別を解く("知らない世界"), 世界Kind::名前で選ばれない世界);
}

#[test]
fn 空の文字列は安定idになれず失敗する() {
    assert!(起動時シーン::try_from文字列("").is_err());
}

#[test]
fn 既定のシーンは平面板である() {
    let 既定 = 起動時シーン::default();
    assert_eq!(既定.種別(), 世界Kind::平面板);
    assert_eq!(既定.安定id().文字列を返す(), "quad");
}

#[test]
fn 材質差し替えの検収世界だけが自分の差し替えの対を持つ() {
    let 材質差し替え = 起動時シーン::try_from文字列("material_reload").unwrap().差し替える生成物の対();
    assert_eq!(材質差し替え.複写元().文字列を返す(), "material_reload_alt");
    assert_eq!(材質差し替え.複写先().文字列を返す(), "material_reload");
    let 平面板 = 起動時シーン::default().差し替える生成物の対();
    assert_eq!(平面板.複写元().文字列を返す(), "quad_alt");
    assert_eq!(平面板.複写先().文字列を返す(), "quad");
}
