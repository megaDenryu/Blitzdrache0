//! @explain @contract 本体: ゲーム世界の個体群の基盤が製品のビルドで提供する型と操作。デバッグツールとテストツールを知らない。
//! 構造変更は生存台帳と型付きの格納先を知り、問い合わせは実行時個体IDだけを知る。

#[path = "本体/個体の識別と生存.rs"]
pub(crate) mod 個体の識別と生存;
#[path = "本体/個体構成要素def.rs"]
mod 個体構成要素def;
#[path = "本体/問い合わせ.rs"]
pub(crate) mod 問い合わせ;
#[path = "本体/格納先.rs"]
pub(crate) mod 格納先;
#[path = "本体/構造変更.rs"]
pub(crate) mod 構造変更;

pub use 個体構成要素def::個体構成要素;
