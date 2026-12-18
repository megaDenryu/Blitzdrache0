//! @explain @see scene系パイプライン族が束縛する4セットのディスクリプタ。set0=ビューとパス(定数3本)、set1=ジオメトリと可視
//! (個体レコード・可視ID列)、set2=材質(材質レコード・テクスチャ)、set3=照明問い合わせ(シャドウマップ)である。
//! 番号と役割の契約は`_doc/設計/GPU資源束縛の分離と索引化.md`「束縛頻度による4セット」が正本であり、
//! 各セットの束縛番号はその役割のモジュールが持つ。
//!
//! set0とset3は描画対象で変わらないため`共有ディスクリプタセットdef`が1組だけ持ち、set2は資源表世代ごとに材質資源表が持つ。
//! 束ごとに変わるのはset1だけであり`描画対象のセット`が持つ。レイアウトは束をまたいで同一のため`シーンセットレイアウトdef`が1つだけ所有する。
//!
//! 割り当て済みのセットへ現物を書き込むメソッドは、役割ごとの書き込み先の型が持つ。どの型も論理デバイスと1つのセットの組
//! (`sink`の`ディスクリプタの書き込み先`)を包み、自分の束縛番号だけを結ぶメソッドで公開する。

#[path = "descriptor/alloc.rs"]
mod alloc;
#[path = "descriptor/sink.rs"]
mod sink;
#[path = "descriptor/シーンセットレイアウトdef.rs"]
mod シーンセットレイアウトdef;
#[path = "descriptor/ジオメトリと可視のセット.rs"]
mod ジオメトリと可視のセット;
#[path = "descriptor/ビューとパスのセット.rs"]
mod ビューとパスのセット;
#[path = "descriptor/共有ディスクリプタセットdef.rs"]
mod 共有ディスクリプタセットdef;
#[path = "descriptor/宣言した束縛.rs"]
mod 宣言した束縛;
#[path = "descriptor/描画対象のセット.rs"]
mod 描画対象のセット;
#[path = "descriptor/材質のセット.rs"]
pub(crate) mod 材質のセット;
#[path = "descriptor/束縛番号def.rs"]
mod 束縛番号def;
#[path = "descriptor/照明問い合わせのセット.rs"]
pub(crate) mod 照明問い合わせのセット;
#[path = "descriptor/空のセット.rs"]
mod 空のセット;

pub(crate) use シーンセットレイアウトdef::シーンセットレイアウト;
pub(crate) use 共有ディスクリプタセットdef::{共有セット束縛, 共有ディスクリプタセット};
pub(crate) use 宣言した束縛::{宣言から作ったセットレイアウト, 宣言から割り当てたセット, 宣言した束縛List, 結ぶ現物};
pub(crate) use 描画対象のセット::{ジオメトリセット参照, 描画対象ディスクリプタプール};
pub(crate) use 材質のセット::材質の割り当て済みセット;
pub(crate) use 束縛番号def::束縛番号;
pub(crate) use 照明問い合わせのセット::{照明問い合わせのディスクリプタプール, 照明問い合わせのバッファ組, 照明問い合わせの割り当て済みセット};

/// @explain @contract 木の内側だけで使う低水準の書き込み先。`pub`を付けないため、この束縛は`descriptor`の子孫からしか見えない。
use sink::ディスクリプタの書き込み先;
