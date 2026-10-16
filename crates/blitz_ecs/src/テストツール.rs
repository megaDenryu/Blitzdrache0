//! テストツールは、見本の個体構成要素と、置き場の組のマクロで宣言した見本の世界と、マクロと比べる手で書いた見本の世界と、その試験と計測を持つ。製品のビルドには入らない。

#[path = "テストツール/取り消しtests.rs"]
mod 取り消しtests;
#[path = "テストツール/問い合わせtests.rs"]
mod 問い合わせtests;
#[path = "テストツール/手で書いた見本の世界def.rs"]
mod 手で書いた見本の世界def;
#[path = "テストツール/構造変更tests.rs"]
mod 構造変更tests;
#[path = "テストツール/生成と破棄の予約tests.rs"]
mod 生成と破棄の予約tests;
#[path = "テストツール/疎な集合の計測.rs"]
pub(crate) mod 疎な集合の計測;
#[path = "テストツール/疎な集合の計測tests.rs"]
mod 疎な集合の計測tests;
#[path = "テストツール/置き場の組のマクロtests.rs"]
mod 置き場の組のマクロtests;
#[path = "テストツール/置き場の組のマクロtest準備.rs"]
mod 置き場の組のマクロtest準備;
#[path = "テストツール/見本の世界def.rs"]
pub(crate) mod 見本の世界def;
#[path = "テストツール/見本の世界tests.rs"]
mod 見本の世界tests;
#[path = "テストツール/見本の世界test準備.rs"]
mod 見本の世界test準備;
#[path = "テストツール/見本の世界の構造変更の予約def.rs"]
pub(crate) mod 見本の世界の構造変更の予約def;
#[path = "テストツール/見本の個体構成要素test準備.rs"]
pub(crate) mod 見本の個体構成要素test準備;
#[path = "テストツール/読みながら予約するtests.rs"]
mod 読みながら予約するtests;
#[path = "テストツール/追加と削除の予約tests.rs"]
mod 追加と削除の予約tests;
#[path = "テストツール/閉じ忘れtests.rs"]
mod 閉じ忘れtests;
