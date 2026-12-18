//! @explain @purpose @see 世界の形への問い合わせが共通で使う、値と完全性の2軸。高さ場・固定物・散布物のどの形への問い合わせも
//! この形で答えるため、呼び出し側は形の種類ごとに受け取り方を変えずに済む。
//! 参照: `_doc/設計/世界の形と衝突基盤.md`「判断8: 問い合わせの値と完全性を別軸にする」

#[path = "世界への問い合わせ/completeness.rs"]
mod completeness;
#[path = "世界への問い合わせ/result.rs"]
mod result;

pub use completeness::問い合わせ完全性;
pub use result::世界問い合わせ結果;
