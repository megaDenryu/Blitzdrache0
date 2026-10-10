//! `blitz_app`と`blitz_render`を除いたクレートの未是正の自由関数の一覧。件数が少ないため1つの表にまとめる。
//!
//! 注意: この一覧への追加は禁止する。減らす方向にのみ動かす。削除できるのは、その工程が自分の触るものだけを
//! 名前の付いた引数で受け取る形へ直したときか、操作を親の型のメソッドへ移したときだけである。

use super::super::{区画の一覧, 未是正の自由関数};

const 項目一覧: [未是正の自由関数; 14] = [
    未是正の自由関数::new("blitz_asset_compiler/src/loader/contract/archetype_fixture.rs", "原型の文書jsonを作る", "原型の文書の指定"),
    未是正の自由関数::new("blitz_asset_compiler/src/loader/contract/fixture_json.rs", "文書jsonを作る", "文書の指定"),
    未是正の自由関数::new("blitz_asset_compiler/src/runtime_compilation/world/assembled_scatter_declaration.rs", "try_指定を1件作る", "部品で組む散布の宣言"),
    未是正の自由関数::new("blitz_collision/src/height_field/segment_query_fixture.rs", "calc当たり", "検査用の四隅の供給元"),
    未是正の自由関数::new("blitz_engine/src/streaming/chunk_ledger/eviction.rs", "try_目標使用量", "チャンク台帳"),
    未是正の自由関数::new("blitz_engine/src/streaming/chunk_ledger/eviction.rs", "try_calc退避", "チャンク台帳"),
    未是正の自由関数::new("blitz_engine/src/streaming/chunk_ledger/eviction_victim.rs", "find次の犠牲", "チャンク台帳"),
    未是正の自由関数::new("blitz_engine/src/streaming/chunk_ledger/usage.rs", "calc記録の使用量", "チャンク記録"),
    未是正の自由関数::new("blitz_sim/src/constraint_graph/grid.rs", "try_規則格子の拘束グラフを作る", "規則格子の生成条件"),
    未是正の自由関数::new("blitz_sim/src/constraint_graph/irregular.rs", "try_不規則な拘束グラフを作る", "不規則グラフの生成条件"),
    未是正の自由関数::new("editor_server/src/building_grid_store/error.rs", "状態と種別を判定する", "建物の格子の保存Error"),
    未是正の自由関数::new("editor_server/src/resource/building_outline_catalog/validation.rs", "入口方向を利用できるか", "建物外形定義"),
    未是正の自由関数::new("editor_server/src/resource/building_outline_catalog/validation.rs", "check定義", "建物外形定義"),
    未是正の自由関数::new("editor_server/src/storage/response.rs", "状態と種別を判定する", "保存要求Error"),
];

pub fn 一覧() -> 区画の一覧 {
    区画の一覧::new("crates", &項目一覧)
}
