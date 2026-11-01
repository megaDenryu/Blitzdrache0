//! `blitz_app`と`blitz_render`を除いたクレートの未是正の自由関数の一覧。件数が少ないため1つの表にまとめる。
//!
//! 注意: この一覧への追加は禁止する。減らす方向にのみ動かす。削除できるのは、その工程が自分の触るものだけを
//! 名前の付いた引数で受け取る形へ直したときか、操作を親の型のメソッドへ移したときだけである。

use super::super::{区画の一覧, 未是正の自由関数};

const 項目一覧: [未是正の自由関数; 16] = [
    未是正の自由関数::new("blitz_asset_compiler/src/実行時形式へのコンパイル/world/部品で組む散布の宣言def.rs", "try_指定を1件作る", "部品で組む散布の宣言"),
    未是正の自由関数::new("blitz_engine/src/streaming/チャンク台帳def/eviction.rs", "try_目標使用量", "チャンク台帳"),
    未是正の自由関数::new("blitz_engine/src/streaming/チャンク台帳def/eviction.rs", "try_calc退避", "チャンク台帳"),
    未是正の自由関数::new("blitz_engine/src/streaming/チャンク台帳def/追い出す相手の選び方.rs", "find次の犠牲", "チャンク台帳"),
    未是正の自由関数::new("blitz_engine/src/streaming/チャンク台帳def/usage.rs", "calc記録の使用量", "チャンク記録"),
    未是正の自由関数::new("blitz_game_host/src/input/confirm.rs", "蓄積からカメラの操作意図を確定する", "入力状態"), // blitz_appからホストの部品のクレートへ、そのまま動いた既存の1件
    未是正の自由関数::new("blitz_game_host/src/input/ingest.rs", "applyカーソル移動", "入力状態"),                   // blitz_appからホストの部品のクレートへ、そのまま動いた既存の1件
    未是正の自由関数::new("blitz_game_host/src/input/ingest.rs", "applyキー入力", "入力状態"),                       // blitz_appからホストの部品のクレートへ、そのまま動いた既存の1件
    未是正の自由関数::new("blitz_game_host/src/input/ingest.rs", "applyホイール", "入力状態"),                       // blitz_appからホストの部品のクレートへ、そのまま動いた既存の1件
    未是正の自由関数::new("blitz_game_host/src/input/ingest.rs", "winitイベントを入力状態へ反映する", "入力状態"),   // blitz_appからホストの部品のクレートへ、そのまま動いた既存の1件
    未是正の自由関数::new("blitz_game_host/src/input/ingest.rs", "apply左ボタン", "入力状態"),                       // blitz_appからホストの部品のクレートへ、そのまま動いた既存の1件
    未是正の自由関数::new("blitz_running_world/src/visibility/フレームごとの選択.rs", "try_一フレーム分を選ぶ", "選択の条件"), // blitz_appから動いている世界のクレートへ、そのまま動いた既存の1件
    未是正の自由関数::new("editor_server/src/建物の格子の保存係def/error.rs", "状態と種別を判定する", "建物の格子の保存Error"),
    未是正の自由関数::new("editor_server/src/resource/建物外形カタログdef/validation.rs", "入口方向を利用できるか", "建物外形定義"),
    未是正の自由関数::new("editor_server/src/resource/建物外形カタログdef/validation.rs", "check定義", "建物外形定義"),
    未是正の自由関数::new("editor_server/src/storage/response.rs", "状態と種別を判定する", "保存要求Error"),
];

pub fn 一覧() -> 区画の一覧 {
    区画の一覧::new("crates", &項目一覧)
}
