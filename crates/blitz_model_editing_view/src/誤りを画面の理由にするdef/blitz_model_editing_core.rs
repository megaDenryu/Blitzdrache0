//! 誤りを画面の理由にするの、`blitz_model_editing_core` の誤りの型の読み替え。値を作れなかった断り(範囲の外・名前・向き)と、コマンドを確認して断った理由を、利用者が次にできる手のある理由にする。層・骨・画像・材質の識別子の番号は画面の文に入れず、詳しい内容(ログとコピー)に残す。

#[path = "blitz_model_editing_core/数値の範囲の誤り.rs"]
mod 数値の範囲の誤り;
#[path = "blitz_model_editing_core/名前と骨と時間の誤り.rs"]
mod 名前と骨と時間の誤り;
#[path = "blitz_model_editing_core/形のコマンドの確認の誤り.rs"]
mod 形のコマンドの確認の誤り;
#[path = "blitz_model_editing_core/操作ごとの確認の誤り.rs"]
mod 操作ごとの確認の誤り;

use blitz_editor_view::{画面の文, 画面の理由};

/// 利用者が取り除ける断りの理由と次にすることと詳しい内容から、画面の理由を作る。
fn 断り(理由の文: &'static str, 次にすること: &'static str, 詳しい内容: String) -> 画面の理由 {
    画面の理由::new(画面の文::from定数(理由の文)).with次にすること(画面の文::from定数(次にすること)).with詳しい内容(詳しい内容)
}
