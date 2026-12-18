//! @proof @explain @see 木のコマンド: ゲームオブジェクトの木と形Mapを変える木Commandと、その値・確認・確認を通った書き換え。
//! 確認(`木の編集先`)がコマンドの効き目を全部計算して `木の書き換え` にし、適用と取り消しは、どのコマンドでも同じく、木の表の項目の差し替えと形Mapの形の出し入れを適用する。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断4・判断6、`_doc/設計/パーツとゲームの物の木の実装/作戦と境目の契約.md` の契約2、`任務Bの作戦と境目の契約.md` の契約B2。

#[path = "木のコマンド/公開パラメータの値の変更def.rs"]
mod 公開パラメータの値の変更def;
pub use 公開パラメータの値の変更def::公開パラメータの値の変更;

#[path = "木のコマンド/ゲームの値の編集def.rs"]
mod ゲームの値の編集def;
#[path = "木のコマンド/ゲームの値の編集の適用error.rs"]
mod ゲームの値の編集の適用error;
#[path = "木のコマンド/外す値def.rs"]
mod 外す値def;
#[path = "木のコマンド/新しいローカル変換map.rs"]
mod 新しいローカル変換map;
#[path = "木のコマンド/木command.rs"]
mod 木command;
#[path = "木のコマンド/木のコマンドの値def.rs"]
mod 木のコマンドの値def;
#[path = "木のコマンド/木のコマンドの確認error.rs"]
mod 木のコマンドの確認error;
#[path = "木のコマンド/木の書き換えdef.rs"]
mod 木の書き換えdef;
#[path = "木のコマンド/木の編集先def.rs"]
mod 木の編集先def;

pub use ゲームの値の編集def::ゲームの値の編集;
pub use ゲームの値の編集の適用error::ゲームの値の編集の適用Error;
pub use 外す値def::外す値;
pub use 新しいローカル変換map::新しいローカル変換Map;
pub use 木command::木Command;
pub use 木のコマンドの値def::{コンポーネントの指定, 兄弟の中の添字, 新しいゲームオブジェクトの中身, 新しい形};
pub use 木のコマンドの確認error::木のコマンドの確認Error;
pub(crate) use 木の書き換えdef::木の書き換え;
pub(crate) use 木の書き換えdef::木の書き換えの組み立て;
pub(crate) use 木の編集先def::{持ち込む部分木と木の編集先, 木の編集先};
