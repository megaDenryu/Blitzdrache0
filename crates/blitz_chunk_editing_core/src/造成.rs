//! 造成: 造成の押し当て1回で地面の高さをどう変えるか(造成の種類と、種類ごとの高さの量)と、1回のドラッグの押し当ての列を1つにまとめた造成Commandと、その確かめの結果と取り消しの材料を持つ。
//! 押し当ての列そのもの(造成の押し当て・造成のストローク)と、押しているあいだの仮の地形は、ブラシの側のモジュールが持つ。

#[path = "造成/一回に削る高さdef.rs"]
mod 一回に削る高さdef;
#[path = "造成/一回に盛る高さdef.rs"]
mod 一回に盛る高さdef;
#[path = "造成/水平にする高さdef.rs"]
mod 水平にする高さdef;
#[path = "造成/確かめた造成def.rs"]
mod 確かめた造成def;
#[path = "造成/造成commanddef.rs"]
mod 造成commanddef;
#[path = "造成/造成の前の高さdef.rs"]
mod 造成の前の高さdef;
#[path = "造成/造成の確認errordef.rs"]
mod 造成の確認errordef;
#[path = "造成/造成の種類def.rs"]
mod 造成の種類def;

pub use 一回に削る高さdef::{一回に削る高さ, 一回に削る高さの生成Error};
pub use 一回に盛る高さdef::{一回に盛る高さ, 一回に盛る高さの生成Error};
pub use 水平にする高さdef::{水平にする高さ, 水平にする高さの生成Error};
pub use 確かめた造成def::確かめた造成;
pub use 造成commanddef::造成Command;
pub use 造成の前の高さdef::造成の前の高さ;
pub use 造成の確認errordef::造成の確認Error;
pub use 造成の種類def::造成の種類;
