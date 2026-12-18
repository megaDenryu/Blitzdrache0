//! @purpose @explain @contract UIの入力とUI描画データへの変換。eguiとwinitの統合を持ち、ウインドウから入力を取り出し、OSへの出力を反映する。UIテクスチャの更新をレンダラーへ反映するのはアプリのウインドウである。
//! メインのウインドウの入力と変換は `ui描画の入力と変換def` が持ち、変換器(`ui描画の変換器def`)自体はウインドウにもGPUにも触らない。

#[path = "ui描画/uiの描画出力def.rs"]
mod uiの描画出力def;
#[path = "ui描画/uiを描いた範囲def.rs"]
mod uiを描いた範囲def;
#[path = "ui描画/uiイベントの応答def.rs"]
mod uiイベントの応答def;
#[path = "ui描画/uiテクスチャの更新def.rs"]
mod uiテクスチャの更新def;
#[path = "ui描画/uiテクスチャの更新の生成error.rs"]
mod uiテクスチャの更新の生成error;
#[path = "ui描画/ui入力の扱いdef.rs"]
mod ui入力の扱いdef;
#[path = "ui描画/ui実行のテクスチャ差分def.rs"]
mod ui実行のテクスチャ差分def;
#[path = "ui描画/ui描画の入力と変換def.rs"]
mod ui描画の入力と変換def;
#[path = "ui描画/ui描画の変換器def.rs"]
mod ui描画の変換器def;
#[path = "ui描画/ui描画の変換結果def.rs"]
mod ui描画の変換結果def;
#[path = "ui描画/テクスチャの補間の変換.rs"]
mod テクスチャの補間の変換;
#[path = "ui描画/テクスチャミラーdef.rs"]
mod テクスチャミラーdef;
#[path = "ui描画/再描画の要求def.rs"]
mod 再描画の要求def;
#[path = "ui描画/削除の待ち行列def.rs"]
mod 削除の待ち行列def;
#[path = "ui描画/図形listの描画データへの変換.rs"]
mod 図形listの描画データへの変換;
#[path = "ui描画/変換済み使い回すメッシュの保持def.rs"]
mod 変換済み使い回すメッシュの保持def;
#[path = "ui描画/描く順のメッシュ組み立て器def.rs"]
mod 描く順のメッシュ組み立て器def;
#[path = "ui描画/描画用のテクスチャ識別子def.rs"]
mod 描画用のテクスチャ識別子def;
#[path = "ui描画/有限の待ち時間def.rs"]
mod 有限の待ち時間def;
#[path = "ui描画/物理画素の実数def.rs"]
mod 物理画素の実数def;
#[path = "ui描画/画像の寸法def.rs"]
mod 画像の寸法def;
#[path = "ui描画/画像の部分更新def.rs"]
mod 画像の部分更新def;
#[path = "ui描画/画面の応答def.rs"]
mod 画面の応答def;
#[path = "ui描画/画面の描画error.rs"]
mod 画面の描画error;
#[path = "ui描画/論理座標の実数def.rs"]
mod 論理座標の実数def;
#[path = "ui描画/論理座標の矩形def.rs"]
mod 論理座標の矩形def;
#[path = "ui描画/論理画素あたりの物理画素数def.rs"]
mod 論理画素あたりの物理画素数def;
#[path = "ui描画/鏡像def.rs"]
mod 鏡像def;

pub use uiの描画出力def::UIの描画出力;
pub use uiを描いた範囲def::{UIが覆う物理画素の矩形, UIを描いた範囲, UIを描いた範囲の計算の有無};
pub use uiイベントの応答def::UIイベントの応答;
pub use uiテクスチャの更新def::UIテクスチャの更新;
pub use uiテクスチャの更新の生成error::UIテクスチャの更新の生成Error;
pub use ui入力の扱いdef::UI入力の扱い;
pub(in crate::アプリのウインドウdef) use ui実行のテクスチャ差分def::UI実行のテクスチャ差分;
pub(super) use ui描画の入力と変換def::UI描画の入力と変換;
pub use ui描画の変換器def::{UIを描く画面, UI描画の変換器};
pub use ui描画の変換結果def::UI描画の変換結果;
pub use 再描画の要求def::再描画の要求;
pub use 有限の待ち時間def::{有限の待ち時間, 有限の待ち時間Error};
pub use 物理画素の実数def::物理画素の実数;
pub use 画像の寸法def::画像の寸法;
pub use 画像の部分更新def::画像の書き込み位置;
pub use 画面の応答def::画面の応答;
pub use 画面の描画error::画面の描画Error;
use 論理座標の実数def::論理座標の実数;
pub use 論理座標の矩形def::{論理座標の矩形, 論理座標の矩形Error};
pub use 論理画素あたりの物理画素数def::論理画素あたりの物理画素数;
