//! @coupled @contract @external @see 明るさの圧縮のシェーダーが宣言した特殊化定数の番号と型が、CPU側の`背景の色と混ぜるかの番号`に一致することの回帰テスト。
//! 番号がずれると、Vulkan はシェーダーが宣言していない番号の値を読み飛ばすため、2本の変種がどちらも既定の値(混ぜない)になり、背景の色で塗る視点の背景が絵にだけ欠ける。
//! 型を真偽に限るのは、CPU側が値を0か1の4バイトで与えるためである。
//! 参照: `crate::vulkan::tonemap::空の描き方ごとのパイプラインdef`

use crate::vulkan::tonemap::空の描き方ごとのパイプラインdef::背景の色と混ぜるかの番号の値;

const 明るさの圧縮の原文: &str = include_str!("../../../../../shaders/tonemap.slang");

/// @explain 番号の属性の行と、その直後の宣言の行。行末のコメントは読まない。
fn find属性の行と宣言の行(原文: &str, 定数名: &str) -> (String, String) {
    let 行一覧: Vec<&str> = 原文.lines().map(|行| 行.split("//").next().unwrap_or("").trim()).filter(|行| !行.is_empty()).collect();
    let 宣言の位置 = 行一覧
        .iter()
        .position(|行| 行.starts_with("const ") && 行.contains(&format!(" {定数名} ")))
        .unwrap_or_else(|| panic!("特殊化定数{定数名}の宣言が見つからない"));
    let 属性 = 行一覧.get(宣言の位置.wrapping_sub(1)).unwrap_or_else(|| panic!("特殊化定数{定数名}の前に属性の行が無い"));
    ((*属性).to_string(), 行一覧[宣言の位置].to_string())
}

#[test]
fn 背景の色と混ぜるかの番号はシェーダーの宣言と一致する() {
    let (属性, 宣言) = find属性の行と宣言の行(明るさの圧縮の原文, "blendWithBackgroundColor");
    assert_eq!(属性, format!("[vk::constant_id({背景の色と混ぜるかの番号の値})]"));
    assert!(宣言.starts_with("const bool blendWithBackgroundColor = "), "真偽の特殊化定数として宣言されていない: {宣言}");
}
