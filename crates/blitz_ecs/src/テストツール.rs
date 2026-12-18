//! @explain @contract blitz_ecsの回帰テスト。見本の個体構成要素と、格納先の組のマクロで宣言した見本の世界と、マクロと比べる手で書いた見本の世界を準備として持つ。製品のビルドには入らない。

#[path = "テストツール/仕様.rs"]
mod 仕様;
#[path = "テストツール/契約.rs"]
mod 契約;
#[path = "テストツール/決定性.rs"]
mod 決定性;

#[path = "テストツール/手で書いた見本の世界def.rs"]
pub(crate) mod 手で書いた見本の世界def;
#[path = "テストツール/格納先の組のマクロtest準備.rs"]
pub(crate) mod 格納先の組のマクロtest準備;
#[path = "テストツール/見本の世界def.rs"]
pub(crate) mod 見本の世界def;
#[path = "テストツール/見本の世界test準備.rs"]
pub(crate) mod 見本の世界test準備;
#[path = "テストツール/見本の世界の構造変更の予約def.rs"]
pub(crate) mod 見本の世界の構造変更の予約def;
#[path = "テストツール/見本の個体構成要素test準備.rs"]
pub(crate) mod 見本の個体構成要素test準備;
