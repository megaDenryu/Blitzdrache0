//! 誤りを画面の理由にするの、`blitz_prefab_editing_core` の誤りの型の読み替え。プレハブのコマンドを確認した結果の断りと、切り離しと持ち込みの断りを、利用者が次にできる手のある理由にする。ゲームオブジェクトと形と宣言の識別子の番号は画面の文に入れず、詳しい内容(ログとコピー)に残す。

#[path = "blitz_prefab_editing_core/プレハブのコマンドの確認の誤り.rs"]
mod プレハブのコマンドの確認の誤り;
#[path = "blitz_prefab_editing_core/木のコマンドの確認の誤り.rs"]
mod 木のコマンドの確認の誤り;
#[path = "blitz_prefab_editing_core/切り離しと持ち込みの誤り.rs"]
mod 切り離しと持ち込みの誤り;

use super::断り;
