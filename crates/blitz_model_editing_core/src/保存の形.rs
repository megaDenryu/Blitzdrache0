//! 保存の形: モデルのファイルの保存の形。層3の容れ物の形式(見出し・保存単位・目録)で書き、`モデルのファイルの種類` を介して受け渡す保存の内容は頭と塊の列である。見出しの固定の識別値は `BLITZMDL` である。
//! 頭は名前付きの画像Map(画像ごとの識別子・名前・幅・高さ)と材質Mapの JSON であり、塊の並び順は、形の塊1つの後に、画像の識別子の順で、各画像の区画の塊を格子の位置の順に並べたものである。形の塊は、由来の表・元の形の層・操作の層の列・次に発行する層の識別子・モデルの骨格の JSON であり、計算した結果を書かない。区画の塊は、区画の画素の PNG である。
//! 符号化した塊は `モデルの符号化結果` が区画の `Arc` とともに持ち、同じ `Arc` の区画は符号化し直さず、形の塊はバイト列が同じなら前の識別子を使う(`_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md` の判断3・判断4)。
//! 読み書きするバージョンは、`モデルの容れ物の見出しdef.rs` の定数 `モデルの容れ物の見出し` だけが持つ。固定の識別値とバージョンの組を読んで一致しないものを断るのは層3である。前の開発バージョンのファイルは読まない。
//! 手動編集の層が保持する要素の識別子は、由来の表(`由来の表.rs`)の番号で書く。識別子を JSON の入れ子で書かない。
//! 保存の形の素データはこのクレートの中に閉じ、通信に使わない。読むときは、値を確認して層の積み重ねを作る。読めない理由は、JSON として読めない・容れ物として読めない・値の確認に落ちたの3つを、型付きの `モデルのreadError` で分ける。
//! 参照: `_doc/設計/モデル編集の道具の第1段の実装の設計.md` の判断A1・A7、`_doc/設計/モデル編集の道具の第2段/任務1aの設計.md` の「保存の形」。

#[path = "保存の形/uvの層の値の確認errordef.rs"]
mod uvの層の値の確認errordef;
#[path = "保存の形/uvの層素データdef.rs"]
mod uvの層素データdef;
#[path = "保存の形/シェイプキーの層の値の確認errordef.rs"]
mod シェイプキーの層の値の確認errordef;
#[path = "保存の形/シェイプキーの層素データdef.rs"]
mod シェイプキーの層素データdef;
#[path = "保存の形/スキンの層の値の確認errordef.rs"]
mod スキンの層の値の確認errordef;
#[path = "保存の形/スキンの層素データdef.rs"]
mod スキンの層素データdef;
#[path = "保存の形/モデルのreaderrordef.rs"]
mod モデルのreaderrordef;
#[path = "保存の形/モデルの値の確認errordef.rs"]
mod モデルの値の確認errordef;
#[path = "保存の形/モデルの容れ物の見出しdef.rs"]
mod モデルの容れ物の見出しdef;
#[path = "保存の形/モデルの形素データdef.rs"]
mod モデルの形素データdef;
#[path = "保存の形/モデルの符号化結果def.rs"]
mod モデルの符号化結果def;
#[path = "保存の形/モデルの頭素データdef.rs"]
mod モデルの頭素データdef;
#[path = "保存の形/モデルの骨格の値の確認errordef.rs"]
mod モデルの骨格の値の確認errordef;
#[path = "保存の形/モデルの骨格素データdef.rs"]
mod モデルの骨格素データdef;
#[path = "保存の形/三成分素データdef.rs"]
mod 三成分素データdef;
#[path = "保存の形/元の形の層素データdef.rs"]
mod 元の形の層素データdef;
#[path = "保存の形/単独の操作素データdef.rs"]
mod 単独の操作素データdef;
#[path = "保存の形/名前付きの画像map素データdef.rs"]
mod 名前付きの画像map素データdef;
#[path = "保存の形/名前付きの画像素データdef.rs"]
mod 名前付きの画像素データdef;
#[path = "保存の形/属性の層素データdef.rs"]
mod 属性の層素データdef;
#[path = "保存の形/座標軸素データdef.rs"]
mod 座標軸素データdef;
#[path = "保存の形/当て先の選び方素データdef.rs"]
mod 当て先の選び方素データdef;
#[path = "保存の形/手動編集の層素データdef.rs"]
mod 手動編集の層素データdef;
#[path = "保存の形/押し出しの設定素データdef.rs"]
mod 押し出しの設定素データdef;
#[path = "保存の形/残す側素データdef.rs"]
mod 残す側素データdef;
#[path = "保存の形/控えた形の頂点素データdef.rs"]
mod 控えた形の頂点素データdef;
#[path = "保存の形/控えた形素データdef.rs"]
mod 控えた形素データdef;
#[path = "保存の形/控えた面素データdef.rs"]
mod 控えた面素データdef;
#[path = "保存の形/控えた頂点素データdef.rs"]
mod 控えた頂点素データdef;
#[path = "保存の形/操作の層の中身素データdef.rs"]
mod 操作の層の中身素データdef;
#[path = "保存の形/操作の層素データdef.rs"]
mod 操作の層素データdef;
#[path = "保存の形/材質map素データdef.rs"]
mod 材質map素データdef;
#[path = "保存の形/材質の値の確認errordef.rs"]
mod 材質の値の確認errordef;
#[path = "保存の形/材質の割り当て素データdef.rs"]
mod 材質の割り当て素データdef;
#[path = "保存の形/材質の層素データdef.rs"]
mod 材質の層素データdef;
#[path = "保存の形/材質素データdef.rs"]
mod 材質素データdef;
#[path = "保存の形/由来の表.rs"]
mod 由来の表;
#[path = "保存の形/画像の値の確認errordef.rs"]
mod 画像の値の確認errordef;
#[path = "保存の形/符号化した区画def.rs"]
mod 符号化した区画def;
#[path = "保存の形/符号化した区画のparseerrordef.rs"]
mod 符号化した区画のparseerrordef;
#[path = "保存の形/箱の中の操作素データdef.rs"]
mod 箱の中の操作素データdef;
#[path = "保存の形/箱素データdef.rs"]
mod 箱素データdef;
#[path = "保存の形/選んだ要素素データdef.rs"]
mod 選んだ要素素データdef;
#[path = "保存の形/面の角のuv素データdef.rs"]
mod 面の角のuv素データdef;
#[path = "保存の形/面取りの設定素データdef.rs"]
mod 面取りの設定素データdef;
#[path = "保存の形/頂点のスキンウェイト素データdef.rs"]
mod 頂点のスキンウェイト素データdef;
#[path = "保存の形/頂点の移動の控え素データdef.rs"]
mod 頂点の移動の控え素データdef;
#[path = "保存の形/骨の重みの組素データdef.rs"]
mod 骨の重みの組素データdef;
#[path = "保存の形/骨素データdef.rs"]
mod 骨素データdef;

use モデルの骨格素データdef::モデルの骨格素データ;
use 三成分素データdef::三成分素データ;
use 元の形の層素データdef::元の形の層素データ;
use 単独の操作素データdef::単独の操作素データ;
use 座標軸素データdef::座標軸素データ;
use 当て先の選び方素データdef::当て先の選び方素データ;
use 手動編集の層素データdef::手動編集の層素データ;
use 押し出しの設定素データdef::押し出しの設定素データ;
use 残す側素データdef::残す側素データ;
use 控えた面素データdef::控えた面素データ;
use 控えた頂点素データdef::控えた頂点素データ;
use 操作の層の中身素データdef::操作の層の中身素データ;
use 操作の層素データdef::操作の層素データ;
use 由来の表::{由来の行素データ, 由来の表の書き手, 読んだ由来の表, 辺の両端素データ};
use 箱の中の操作素データdef::箱の中の操作素データ;
use 箱素データdef::箱素データ;
use 選んだ要素素データdef::選んだ要素素データ;
use 面取りの設定素データdef::面取りの設定素データ;
use 頂点の移動の控え素データdef::頂点の移動の控え素データ;
use 骨素データdef::骨素データ;

pub use モデルのreaderrordef::モデルのreadError;
pub use モデルの値の確認errordef::モデルの値の確認Error;
pub(crate) use モデルの容れ物の見出しdef::モデルの容れ物の見出し;
pub use モデルの符号化結果def::モデルの符号化結果;
pub(crate) use モデルの頭素データdef::モデルの頭素データ;
pub use 材質の値の確認errordef::材質の値の確認Error;
pub use 画像の値の確認errordef::画像の値の確認Error;
pub use 符号化した区画のparseerrordef::符号化した区画のparseError;

pub use uvの層の値の確認errordef::UVの層の値の確認Error;
pub use シェイプキーの層の値の確認errordef::シェイプキーの層の値の確認Error;
pub use スキンの層の値の確認errordef::スキンの層の値の確認Error;
pub use モデルの骨格の値の確認errordef::モデルの骨格の値の確認Error;
