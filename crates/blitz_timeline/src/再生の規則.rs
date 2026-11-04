//! 再生の規則は、再生位置の動きと、動きに応じて積まれる呼び出しと、呼び出しを積む順の決め方を持つ。

#[path = "再生の規則/並びの鍵def.rs"]
mod 並びの鍵def;
#[path = "再生の規則/位置にある印の扱いdef.rs"]
mod 位置にある印の扱いdef;
#[path = "再生の規則/出た向きdef.rs"]
mod 出た向きdef;
#[path = "再生の規則/印を起こす条件def.rs"]
mod 印を起こす条件def;
#[path = "再生の規則/呼び出しdef.rs"]
mod 呼び出しdef;
#[path = "再生の規則/再生位置の動きdef.rs"]
mod 再生位置の動きdef;
#[path = "再生の規則/箱の通過を判定する工程.rs"]
mod 箱の通過を判定する工程;
#[path = "再生の規則/箱への呼び出しdef.rs"]
mod 箱への呼び出しdef;
#[path = "再生の規則/トラックの呼び出しを積む工程.rs"]
mod トラックの呼び出しを積む工程;
#[path = "再生の規則/飛び移る理由def.rs"]
mod 飛び移る理由def;

pub use 位置にある印の扱いdef::位置にある印の扱い;
pub use 出た向きdef::出た向き;
pub use 印を起こす条件def::印を起こす条件;
pub use 呼び出しdef::呼び出し;
pub use 再生位置の動きdef::{再生位置の動き, 再生位置の動きの確認Error};
pub use 箱への呼び出しdef::箱への呼び出し;
pub use 飛び移る理由def::飛び移る理由;
pub(crate) use トラックの呼び出しを積む工程::{最後に写す呼び出しを積む, 途中の呼び出しを積む};
pub(crate) use 並びの鍵def::{並びの鍵, 並びの段階};
