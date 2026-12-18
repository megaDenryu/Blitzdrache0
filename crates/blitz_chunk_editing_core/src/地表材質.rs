//! @explain @coupled @see 地表ペイントの計算とコマンド。チャンクの格子点ごとに草・泥・岩・砂の4層の重みを持つ地表材質と、材質の押し当てと、急勾配の岩肌ベイクの純粋な計算を持つ。
//! あわせて、世界の材質の格子を変える材質のコマンド(塗る・急勾配を岩肌へ焼く)と、その確認済みの書き換え・取り消しの材料・検査の失敗と、ブラシを押しているあいだ映すドラッグ中の仮の材質を持つ。
//! 計算はブラウザ版(`editor_web/src/ツール/チャンク編集/編集モデル/` の `材質の筆致の塗り.ts`・`地表材質正規化.ts`・`急勾配の岩肌ベイク.ts`)と同じ結果にする。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「地表ペイントの約束」。

#[path = "地表材質/ドラッグ中の仮の材質def.rs"]
mod ドラッグ中の仮の材質def;
#[path = "地表材質/ブラシの流量def.rs"]
mod ブラシの流量def;
#[path = "地表材質/地表材質の層def.rs"]
mod 地表材質の層def;
#[path = "地表材質/地表材質の重みdef.rs"]
mod 地表材質の重みdef;
#[path = "地表材質/層の重みdef.rs"]
mod 層の重みdef;
#[path = "地表材質/材質command.rs"]
mod 材質command;
#[path = "地表材質/材質のコマンドの確認error.rs"]
mod 材質のコマンドの確認error;
#[path = "地表材質/材質のストロークdef.rs"]
mod 材質のストロークdef;
#[path = "地表材質/材質の前の重みdef.rs"]
mod 材質の前の重みdef;
#[path = "地表材質/材質の押し当てdef.rs"]
mod 材質の押し当てdef;
#[path = "地表材質/格子点の勾配の角度def.rs"]
mod 格子点の勾配の角度def;
#[path = "地表材質/正規化する前の層の重みdef.rs"]
mod 正規化する前の層の重みdef;
#[path = "地表材質/確かめた材質のコマンドdef.rs"]
mod 確かめた材質のコマンドdef;
#[path = "地表材質/端へ寄せて補間する格子def.rs"]
mod 端へ寄せて補間する格子def;

pub use ドラッグ中の仮の材質def::ドラッグ中の仮の材質;
pub use ブラシの流量def::{ブラシの流量, ブラシの流量の生成Error};
pub use 地表材質の層def::地表材質の層;
pub use 地表材質の重みdef::{地表材質の重み, 地表材質の重みの生成Error};
pub use 層の重みdef::{層の重み, 層の重みの生成Error};
pub use 材質command::材質Command;
pub use 材質のコマンドの確認error::材質のコマンドの確認Error;
pub use 材質のストロークdef::材質のストローク;
pub use 材質の前の重みdef::材質の前の重み;
pub use 材質の押し当てdef::材質の押し当て;
pub(crate) use 格子点の勾配の角度def::格子点の勾配の角度;
pub(crate) use 正規化する前の層の重みdef::正規化する前の層の重み;
pub use 確かめた材質のコマンドdef::確かめた材質のコマンド;
