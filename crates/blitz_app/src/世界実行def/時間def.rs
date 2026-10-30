//! 世界実行が使う時間の値の型と、刻み数を決める機構と、固定刻みの番号の持ち主を置く場所。
//! 時間の値の型は、固定刻みの番号・描画補間の割合・進める刻み数・正の刻みの本数・時間進行の構成値である。
//! 刻み数を決める機構は、実時間の蓄積器と固定刻みの進め方である。
//! 描画機会の番号とその続きと時間進行配線は、ホストのループの語であり、ホストが持つ。
//! 参照: `_doc/設計/世界実行のクレートの切り出しの実装の設計.md`「1.2」「2.2」。

#[path = "時間def/accumulator.rs"]
mod accumulator;
#[path = "時間def/advance.rs"]
mod advance;
#[path = "時間def/固定刻みの番号def.rs"]
mod 固定刻みの番号def;
#[path = "時間def/固定刻みの番号の持ち主def.rs"]
mod 固定刻みの番号の持ち主def;
#[path = "時間def/描画補間の割合def.rs"]
mod 描画補間の割合def;
#[path = "時間def/時間進行の構成値def.rs"]
mod 時間進行の構成値def;
#[path = "時間def/正の刻みの本数def.rs"]
mod 正の刻みの本数def;
#[path = "時間def/進める刻み数def.rs"]
mod 進める刻み数def;

pub(crate) use accumulator::実時間の蓄積器;
pub(crate) use advance::固定刻みの進め方;
pub(crate) use 固定刻みの番号def::固定刻みの番号;
pub(crate) use 固定刻みの番号の持ち主def::固定刻みの番号の持ち主;
pub(crate) use 描画補間の割合def::描画補間の割合;
pub(crate) use 時間進行の構成値def::時間進行の構成値;
pub(crate) use 正の刻みの本数def::正の刻みの本数;
pub(crate) use 進める刻み数def::進める刻み数;
