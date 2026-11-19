//! 映し方を特殊化定数で読むシェーダーが、CPU側の`映し方の特殊化定数の番号`と同じ番号で映し方の定数を宣言していることの回帰テスト。
//! 番号がずれると、パイプラインへ与えた映し方の値がシェーダーの定数へ届かず、どちらの変種も既定の透視投影の式で描く。平行投影の視点の陰りとクラスタの割り当てだけが絵の上で食い違い、実行は落ちない。

#![allow(clippy::unwrap_used)]

use crate::vulkan::シェーダーへ渡す映し方の番号def::映し方の特殊化定数の番号;
use crate::vulkan::特殊化定数def::特殊化定数の番号;

const 局所可視性の映し方の原文: &str = include_str!("../../../../../shaders/local_visibility_projection_kind.slang");
const クラスタの選別の原文: &str = include_str!("../../../../../shaders/cluster_light_assignment.slang");

/// `定数名`を宣言する行の直前の行にある`[vk::constant_id(N)]`の N。宣言が無いか、直前の行が特殊化定数の属性でなければ落とす。
fn find宣言した特殊化定数の番号(原文: &str, 定数名: &str) -> 特殊化定数の番号 {
    let 行一覧: Vec<&str> = 原文.lines().map(str::trim).collect();
    let 宣言の前置き = format!("const uint {定数名} = ");
    let 宣言の位置 = 行一覧.iter().position(|行| 行.starts_with(&宣言の前置き)).unwrap_or_else(|| panic!("{定数名}の宣言が見つからない"));
    let 属性 = 宣言の位置.checked_sub(1).map(|位置| 行一覧[位置]).unwrap_or_else(|| panic!("{定数名}の宣言の前に行が無い"));
    let 番号 = 属性
        .strip_prefix("[vk::constant_id(")
        .and_then(|残り| 残り.strip_suffix(")]"))
        .unwrap_or_else(|| panic!("{定数名}の直前の行が特殊化定数の属性でない: {属性}"));
    特殊化定数の番号::new(番号.parse().unwrap())
}

/// 映し方を特殊化定数で読むシェーダー1つの原文と、映し方の定数の名前。
struct 映し方の特殊化定数の見本 {
    名前: &'static str,
    原文: &'static str,
    定数名: &'static str,
}

#[rustfmt::skip]
fn 映し方の特殊化定数の見本一覧() -> [映し方の特殊化定数の見本; 2] {
    [
        映し方の特殊化定数の見本 { 名前: "局所可視性", 原文: 局所可視性の映し方の原文, 定数名: "localVisibilityProjectionKind" },
        映し方の特殊化定数の見本 { 名前: "クラスタの選別", 原文: クラスタの選別の原文, 定数名: "clusterAssignmentProjection" },
    ]
}

#[test]
fn 映し方を読むシェーダーはcpu側と同じ番号の特殊化定数で映し方を読む() {
    let mut 失敗一覧 = Vec::new();
    for 見本 in 映し方の特殊化定数の見本一覧() {
        let 番号 = find宣言した特殊化定数の番号(見本.原文, 見本.定数名);
        if 番号 != 映し方の特殊化定数の番号 {
            失敗一覧.push(format!("見本「{}」: 宣言した番号{番号:?}がCPU側の{映し方の特殊化定数の番号:?}と食い違う", 見本.名前));
        }
    }
    assert!(失敗一覧.is_empty(), "{}", 失敗一覧.join("\n"));
}
