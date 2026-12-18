//! @proof @purpose @explain @see 形を持たない木: 形のコンポーネントを持つゲームオブジェクトを含まないゲームオブジェクトの木と、そのコマンドの確認と適用・ノードの列の保存の形・識別子を保った部分木の出し入れ。
//! 内側に空の形Mapのプレハブを1つ持ち、確認・適用・出現の木は今のプレハブの入口をそのまま通す。世界のファイルが、チャンクのゲームオブジェクトの部分木を持つのに使う。
//! 参照: `_doc/設計/世界の木の実装の設計.md` の判断3と契約1。

#[path = "形を持たない木と部分木/取り出した部分木def.rs"]
mod 取り出した部分木def;
#[path = "形を持たない木と部分木/形を使うコマンドの判定.rs"]
mod 形を使うコマンドの判定;
#[path = "形を持たない木と部分木/形を持たない木def.rs"]
mod 形を持たない木def;
#[path = "形を持たない木と部分木/形を持たない木のparse_error.rs"]
mod 形を持たない木のparse_error;
#[path = "形を持たない木と部分木/形を持たない木のコマンドの確認error.rs"]
mod 形を持たない木のコマンドの確認error;
#[path = "形を持たない木と部分木/形を持たない木の書き換えdef.rs"]
mod 形を持たない木の書き換えdef;
#[path = "形を持たない木と部分木/部分木のtake_error.rs"]
mod 部分木のtake_error;
#[path = "形を持たない木と部分木/部分木の差し込みerror.rs"]
mod 部分木の差し込みerror;

pub use 取り出した部分木def::取り出した部分木;
pub use 形を持たない木def::形を持たない木;
pub use 形を持たない木のparse_error::形を持たない木のparseError;
pub use 形を持たない木のコマンドの確認error::形を持たない木のコマンドの確認Error;
pub use 形を持たない木の書き換えdef::形を持たない木の書き換え;
pub use 部分木のtake_error::部分木のtakeError;
pub use 部分木の差し込みerror::部分木の差し込みError;
