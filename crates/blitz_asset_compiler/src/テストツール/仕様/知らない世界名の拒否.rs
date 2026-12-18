//! @explain @contract @see 世界名の文字列から対象世界を選ぶ入口が、知らない世界名を拒み、既定の世界へ読み替えない仕様の回帰テスト。
//!
//! 表の1行は拒まれるべき世界名1つであり、見本を足すときは `知らない世界名一覧` へ1行を足す。
//! 参照: `_doc/設計/エンジンのAPI/blitz_asset_compilerのAPI.md`「1.4 対象世界」

use crate::対象世界;

const 知らない世界名一覧: [&str; 5] = [
    "",               // 空の世界名
    "terrain_wrold",  // 既知の世界名の打ち間違い
    "Terrain_World",  // 大文字小文字の違い
    " terrain_world", // 前後に空白がある
    "unknown_world",  // 一覧に無い名前
];

#[test]
fn 知らない世界名は対象世界へ読み替えずに拒む() {
    let 読み替えられた一覧: Vec<&str> = 知らない世界名一覧.iter().copied().filter(|世界名| 対象世界::try_from引数名(世界名).is_ok()).collect();
    assert!(読み替えられた一覧.is_empty(), "拒まれずに対象世界へ読み替えられた世界名: {読み替えられた一覧:?}");
}
