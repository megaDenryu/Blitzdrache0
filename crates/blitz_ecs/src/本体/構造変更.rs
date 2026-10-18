//! 構造変更は、生成と破棄の予約・型ごとの追加と削除の予約・反映の途中と件数を提供する。

#[path = "構造変更/error.rs"]
mod error;
#[path = "構造変更/個体の生成と破棄の予約def.rs"]
mod 個体の生成と破棄の予約def;
#[path = "構造変更/個体構成要素の追加と削除の予約def.rs"]
mod 個体構成要素の追加と削除の予約def;
#[path = "構造変更/個体構成要素の追加と削除の命令def.rs"]
mod 個体構成要素の追加と削除の命令def;
#[cfg(test)]
#[path = "構造変更/取り消しtests.rs"]
mod 取り消しtests;
#[cfg(test)]
#[path = "構造変更/構造変更tests.rs"]
mod 構造変更tests;
#[path = "構造変更/構造変更の反映の結果def.rs"]
mod 構造変更の反映の結果def;
#[path = "構造変更/構造変更の反映の途中def.rs"]
mod 構造変更の反映の途中def;
#[cfg(test)]
#[path = "構造変更/生成と破棄の予約tests.rs"]
mod 生成と破棄の予約tests;
#[cfg(test)]
#[path = "構造変更/見本の世界tests.rs"]
mod 見本の世界tests;
#[cfg(test)]
#[path = "構造変更/読みながら予約するtests.rs"]
mod 読みながら予約するtests;
#[cfg(test)]
#[path = "構造変更/追加と削除の予約tests.rs"]
mod 追加と削除の予約tests;
#[cfg(test)]
#[path = "構造変更/閉じ忘れtests.rs"]
mod 閉じ忘れtests;

pub use error::構造変更の予約Error;
pub use 個体の生成と破棄の予約def::個体の生成と破棄の予約;
pub use 個体構成要素の追加と削除の予約def::個体構成要素の追加と削除の予約;
pub use 構造変更の反映の結果def::構造変更の反映の結果;
pub use 構造変更の反映の途中def::構造変更の反映の途中;
