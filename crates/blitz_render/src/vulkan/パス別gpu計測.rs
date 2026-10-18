//! パス別GPUタイムスタンプ計測(判断30)。グラフのパス境界にvkCmdWriteTimestamp2を
//! 発行し、フレームのフェンス待ち後に前回分を読んで移動平均(60フレーム窓)を保つ。
//! 計測の型と読み書きは`パス別gpu計測def`、生成の局面は`create`、窓へ入る前の生の値の記録は`フレーム別の標本def`にある。
//! `合成区間一覧`の中身はパス名を所有する層が決めて生成時に渡す。
//! `フレーム別`は既定では採らない状態であり、計測の起動指定だけが記録を始めさせる。
//! 参照: `_doc/設計/レンダーグラフ.md`「GPU計測」。

#[path = "パス別gpu計測/create.rs"]
mod create;
#[path = "パス別gpu計測/pass_time_window.rs"]
pub(crate) mod pass_time_window;
#[path = "パス別gpu計測/readback.rs"]
pub(crate) mod readback;
#[path = "パス別gpu計測/クエリプールdef.rs"]
mod クエリプールdef;
#[path = "パス別gpu計測/パスのクエリの割り当てdef.rs"]
mod パスのクエリの割り当てdef;
#[path = "パス別gpu計測/パスのクエリの対応def.rs"]
mod パスのクエリの対応def;
#[path = "パス別gpu計測/パス別gpu計測def.rs"]
mod パス別gpu計測def;
#[path = "パス別gpu計測/フレームのgpu時間の標本def.rs"]
mod フレームのgpu時間の標本def;
#[path = "パス別gpu計測/フレームのgpu時間の記録def.rs"]
pub(crate) mod フレームのgpu時間の記録def;
#[path = "パス別gpu計測/フレーム別の標本def.rs"]
mod フレーム別の標本def;
#[path = "パス別gpu計測/合成区間の宣言def.rs"]
pub(crate) mod 合成区間の宣言def;
#[path = "パス別gpu計測/読み取り待ちのクエリ対応表def.rs"]
pub(crate) mod 読み取り待ちのクエリ対応表def;

#[cfg(test)]
pub(crate) use クエリプールdef::布を除くパス数上限;
pub(crate) use クエリプールdef::{パスのクエリの数, パス数上限, フレームの始まりのクエリの添字, フレームの終わりのクエリの添字, 積み始めに書く計測のクエリ};
pub(crate) use パスのクエリの割り当てdef::{パスのクエリの割り当て, 積んだパスのクエリ};
pub(crate) use パスのクエリの対応def::パスのクエリの対応;
pub(crate) use パス別gpu計測def::パス別GPU計測;
pub use フレームのgpu時間の標本def::{フレームのGPU時間の標本, フレームのGPU時間の読み出し, 共有の焼き上げの有無};
pub(crate) use 合成区間の宣言def::合成区間の宣言;
