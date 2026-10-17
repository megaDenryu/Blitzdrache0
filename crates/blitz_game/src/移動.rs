//! 胴体の移動: 移動状態の機械・望みの動きの算出・掃引と滑りの反復・段差の持ち上げ・接地判定と斜面の意味付け・ジャンプと落下を持つ。
//! 世界の形は世界の形を尋ねる口(`世界の形`)で尋ね、エンジンの型を1つも名指ししない。
//! 参照: `_doc/設計/キャラクターの移動とカメラ.md`「判断5」「判断6」「判断7」

#[cfg(test)]
#[path = "移動/ジャンプtests.rs"]
mod ジャンプtests;
#[path = "移動/下への探り.rs"]
mod 下への探り;
#[path = "移動/世界の軸の倒し量.rs"]
mod 世界の軸の倒し量;
#[path = "移動/動き方.rs"]
mod 動き方;
#[path = "移動/問い合わせの数.rs"]
mod 問い合わせの数;
#[path = "移動/掃引と滑り.rs"]
mod 掃引と滑り;
#[path = "移動/接地判定.rs"]
mod 接地判定;
#[path = "移動/接触の余白.rs"]
mod 接触の余白;
#[cfg(test)]
#[path = "移動/接触余白tests.rs"]
mod 接触余白tests;
#[cfg(test)]
#[path = "移動/斜面tests.rs"]
mod 斜面tests;
#[path = "移動/望みの動きの算出.rs"]
mod 望みの動きの算出;
#[path = "移動/東と南の速度.rs"]
mod 東と南の速度;
#[path = "移動/段差の持ち上げ.rs"]
mod 段差の持ち上げ;
#[path = "移動/段差の持ち上げの前進.rs"]
mod 段差の持ち上げの前進;
#[cfg(test)]
#[path = "移動/段差の持ち上げの前進tests.rs"]
mod 段差の持ち上げの前進tests;
#[path = "移動/段差の持ち上げの掃引.rs"]
mod 段差の持ち上げの掃引;
#[cfg(test)]
#[path = "移動/段差の持ち上げを捨てるtests.rs"]
mod 段差の持ち上げを捨てるtests;
#[cfg(test)]
#[path = "移動/段差を越えるtests.rs"]
mod 段差を越えるtests;
#[path = "移動/滑りの答えの型.rs"]
mod 滑りの答えの型;
#[path = "移動/移動の入力.rs"]
mod 移動の入力;
#[path = "移動/移動の結果.rs"]
mod 移動の結果;
#[cfg(test)]
#[path = "移動/稜を越えるtests.rs"]
mod 稜を越えるtests;
#[cfg(test)]
#[path = "移動/胴体の移動tests.rs"]
mod 胴体の移動tests;
#[path = "移動/胴体の移動の規則.rs"]
mod 胴体の移動の規則;
#[cfg(test)]
#[path = "移動/胴体の移動の試験の助け.rs"]
mod 胴体の移動の試験の助け;
#[path = "移動/落下とジャンプ.rs"]
mod 落下とジャンプ;
#[path = "移動/観測.rs"]
mod 観測;
#[path = "移動/速さ.rs"]
mod 速さ;
#[path = "移動/速度.rs"]
mod 速度;
#[cfg(test)]
#[path = "移動/静止と置き直しtests.rs"]
mod 静止と置き直しtests;

pub use 世界の軸の倒し量::世界の軸で見た倒し量;
pub use 動き方::移動状態;
pub use 問い合わせの数::問い合わせ件数;
pub use 接地判定::接地の規則;
pub use 接触の余白::接触余白;
pub use 東と南の速度::水平の速度;
pub use 段差の持ち上げ::段差の持ち上げの規則;
pub use 移動の入力::胴体の移動の状態遷移Parameter;
pub use 移動の結果::胴体の移動の結果;
pub use 胴体の移動の規則::胴体の移動;
pub use 落下とジャンプ::落下とジャンプの規則;
pub use 観測::移動の観測結果;
pub use 速さ::速さの規則;
pub use 速度::胴体の速度;
